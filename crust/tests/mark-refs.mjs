// Writes the reference marks that rustc asks for in converted .crs files: Kind::Name(auto x) becomes
// Kind::Name(&auto x) where the match reaches x through a reference. The converter sees no types, so this
// runs after it: the file is compiled, and the fixes of the "becomes a reference" warnings are written in.
// 변환된 .crs 에 rustc 가 요구하는 참조 표시를 넣는다. 변환기는 타입을 모르니, 변환 뒤에 빌드해서 경고의 고칠 방법을 적는다.
//   node mark-refs.mjs <rustc> <file.crs>...
import { spawnSync } from 'node:child_process'
import { readFileSync, writeFileSync, mkdtempSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'

const [rustc, ...files] = process.argv.slice(2)
const scratch = mkdtempSync(join(process.env.CRUST_TMP || tmpdir(), 'mark-refs-'))

// The fixes of one compile: where to put the & and what to put there.
function fixesOf(file) {
    const run = spawnSync(rustc, ['--edition', '2024', '--error-format=json', '--emit=metadata', '-o', join(scratch, 'out'), file], {
        encoding: 'utf8',
        env: { ...process.env, CRUST_LANG: 'en', LD_LIBRARY_PATH: '' },
        maxBuffer: 1 << 28,
    })
    const edits = []
    for (const line of (run.stderr || '').split('\n')) {
        if (!line.startsWith('{')) continue
        const diag = JSON.parse(line)
        if (!diag.message.includes('becomes a reference')) continue
        for (const child of diag.children) {
            for (const span of child.spans) {
                if (span.suggested_replacement !== null) {
                    edits.push({ start: span.byte_start, end: span.byte_end, text: span.suggested_replacement })
                }
            }
        }
    }
    return edits
}

for (const file of files) {
    // A fix can open the way to the next one (a later arm is checked once an earlier one is fine): go round a few times.
    for (let round = 0; round < 4; round++) {
        const edits = fixesOf(file)
        if (edits.length === 0) break
        let text = readFileSync(file)
        for (const edit of edits.sort((a, b) => b.start - a.start)) {
            text = Buffer.concat([text.subarray(0, edit.start), Buffer.from(edit.text), text.subarray(edit.end)])
        }
        writeFileSync(file, text)
    }
}
