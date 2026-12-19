// Writes every format string one way, never the two mixed. When every value can stand in its place, they all
// go in, the crust way: println!("{} {}", at.x, list.len()) becomes println!("{at.x} {list.len()}"). When one
// of them cannot (it holds text in quotes, a block, a form only crust reads such as is, in, => else, a macro's
// $name, or it is long), they all stand behind the string: println!("{} {}", name, (n is 0..=9)).
//   node format-places.mjs <file.crs>...
import { readFileSync, writeFileSync } from 'node:fs'

const NAMES = ['println', 'print', 'eprintln', 'eprint', 'format', 'writeln', 'write', 'panic', 'assert', 'unreachable', 'todo']
const MAX = 48
let total = 0

// The index of the ) that closes the ( at `open`, or -1 when the call runs over the line or is not plain.
function closing(text, open) {
    let depth = 0
    for (let at = open; at < text.length; at++) {
        const c = text[at]
        if (c === '"') {
            at++
            while (at < text.length && text[at] !== '"') { if (text[at] === '\\') at++; at++ }
        } else if (c === "'" && /^'(\\.|[^'\\])'/.test(text.slice(at))) {
            at += text.slice(at).match(/^'(\\.|[^'\\])'/)[0].length - 1
        } else if ('([{'.includes(c)) depth++
        else if (')]}'.includes(c)) { depth--; if (depth === 0) return at }
    }
    return -1
}

// The arguments of a call, split at the commas that stand at its own level.
function split(inside) {
    const parts = []
    let depth = 0
    let start = 0
    for (let at = 0; at < inside.length; at++) {
        const c = inside[at]
        if (c === '"') {
            at++
            while (at < inside.length && inside[at] !== '"') { if (inside[at] === '\\') at++; at++ }
        } else if (c === "'" && /^'(\\.|[^'\\])'/.test(inside.slice(at))) {
            at += inside.slice(at).match(/^'(\\.|[^'\\])'/)[0].length - 1
        } else if ('([{<'.includes(c) && !(c === '<' && !/[A-Za-z_>:]/.test(inside[at - 1] || ' '))) depth++
        else if (')]}>'.includes(c) && !(c === '>' && (inside[at - 1] === '-' || inside[at - 1] === '=' || depth === 0))) depth--
        else if (c === ',' && depth === 0) { parts.push(inside.slice(start, at)); start = at + 1 }
    }
    parts.push(inside.slice(start))
    return parts.map(part => part.trim())
}

// May this value stand in a place?
function fits(value) {
    if (value.length > MAX || value.length === 0) return false
    if (/["'{}\n]/.test(value)) return false
    if (/(^|[^A-Za-z0-9_])(is|in|as)([^A-Za-z0-9_]|$)/.test(value)) return false
    if (value.includes('=>') || value.includes('->') || value.includes('!') || value.includes('$')) return false
    if (/^[0-9]/.test(value)) return false
    return true
}

function rewrite(text) {
    let out = ''
    let at = 0
    const start = new RegExp(`\\b(${NAMES.join('|')})!\\(`, 'g')
    for (;;) {
        start.lastIndex = at
        const found = start.exec(text)
        if (!found) break
        const open = found.index + found[0].length - 1
        const close = closing(text, open)
        out += text.slice(at, open + 1)
        at = open + 1
        if (close < 0) continue
        // a call over several lines is taken too (crustfmt lays it out again), unless a comment stands in it
        if (/\/\/|\/\*/.test(text.slice(open + 1, close).replace(/"([^"\\]|\\.)*"/g, '""'))) continue
        const parts = split(text.slice(open + 1, close))
        // write!(target, "…", …) and assert!(test, "…", …) have one argument before the string
        const lead = ['write', 'writeln', 'assert'].includes(found[1]) ? 1 : 0
        const string = parts[lead]
        if (!string || !/^"([^"\\]|\\.)*"$/.test(string)) continue
        const values = parts.slice(lead + 1)
        // a named value (name = v) or a width taken from a value: left alone
        if (values.some(v => /^[A-Za-z_][A-Za-z0-9_]*\s*=[^=]/.test(v)) || /[$*]\}|\{[0-9]/.test(string)) continue
        // every place with its value, in order: one written in the place, or the next one behind the string
        let next = 0
        const places = []
        string.replace(/\{\{|\}\}|\{([^{}]*)\}/g, (place, inner) => {
            if (inner === undefined) return place
            if (inner === '' || inner.startsWith(':')) {
                places.push({ value: values[next++], spec: inner, inside: false })
            } else {
                // {value:spec}: the value ends at the first : that is not half of a ::
                const cut = inner.search(/(?<!:):(?!:)/)
                places.push({ value: cut < 0 ? inner : inner.slice(0, cut), spec: cut < 0 ? '' : inner.slice(cut), inside: true })
            }
            return place
        })
        if (places.length === 0 || next !== values.length || places.some(p => p.value === undefined)) continue
        const all = places.every(p => p.inside || fits(p.value))
        // already one way: nothing to do
        if (all ? places.every(p => p.inside) : places.every(p => !p.inside)) continue
        let index = 0
        const made = string.replace(/\{\{|\}\}|\{([^{}]*)\}/g, (place, inner) => {
            if (inner === undefined) return place
            const p = places[index++]
            return all ? `{${p.value}${p.spec}}` : `{${p.spec}}`
        })
        out += [...parts.slice(0, lead), made, ...(all ? [] : places.map(p => p.value))].join(', ')
        at = close
        total += 1
    }
    return out + text.slice(at)
}

for (const file of process.argv.slice(2)) {
    const text = readFileSync(file, 'utf8')
    const made = rewrite(text)
    if (made !== text) writeFileSync(file, made)
}
console.log(`calls written one way: ${total}`)
