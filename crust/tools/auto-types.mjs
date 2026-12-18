// Writes the type out where a .crs file says auto: `auto name = text.trim();` becomes `&str name = text.trim();`.
// The compiler knows every type once it has checked the code; with CRUST_AUTO_TYPES set it tells each one
// (compiler/rustc_hir_typeck/src/crs_auto.rs), and this tool writes them in.
//   - a type no longer than the limit is written as it is;
//   - a longer one is written by its typedef, when the module has one for it;
//   - a longer one with no typedef keeps its auto, and the tool lists the ones met more than once at the end:
//     they are worth a typedef, and the name is for a person to make up. Run the tool again after that.
//   - a type with no name (a closure, an impl) or one written another way (an array, a function pointer) keeps
//     its auto.
// After writing, the code is built again. A type that does not build where it was written (its name is not in
// scope there, say) goes back to auto, and the build is tried again until it passes.
// .crs 의 auto 자리에 타입을 적는다. 짧으면 그대로, 길면 typedef 이름으로 적고, typedef 가 없으면 auto 로 두고
// 끝에 후보로 알려 준다. 적은 뒤 다시 빌드해서, 안 되는 자리는 auto 로 되돌린다.
//
//   node auto-types.mjs [--max 40] <rustc> <file.crs>...          one file at a time, each a program of its own
//   node auto-types.mjs [--max 40] [--dir <folder>] -- <command>  a build of many files: cargo check, x.py check
//   --keep <folder>: keeps what each build printed there (to look into why a type went back to auto)
import { spawnSync } from 'node:child_process'
import { readFileSync, writeFileSync, appendFileSync, mkdtempSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'

// A tree of crates is built in order, so an error far down only shows once the ones before it are gone
const ROUNDS = 120
// How far from an error a written type may stand and still be taken for its cause: on either side, and above
const CLOSE = 3
const NEAR = 40
const args = process.argv.slice(2)
let max = 40
let dir = process.cwd()
let keep = null
while (args[0] === '--max' || args[0] === '--dir' || args[0] === '--keep') {
    if (args[0] === '--max') max = Number(args[1])
    else if (args[0] === '--keep') keep = args[1]
    else dir = args[1]
    args.splice(0, 2)
}
const scratch = mkdtempSync(join(process.env.CRUST_TMP || tmpdir(), 'auto-types-'))
const log = join(scratch, 'found.jsonl')

// The builds to go through: one command for a tree, or one a file.
let builds = []
if (args[0] === '--') {
    builds = [{ name: args.slice(1).join(' '), command: args.slice(1) }]
} else {
    const [rustc, ...files] = args
    // -Zcrs-typeck-only: the compiler stops once the types are known (no borrow check, no output file)
    builds = files.map(file => ({ name: file, command: [rustc, '--edition', '2024', '-Zcrs-typeck-only', '--out-dir', scratch, file] }))
}
if (builds.length === 0 || builds.some(b => b.command.length === 0) || !(max > 0)) {
    console.error('usage: node auto-types.mjs [--max 40] <rustc> <file.crs>...')
    console.error('       node auto-types.mjs [--max 40] [--dir <folder>] -- <build command>')
    process.exit(2)
}

let builtCount = 0

// One build. What the compiler found goes to the log file; what it printed comes back for the error places.
function build(command) {
    writeFileSync(log, '')
    const run = spawnSync(command[0], command.slice(1), {
        cwd: dir,
        encoding: 'utf8',
        env: { ...process.env, CRUST_LANG: 'en', CRUST_AUTO_TYPES: String(max), CRUST_AUTO_TYPES_LOG: log, LD_LIBRARY_PATH: '' },
        maxBuffer: 1 << 30,
    })
    const printed = `${run.stdout || ''}\n${run.stderr || ''}`
    // --keep <folder>: what each build printed is kept there, to look into why types went back to auto
    if (keep) writeFileSync(join(keep, `build-${String(++builtCount).padStart(2, '0')}.txt`), printed)
    return { ok: run.status === 0, printed }
}

// What the log holds: the types to write, a file at a time, and the long types that have no typedef.
function found() {
    const edits = new Map()
    const long = new Map()
    for (const line of readFileSync(log, 'utf8').split('\n')) {
        if (!line.startsWith('{')) continue
        const one = JSON.parse(line)
        if (one.text !== undefined) {
            // a function checked more than once says the same place again: one edit a place
            if (!edits.has(one.file)) edits.set(one.file, new Map())
            edits.get(one.file).set(one.start, { start: one.start, end: one.end, text: one.text })
        } else {
            if (!long.has(one.long)) long.set(one.long, new Set())
            long.get(one.long).add(`${one.file}:${one.start}`)
        }
    }
    return { edits, long }
}

// The file with its edits written in. An edit never holds a line break, so the line numbers stay as they were.
function written(before, edits) {
    let text = before
    for (const edit of [...edits].sort((a, b) => b.start - a.start)) {
        text = Buffer.concat([text.subarray(0, edit.start), Buffer.from(edit.text), text.subarray(edit.end)])
    }
    return text
}
const lineOf = (buffer, at) => buffer.subarray(0, at).toString('utf8').split('\n').length

// The places the errors of a failed build show: the file after "-->" (or ":::") and every source line printed
// under it ("123 | code"). An error about a closure, say, points at the call and shows the parameter two lines
// down: both lines count. One entry an error: { path, line (the one after "-->"), lines (all shown) }.
function errorPlaces(printed) {
    const places = []
    let now = null
    for (const line of printed.split('\n')) {
        if (/^(error|warning|note|help)/.test(line)) {
            now = null
            if (/^error/.test(line)) {
                now = { files: [] }
                places.push(now)
            }
            continue
        }
        if (!now) continue
        const at = line.match(/^\s*(?:-->|:::)\s+(.+?):(\d+):\d+\s*$/)
        if (at) now.files.push({ path: at[1], line: Number(at[2]), lines: new Set([Number(at[2])]) })
        const shown = line.match(/^\s*(\d+)\s+\|/)
        if (shown && now.files.length > 0) now.files[now.files.length - 1].lines.add(Number(shown[1]))
    }
    return places.flatMap(error => error.files)
}

// The first errors of a failed build, for the person to read.
function errorText(printed) {
    const lines = printed.split('\n')
    const at = lines.findIndex(line => /^error/.test(line))
    return (at < 0 ? lines.slice(-15) : lines.slice(at, at + 25)).join('\n')
}

// One build from start to end. Returns the numbers for the report.
function work({ name, command }) {
    const first = build(command)
    if (!first.ok) {
        console.error(`${name}: it does not build, so nothing was changed`)
        console.error(errorText(first.printed))
        return { files: 0, wrote: 0, back: 0, long: new Map() }
    }
    const { edits, long } = found()
    // file -> { before, edits: [{ start, end, text, line }] }
    const state = new Map()
    for (const [file, places] of edits) {
        const before = readFileSync(file)
        const list = [...places.values()].map(edit => ({ ...edit, line: lineOf(before, edit.start) }))
        state.set(file, { before, edits: list })
        writeFileSync(file, written(before, list))
    }
    const count = () => [...state.values()].reduce((sum, one) => sum + one.edits.length, 0)
    const wrote = count()
    if (wrote === 0) return { files: 0, wrote: 0, back: 0, long }

    // Build again. A type that does not build where it stands goes back to auto; a file with an error on a line
    // nothing was written on goes back whole.
    let passed = false
    for (let round = 0; round < ROUNDS && !passed; round++) {
        const again = build(command)
        if (again.ok) {
            passed = true
            break
        }
        let undone = 0
        const by = [0, 0, 0, 0]
        for (const place of errorPlaces(again.printed)) {
            for (const [file, one] of state) {
                if (file !== place.path && !file.endsWith(`/${place.path.replace(/^\.\//, '')}`)) continue
                // The types on the lines the error shows go back. With none there: the ones a few lines around,
                // then the ones further up (the error is most likely about a name made before it), then the file.
                const far = edit => Math.abs(edit.line - place.line)
                const steps = [
                    edit => place.lines.has(edit.line),
                    edit => far(edit) <= CLOSE,
                    edit => edit.line < place.line && far(edit) <= NEAR,
                    () => true,
                ]
                const step = steps.findIndex(test => one.edits.some(test))
                if (step < 0) continue
                const hit = one.edits.filter(steps[step])
                one.edits = one.edits.filter(edit => !hit.includes(edit))
                undone += hit.length
                by[step] += hit.length
            }
        }
        for (const [file, one] of state) writeFileSync(file, written(one.before, one.edits))
        // --keep: how each round went (on the lines shown, close by, further up, whole files)
        if (keep) appendFileSync(join(keep, 'rounds.txt'), `round ${round + 1}: back ${undone} (shown ${by[0]}, close ${by[1]}, above ${by[2]}, file ${by[3]})\n`)
        if (undone === 0) break
    }
    if (!passed && !build(command).ok) {
        for (const [file, one] of state) writeFileSync(file, one.before)
        console.error(`${name}: it did not build with the types written in, so every file was put back`)
        console.error(errorText(build(command).printed))
        return { files: 0, wrote: 0, back: wrote, long }
    }
    const kept = count()
    const files = [...state.values()].filter(one => one.edits.length > 0).length
    return { files, wrote: kept, back: wrote - kept, long }
}

const total = { files: 0, wrote: 0, back: 0 }
const long = new Map()
for (const one of builds) {
    const result = work(one)
    total.files += result.files
    total.wrote += result.wrote
    total.back += result.back
    for (const [type, places] of result.long) long.set(type, (long.get(type) || 0) + places.size)
    if (builds.length > 1 && result.wrote > 0) console.log(`${one.name}: ${result.wrote}`)
}
console.log(`written: ${total.wrote} in ${total.files} file(s)` + (total.back > 0 ? `, put back to auto: ${total.back}` : ''))

// The long types with no typedef. One met several times is worth a name.
const places = [...long.values()].reduce((sum, n) => sum + n, 0)
const often = [...long].filter(([, n]) => n > 1).sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))
if (places > 0) console.log(`left as auto, longer than ${max} with no typedef: ${places} place(s), ${long.size} type(s)`)
if (often.length > 0) {
    console.log('worth a typedef (met more than once):')
    for (const [type, n] of often.slice(0, 30)) console.log(`  ${String(n).padStart(4)}  ${type}`)
    if (often.length > 30) console.log(`  … and ${often.length - 30} more`)
}
