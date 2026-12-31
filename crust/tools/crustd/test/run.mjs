// The tests of crustd: a small editor without a screen (client.mjs) opens files, types in them, and looks at what
// comes back.
//   node test/run.mjs [<crustd>] [<words of a test's name>]
// The files it needs are made in ~/tmp/crust/crustd-test.
import { execFileSync } from 'node:child_process'
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { homedir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { Client, sleep } from './client.mjs'

const here = dirname(fileURLToPath(import.meta.url))
const server = process.argv[2] || join(here, '../target/release/crustd')
const only = process.argv[3] || ''
const room = join(homedir(), 'tmp/crust/crustd-test')
const env = { XDG_CACHE_HOME: join(room, 'cache'), CRUST_LANG: 'en' }
const tests = []
const test = (name, run) => tests.push({ name, run })

function file(name, text) {
    const path = join(room, name)
    mkdirSync(dirname(path), { recursive: true })
    writeFileSync(path, text)
    return path
}

function same(got, wanted, what = '') {
    const [a, b] = [JSON.stringify(got), JSON.stringify(wanted)]
    if (a !== b) throw new Error(`${what} got ${a}, wanted ${b}`)
}

function truth(value, what) {
    if (!value) throw new Error(what)
}

const span = range => [range.start.line, range.start.character, range.end.line, range.end.character]
const says = words => list => list.some(one => one.message.includes(words))
const clean = list => list.length === 0
const all = { start: { line: 0, character: 0 }, end: { line: 9999, character: 0 } }

// The text after these edits, as an editor would make them.
function edited(text, edits) {
    const lines = text.split('\n')
    const at = p => lines.slice(0, p.line).reduce((sum, line) => sum + line.length + 1, 0) + p.character
    return [...edits].sort((a, b) => at(b.range.start) - at(a.range.start))
        .reduce((now, e) => now.slice(0, at(e.range.start)) + e.newText + now.slice(at(e.range.end)), text)
}

// ---- errors, fixes, formatting ----

const KOREAN = `void main() {
    &str 이름 = "한글과 😀"; i32 n = "둘";
    println!("{이름} {n}");
}
`

test('an error appears while typing and goes away after the repair', async c => {
    const good = 'void main() {\n    i32 n = 1;\n    println!("{n}");\n}\n'
    const uri = c.open(file('typing.crs', good))
    await c.until(uri, clean, 3000).catch(() => {}) // nothing is told about a file with nothing wrong
    c.change(uri, '"x"', { start: { line: 1, character: 12 }, end: { line: 1, character: 13 } })
    same(span((await c.until(uri, says('mismatched')))[0].range), [1, 12, 1, 15])
    c.change(uri, '1', { start: { line: 1, character: 12 }, end: { line: 1, character: 15 } })
    await c.until(uri, clean)
    same(readFileSync(join(room, 'typing.crs'), 'utf8'), good, 'the file on the disk')
})

test('columns after Korean letters and an emoji: UTF-16', async c => {
    const uri = c.open(file('korean.crs', KOREAN))
    // 4 blanks, `&str 이름 = "한글과 😀"; i32 n = ` is 32 units: the emoji takes two
    const column = KOREAN.split('\n')[1].indexOf('"둘"')
    same(span((await c.until(uri, says('mismatched')))[0].range), [1, column, 1, column + 3])
})

test('columns in bytes for an editor that asks for them', async () => {
    const c = new Client(server, { env, encodings: ['utf-8', 'utf-16'] })
    same((await c.start()).positionEncoding, 'utf-8')
    const uri = c.open(file('korean8.crs', KOREAN))
    const column = Buffer.byteLength(KOREAN.split('\n')[1].split('"둘"')[0])
    same(span((await c.until(uri, says('mismatched')))[0].range), [1, column, 1, column + 5])
    await c.stop()
})

test('an edit in the middle of a line with Korean text lands in the right place', async c => {
    const uri = c.open(file('korean2.crs', KOREAN))
    await c.until(uri, says('mismatched'))
    const column = KOREAN.split('\n')[1].indexOf('"둘"')
    c.change(uri, '2', { start: { line: 1, character: column }, end: { line: 1, character: column + 3 } })
    await c.until(uri, clean)
})

test('the proposals of the compiler are quick fixes', async c => {
    const text = 'struct Point { i32 x; }\nvoid main() {\n    Point p = Point { x = 1 };\n    println!("{p.y}");\n    let n = 3;\n}\n'
    const uri = c.open(file('fixes.crs', text))
    await c.until(uri, says('let statements'))
    let fixes = await c.ask('textDocument/codeAction', { textDocument: { uri }, range: { start: { line: 4, character: 6 }, end: { line: 4, character: 6 } }, context: { diagnostics: [] } })
    same(fixes.length, 1, 'fixes')
    const now = edited(text, fixes[0].edit.changes[uri])
    same(now.split('\n')[4], '    auto n = 3;')
    c.change(uri, now)
    await c.until(uri, says('no field `y`'))
    fixes = await c.ask('textDocument/codeAction', { textDocument: { uri }, range: all, context: { diagnostics: [] } })
    same(edited(now, fixes.find(f => /similar name/.test(f.title)).edit.changes[uri]).split('\n')[3], '    println!("{p.x}");')
})

test('formatting is what `Crust fmt` does, in one change', async c => {
    const text = 'void main() {\n    i32 a = 1;\n  println!("{a}");\n        println!("한글");\n}\n'
    const uri = c.open(file('format.crs', text))
    const edits = await c.ask('textDocument/formatting', { textDocument: { uri }, options: {} })
    same(edits.length, 1)
    same(edits[0].range.start.line, 2, 'first line of the change')
    same(edited(text, edits), 'void main() {\n    i32 a = 1;\n    println!("{a}");\n    println!("한글");\n}\n')
    c.change(uri, edited(text, edits))
    same(await c.ask('textDocument/formatting', { textDocument: { uri }, options: {} }), [])
})

test('one wrong bracket does not paint the rest of the file red', async c => {
    const rest = Array.from({ length: 20 }, (_, n) => `void f${n}() {\n    println!("{n}", n = ${n});\n}\n`).join('\n')
    const uri = c.open(file('broken.crs', `void main() {\n    if(Some(u32 n) = one()) { f1(); }\n}\n\n${rest}`))
    const list = await c.until(uri, list => list.length > 0)
    truth(list.length <= 3, `${list.length} errors`)
})

test('a module that is not saved is read from the editor', async c => {
    const root = file('two/main.crs', 'mod other;\n\nvoid main() {\n    println!("{other::three()}");\n}\n')
    const good = 'pub i32 three() {\n    return(3);\n}\n'
    const other = file('two/other.crs', good)
    const [a, b] = [c.open(root), c.open(other)]
    await sleep(300)
    c.change(b, good.replace('three', 'four'))
    await c.until(a, says('three'))
    c.change(b, good)
    await c.until(a, clean)
})

// ---- cargo ----

function crate(name) {
    file(`${name}/Cargo.toml`, `[workspace]\nmembers = ["app", "lib"]\nresolver = "3"\n`)
    file(`${name}/lib/Cargo.toml`, '[package]\nname = "shapes"\nversion = "0.1.0"\nedition = "2024"\n\n[lib]\npath = "src/lib.crs"\n')
    file(`${name}/app/Cargo.toml`, '[package]\nname = "app"\nversion = "0.1.0"\nedition = "2024"\n\n[dependencies]\nshapes = { path = "../lib" }\n\n[[bin]]\nname = "app"\npath = "src/main.crs"\n')
    const lib = file(`${name}/lib/src/lib.crs`, `// Shapes.
pub mod round;

/// The area of a square.
pub f64 square(f64 side) {
    return(side * side);
}

#[cfg(test)]
mod tests {
    #[test]
    void squares() {
        assert_eq!(super::square(2.0), 4.0);
    }
}
`)
    const round = file(`${name}/lib/src/round.crs`, 'pub struct Circle {\n    pub f64 radius;\n}\n\nimpl Circle {\n    /// How much it covers.\n    pub f64 area(&self) {\n        return(3.14 * self.radius * self.radius);\n    }\n}\n')
    const main = file(`${name}/app/src/main.crs`, 'use shapes::round::Circle;\n\nvoid main() {\n    Circle one = Circle { radius = 2.0 };\n\n    println!("{} {}", one.area(), shapes::square(2.0));\n}\n')
    return { lib, round, main }
}

test('a cargo workspace: errors on opening, while typing, and in the crates that use a saved one', async c => {
    const { round, main } = crate('ws')
    const good = readFileSync(round, 'utf8')
    writeFileSync(round, good.replace('3.14 *', '"3.14" *'))
    const b = c.open(round)
    await c.until(b, says('cannot multiply'))
    c.change(b, good)
    await c.until(b, clean)
    writeFileSync(round, good)
    c.save(b)
    // Saved with another name: the crate that uses it breaks.
    const other = good.replace('f64 area', 'f64 surface')
    await sleep(1500)
    c.change(b, other)
    writeFileSync(round, other)
    c.save(b)
    const a = 'file://' + main
    await c.until(a, says('area'))
    writeFileSync(round, good)
    c.change(b, good)
    c.save(b)
    await c.until(a, clean)
})

test('an error in a test of a crate is found', async c => {
    const { lib } = crate('ws2')
    const good = readFileSync(lib, 'utf8')
    const uri = c.open(lib)
    await sleep(3000)
    c.change(uri, good.replace('4.0)', '"4")'))
    await c.until(uri, says('expected `f64`'))
    c.change(uri, good)
    await c.until(uri, clean)
})

// ---- big files, and the end ----

test('a file of 6000 lines', async c => {
    const parts = Array.from({ length: 1000 }, (_, n) => `// 함수 ${n}\ni32 f${n}(i32 a) {\n    i32 b = a + ${n};\n\n    return(b * 2);\n}\n`)
    const text = parts.join('') + 'void main() {\n    println!("{f1(2)}");\n}\n'
    const uri = c.open(file('long.crs', text))
    await c.until(uri, says('never used'))
    const start = performance.now()
    c.change(uri, 'a + "5"', { start: { line: 5996, character: 12 }, end: { line: 5996, character: 19 } })
    const list = await c.until(uri, says('cannot add'))
    c.note(`${Math.round(performance.now() - start)} ms`)
    same(list.find(one => one.message.includes('cannot add')).range.start.line, 5996)
})

const left = () => {
    try {
        return execFileSync('pgrep', ['-f', 'crustd-rustc'], { encoding: 'utf8' }).trim().split('\n').length
    } catch {
        return 0
    }
}

test('nothing is left behind when the editor goes away in the middle of a check', async c => {
    const before = left()
    const path = join(room, 'long.crs')
    for (const way of ['hang up', 'kill']) {
        const one = new Client(server, { env })
        await one.start()
        const uri = one.open(path, readFileSync(path, 'utf8') + `// ${way}\n`)
        await sleep(120)
        truth(left() > before, 'a check runs')
        if (way === 'kill') one.child.kill('SIGKILL'); else one.child.stdin.end()
        await one.gone
        await sleep(100)
        same(left(), before, `processes after ${way}`)
    }
})

// ---- the run ----

mkdirSync(room, { recursive: true })
let failed = 0
for (const { name, run } of tests.filter(one => one.name.includes(only))) {
    const c = new Client(server, { env })
    let note = ''
    c.note = words => { note = ` (${words})` }
    try {
        await c.start()
        await run(c)
        const code = await c.stop()
        same(code, 0, 'exit code')
        console.log(`ok    ${name}${note}`)
    } catch (error) {
        failed++
        console.log(`FAIL  ${name}: ${error.message}`)
        c.child.kill()
    }
}
console.log(failed ? `${failed} failed` : 'all pass')
process.exit(failed ? 1 : 0)
