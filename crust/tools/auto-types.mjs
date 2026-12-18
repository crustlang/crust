// Writes the type out where a .crs file says auto: `auto name = text.trim();` becomes `&str name = text.trim();`.
// The compiler knows every type once it has checked the file; with CRUST_AUTO_TYPES set it says each one, and
// this tool writes them in. An auto stays where the type has no name to write (a closure, an impl), where this
// language writes it another way (an array, a function pointer), or where it is longer than the limit: a long
// type was most likely left to auto on purpose.
// .crs 의 auto 자리에 타입을 적는다. 이름이 없는 타입, 표기가 다른 타입, 한도보다 긴 타입은 auto 로 둔다.
//   node auto-types.mjs [--max 40] <rustc> <file.crs>...
import { spawnSync } from 'node:child_process'
import { readFileSync, writeFileSync, mkdtempSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'

const args = process.argv.slice(2)
let max = 40
if (args[0] === '--max') {
    max = Number(args[1])
    args.splice(0, 2)
}
const [rustc, ...files] = args
if (!rustc || files.length === 0 || !(max > 0)) {
    console.error('usage: node auto-types.mjs [--max 40] <rustc> <file.crs>...')
    process.exit(2)
}
const scratch = mkdtempSync(join(process.env.CRUST_TMP || tmpdir(), 'auto-types-'))

// The fixes of one compile: each auto that can be written out, and the type to put there.
function fixesOf(file) {
    // -Zcrs-typeck-only: the compiler stops once the types are known (no borrow check, no output file)
    const run = spawnSync(rustc, ['--edition', '2024', '--error-format=json', '-Zcrs-typeck-only', '--out-dir', scratch, file], {
        encoding: 'utf8',
        env: { ...process.env, CRUST_LANG: 'en', CRUST_AUTO_TYPES: String(max), LD_LIBRARY_PATH: '' },
        maxBuffer: 1 << 28,
    })
    const edits = new Map()
    let failed = false
    for (const line of (run.stderr || '').split('\n')) {
        if (!line.startsWith('{')) continue
        const diag = JSON.parse(line)
        if (diag.level === 'error') failed = true
        if (!diag.message.startsWith('`auto` here is')) continue
        for (const child of diag.children) {
            for (const span of child.spans) {
                // a function checked more than once (a generic one) says the same fix again: one edit a place
                if (span.suggested_replacement !== null) edits.set(span.byte_start, { start: span.byte_start, end: span.byte_end, text: span.suggested_replacement })
            }
        }
    }
    return { edits: [...edits.values()], failed }
}

let total = 0
for (const file of files) {
    const before = readFileSync(file)
    const { edits, failed } = fixesOf(file)
    if (failed) {
        console.error(`${file}: it does not compile, so nothing was changed`)
        continue
    }
    let text = before
    for (const edit of edits.sort((a, b) => b.start - a.start)) {
        text = Buffer.concat([text.subarray(0, edit.start), Buffer.from(edit.text), text.subarray(edit.end)])
    }
    if (edits.length === 0) continue
    writeFileSync(file, text)
    // The types written must still compile (a name that is not in scope here, say): if not, the file goes back
    if (fixesOf(file).failed) {
        writeFileSync(file, before)
        console.error(`${file}: a type written in did not compile here, so the file was put back`)
        continue
    }
    total += edits.length
    console.log(`${file}: ${edits.length}`)
}
console.log(`written: ${total}`)
