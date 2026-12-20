// Brings Android libraries down from Google's and Maven's stores, with the libraries they need:
//   node fetch.mjs <out folder> group:artifact:version ...
// Each library is an .aar (classes and resources) or a .jar. What a library needs is read from its .pom; of two
// versions of one library the newer is kept. Nothing is asked of the stores but the files themselves.
// 안드로이드 라이브러리를 구글과 메이븐 저장소에서, 그것이 필요로 하는 라이브러리와 함께 받아 온다.
// 라이브러리는 .aar(클래스와 리소스)이거나 .jar 다. 필요한 것은 .pom 에서 읽고, 버전이 둘이면 새 것을 남긴다.
import { existsSync, mkdirSync, writeFileSync } from 'node:fs'

const [OUT, ...ASKED] = process.argv.slice(2)
if (!OUT || ASKED.length === 0) {
    console.log('node fetch.mjs <out folder> group:artifact:version ...')
    process.exit(2)
}
const STORES = ['https://dl.google.com/android/maven2', 'https://repo1.maven.org/maven2']

// The file of a library at the first store that has it, or null.
async function download(group, artifact, version, ending, asText) {
    for (const store of STORES) {
        const answer = await fetch(`${store}/${group.replaceAll('.', '/')}/${artifact}/${version}/${artifact}-${version}.${ending}`)
        if (answer.ok) return asText ? answer.text() : Buffer.from(await answer.arrayBuffer())
    }
    return null
}

// Whether version a is newer than b: the numbers are compared one by one.
function newer(a, b) {
    const parts = (version) => version.split(/[.-]/).map((part) => (/^\d+$/.test(part) ? Number(part) : -1))
    const [x, y] = [parts(a), parts(b)]
    for (let n = 0; n < Math.max(x.length, y.length); n++) {
        if ((x[n] ?? 0) !== (y[n] ?? 0)) return (x[n] ?? 0) > (y[n] ?? 0)
    }
    return false
}

const kept = new Map()
const waiting = ASKED.map((coordinate) => coordinate.split(':'))
while (waiting.length > 0) {
    const [group, artifact, version] = waiting.shift()
    const key = `${group}:${artifact}`
    if (kept.has(key) && !newer(version, kept.get(key).version)) continue
    const pom = await download(group, artifact, version, 'pom', true)
    if (pom === null) throw new Error(`no .pom for ${key}:${version}`)
    const one = (text, tag) => (text.match(new RegExp(`<${tag}>([^<]*)</${tag}>`)) || [])[1]
    const head = pom.replace(/<dependencies>[\s\S]*<\/dependencies>/, '').replace(/<parent>[\s\S]*<\/parent>/, '')
    kept.set(key, { group, artifact, version, kind: one(head, 'packaging') || 'jar' })
    for (const block of pom.match(/<dependency>[\s\S]*?<\/dependency>/g) || []) {
        const scope = one(block, 'scope') || 'compile'
        const wanted = (one(block, 'version') || '').replace(/[[\]()]/g, '').split(',')[0]
        if (scope === 'test' || scope === 'provided' || one(block, 'optional') === 'true' || wanted === '' || wanted.includes('$')) continue
        waiting.push([one(block, 'groupId'), one(block, 'artifactId'), wanted])
    }
}

mkdirSync(OUT, { recursive: true })
for (const { group, artifact, version, kind } of kept.values()) {
    if (kind === 'pom') continue
    const ending = kind === 'aar' ? 'aar' : 'jar'
    const file = `${OUT}/${group}.${artifact}-${version}.${ending}`
    if (!existsSync(file)) {
        const bytes = await download(group, artifact, version, ending, false)
        if (bytes === null) throw new Error(`no .${ending} for ${group}:${artifact}:${version}`)
        writeFileSync(file, bytes)
    }
    console.log(`${ending} ${group}:${artifact}:${version}`)
}
