// Writes the reference marks into a whole build of .crs files. The converter sees no types, so a name that a
// match reaches through a reference comes out as `auto x`, and the compiler warns: "`x` becomes a reference,
// with no mark". Its fix writes the type in (`&String x`), or only the mark where the type has no name to
// write (`&auto x`). This tool builds, writes every fix in, and builds again until no such warning is left.
//   - The compiler tells each fix through CRUST_REF_MARKS_LOG (compiler/rustc_hir_typeck/src/crs_auto.rs), so
//     the tool works the same under rustc, cargo and x.py.
//   - When a build then stops with an error on a line where a type was written, that place falls back to the
//     mark alone, `&auto x`, which is always right.
//   - A build that has nothing to do compiles nothing: cargo only repeats the warnings it kept from last time,
//     and the compiler tells no fix. The tool then makes the files of those warnings new, so that the next
//     build compiles them again.
// 변환한 .crs 빌드 전체에 참조 표시를 넣는다. 변환기는 타입을 모르므로 참조로 닿는 이름이 auto x 로 나오고,
// 컴파일러가 경고한다. 고침은 타입을 쓰거나(&String x), 쓸 이름이 없으면 표시만 쓴다(&auto x). 이 도구는
// 빌드하고, 고침을 모두 써넣고, 그런 경고가 없어질 때까지 다시 빌드한다. 타입을 쓴 줄에서 에러가 나면 그
// 자리는 표시만 남긴다.
//
//   node mark-refs.mjs [--dir <folder>] [--rounds 12] [--keep <folder>] -- <build command>
//   --keep <folder>: keeps what each build printed there
import { spawnSync } from 'node:child_process'
import { readFileSync, writeFileSync, existsSync, mkdtempSync, utimesSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'

const args = process.argv.slice(2)
let dir = process.cwd()
let rounds = 12
let keep = null
while (args[0] === '--dir' || args[0] === '--rounds' || args[0] === '--keep') {
    if (args[0] === '--dir') dir = resolve(args[1])
    else if (args[0] === '--rounds') rounds = Number(args[1])
    else keep = resolve(args[1])
    args.splice(0, 2)
}
if (args[0] !== '--' || args.length < 2) {
    console.error('usage: node mark-refs.mjs [--dir <folder>] [--rounds 12] [--keep <folder>] -- <build command>')
    process.exit(2)
}
const command = args.slice(1)
const scratch = mkdtempSync(join(process.env.CRUST_TMP || tmpdir(), 'mark-refs-'))

// One build. What the compiler found goes to the log, what it printed comes back. Every round has a log of its
// own name: the compiler checks a body again when the name it is told has changed (it reads it as a tracked
// variable), so no fix is held back by what an earlier build kept.
function build(round) {
    const log = join(scratch, `marks-${round}.jsonl`)
    const run = spawnSync(command[0], command.slice(1), {
        cwd: dir,
        encoding: 'utf8',
        env: { ...process.env, CRUST_REF_MARKS_LOG: log, CRUST_LANG: 'en' },
        maxBuffer: 1 << 30,
    })
    const printed = `${run.stdout || ''}${run.stderr || ''}`
    if (keep) writeFileSync(join(keep, `build-${round}.log`), printed)
    const found = existsSync(log) ? readFileSync(log, 'utf8').split('\n').filter(Boolean).map(line => JSON.parse(line)) : []
    return { ok: run.status === 0, printed, found }
}

// The places of the errors a build printed: file and line of the first --> under each error.
function errorsOf(printed) {
    const places = []
    let wanted = false
    for (const line of printed.split('\n')) {
        if (/^error: could not compile/.test(line)) wanted = false
        else if (/^error/.test(line)) wanted = true
        else if (/^warning/.test(line)) wanted = false
        else if (wanted) {
            const at = line.match(/^\s+--> (.+):(\d+):\d+$/)
            if (at) {
                places.push({ file: resolve(dir, at[1]), line: Number(at[2]) })
                wanted = false
            }
        }
    }
    return places
}

// The .crs files of the "becomes a reference" warnings a build printed: the first --> under each.
function warnedFiles(printed) {
    const files = new Set()
    let wanted = false
    for (const line of printed.split('\n')) {
        if (/^warning: .*becomes a reference/.test(line)) wanted = true
        else if (/^(warning|error)/.test(line)) wanted = false
        else if (wanted) {
            const at = line.match(/^\s+--> (.+):\d+:\d+$/)
            if (at) {
                files.add(resolve(dir, at[1]))
                wanted = false
            }
        }
    }
    return [...files]
}

// Writes the fixes of one build in, each file from its back to its front. Gives back what was written where
// (file, line and the text), so a type that does not build can be taken back later.
function write(found) {
    const byFile = new Map()
    for (const fix of found) {
        if (!byFile.has(fix.file)) byFile.set(fix.file, new Map())
        // the same place may be told more than once (a generic function checked again): once is enough
        byFile.get(fix.file).set(fix.start, fix)
    }
    const written = []
    for (const [file, fixes] of byFile) {
        let bytes = readFileSync(file)
        for (const fix of [...fixes.values()].sort((a, b) => b.start - a.start)) {
            const line = bytes.subarray(0, fix.start).toString('utf8').split('\n').length
            bytes = Buffer.concat([bytes.subarray(0, fix.start), Buffer.from(fix.text), bytes.subarray(fix.end)])
            written.push({ file, line, text: fix.text })
        }
        writeFileSync(file, bytes)
    }
    return written
}

// A type written on a line where the build then stopped goes back to the mark alone: `&auto`, `&mut auto`.
function fallBack(written, errors) {
    let back = 0
    for (const place of errors) {
        const lines = readFileSync(place.file, 'utf8').split('\n')
        let changed = false
        for (const mark of written.filter(w => w.file === place.file && w.line === place.line && w.text !== '&' && w.text !== '&mut ' && !w.text.endsWith('auto'))) {
            const alone = mark.text.startsWith('&mut ') ? '&mut auto' : '&auto'
            const at = lines[place.line - 1].indexOf(`${mark.text} `)
            if (at < 0) continue
            lines[place.line - 1] = lines[place.line - 1].slice(0, at) + alone + lines[place.line - 1].slice(at + mark.text.length)
            mark.text = alone
            changed = true
            back++
        }
        if (changed) writeFileSync(place.file, lines.join('\n'))
    }
    return back
}

let all = []
let total = 0
let taken = 0
for (let round = 1; round <= rounds; round++) {
    const { ok, printed, found } = build(round)
    // Warnings printed but no fix told: the build compiled nothing again and cargo repeats what it kept.
    const kept = found.length === 0 ? warnedFiles(printed).filter(file => existsSync(file)) : []
    if (kept.length > 0) {
        const now = new Date()
        for (const file of kept) utimesSync(file, now, now)
        console.log(`round ${round}: the build compiled nothing again; ${kept.length} files with kept warnings are made new`)
        continue
    }
    if (ok && found.length === 0) {
        console.log(`round ${round}: the build passes and no name is left without its mark`)
        console.log(`marks written: ${total}, of them the mark alone after a type did not build: ${taken}`)
        process.exit(0)
    }
    let back = 0
    if (!ok) {
        const errors = errorsOf(printed)
        back = fallBack(all, errors)
        if (back === 0 && found.length === 0) {
            console.log(`round ${round}: the build stops on an error that is not at a mark this tool wrote`)
            console.log(printed.split('\n').filter(line => /^error/.test(line)).slice(0, 5).join('\n'))
            for (const place of errors.slice(0, 5)) console.log(`    ${place.file}:${place.line}`)
            process.exit(1)
        }
    }
    const written = write(found)
    all = all.concat(written)
    total += written.length
    taken += back
    console.log(`round ${round}: build ${ok ? 'passes' : 'stops'}, marks written ${written.length}, taken back to the mark alone ${back}`)
}
console.log(`stopped after ${rounds} rounds`)
process.exit(1)
