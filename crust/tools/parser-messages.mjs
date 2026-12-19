// Pulls out the messages that our own parser and bridge give (compiler/rustc_crs/src), so that they can be put
// into the translation tables of rustc (compiler/rustc_errors/lang). The source writes each one in Korean and
// in English, words("…", "…") or say("…", "…"); the tables turn the English one into Chinese and Japanese.
//   node parser-messages.mjs list <file.json>   writes the English messages out, for diag-lang translate
//   node parser-messages.mjs check              finds out whether zh.json and ja.json have every one of them
// 우리 파서와 브리지의 메시지를 뽑는다. 소스에는 한국어와 영어로 적혀 있고, 번역 표가 영어를 중국어와 일본어로 바꾼다.
import { readFileSync, readdirSync, writeFileSync } from 'node:fs'

const ROOT = new URL('../..', import.meta.url).pathname
const SRC = `${ROOT}compiler/rustc_crs/src`
const LANG = `${ROOT}compiler/rustc_errors/lang`
const TEXT = '"((?:[^"\\\\]|\\\\.)*)"'
const CALL = new RegExp(`\\b(?:words|say)\\(\\s*${TEXT}\\s*,\\s*${TEXT}\\s*\\)`, 'g')

// A string literal of the source as the text it stands for.
const plain = (text) => text.replace(/\\(.)/g, (_, c) => (c === 'n' ? '\n' : c === 't' ? '\t' : c))

const found = new Set()
for (const name of readdirSync(SRC).filter((n) => n.endsWith('.crs'))) {
    for (const call of readFileSync(`${SRC}/${name}`, 'utf8').matchAll(CALL)) {
        if (call[2] !== '') found.add(plain(call[2]))
    }
}
const messages = [...found].sort()

const [mode, out] = process.argv.slice(2)
if (mode === 'list' && out) {
    writeFileSync(out, JSON.stringify(messages, null, 1))
    console.log(`${messages.length} messages written to ${out}`)
} else if (mode === 'check') {
    let missing = 0
    for (const lang of ['zh', 'ja']) {
        const table = JSON.parse(readFileSync(`${LANG}/${lang}.json`, 'utf8'))
        const left = messages.filter((m) => !table[m])
        missing += left.length
        for (const m of left.slice(0, 5)) console.log(`${lang}: no translation of: ${m}`)
        if (left.length > 5) console.log(`${lang}: and ${left.length - 5} more`)
    }
    console.log(missing === 0 ? `ok: ${messages.length} messages, all in zh and ja` : 'run crust/tools/diag-lang translate (see crust/README.md)')
    process.exit(missing === 0 ? 0 : 1)
} else {
    console.log('node parser-messages.mjs list <file.json> | check')
    process.exit(2)
}
