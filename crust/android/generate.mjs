// Writes the Android classes out as CRust: reads android.jar (the class files of the SDK) and gives each public
// class a CRust type whose methods go across the bridge to Java (src/jni.crs).
//   node generate.mjs <android.jar> <out folder> [prefix ...]
// A prefix picks classes by their Java name with slashes: android/widget/ takes the package, android/net/Uri
// one class. Classes above a picked one come along. With no prefix the list below is used.
//
// What a class becomes:
//   a type            android.widget.Button → android::widget::Button; a class inside a class joins the names
//                     with _ (View.OnClickListener → View_OnClickListener)
//   the class above   read through: a Button is used as a TextView, a View, an Object without a word
//   a constructor     Button::new(context)
//   a method          button.setText("…"); a static one Toast::makeText(…)
//   a constant        LinearLayout::VERTICAL
//   a listener        an interface with one method that gives nothing back is made from a closure:
//                     View_OnClickListener::new((&View view) -> { … })
// Java lets several methods share a name; CRust has one function to a name. The one with the fewest parameters
// keeps the plain name (among those, the one with the fewest numbers in it: setText(CharSequence) before
// setText(int)); the others get their parameter types behind the name: setText_int, new_Context_AttributeSet.
// Text goes in as &str and comes back as String. Methods with arrays are left out for now.
//
// 안드로이드 클래스를 CRust 로 찍어 낸다. android.jar 를 읽어 공개 클래스마다 CRust 타입을 만들고,
// 그 메서드는 자바로 가는 다리(src/jni.crs)를 건넌다.
// 자바는 같은 이름의 메서드를 여럿 둘 수 있고 CRust 는 이름 하나에 함수 하나다. 매개변수가 가장 적은 것이 이름을
// 그대로 갖고(그중에서는 숫자가 가장 적은 것), 나머지는 이름 뒤에 매개변수 타입이 붙는다.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { inflateRawSync } from 'node:zlib'

const [JAR, OUT, ...GIVEN] = process.argv.slice(2)
if (!JAR || !OUT) {
    console.log('node generate.mjs <android.jar> <out folder> [prefix ...]')
    process.exit(2)
}
const PREFIXES = GIVEN.length > 0 ? GIVEN : [
    'android/widget/', 'android/view/', 'android/app/', 'android/content/', 'android/os/', 'android/graphics/',
    'android/text/', 'android/util/', 'android/net/Uri', 'java/lang/', 'java/util/'
]

// ---- the jar: a zip file, read by its list at the end ---------------------------------------------

const jar = readFileSync(JAR)

// Every file of the zip by its name: where its bytes are and how they are packed.
function zipEntries(zip) {
    let end = zip.length - 22
    while (zip.readUInt32LE(end) !== 0x06054b50) end--
    const count = zip.readUInt16LE(end + 10)
    let at = zip.readUInt32LE(end + 16)
    const entries = new Map()
    for (let n = 0; n < count; n++) {
        const nameLength = zip.readUInt16LE(at + 28)
        const name = zip.toString('utf8', at + 46, at + 46 + nameLength)
        entries.set(name, { packed: zip.readUInt16LE(at + 10), size: zip.readUInt32LE(at + 20), header: zip.readUInt32LE(at + 42) })
        at += 46 + nameLength + zip.readUInt16LE(at + 30) + zip.readUInt16LE(at + 32)
    }
    return entries
}

function zipBytes(zip, entry) {
    const start = entry.header + 30 + zip.readUInt16LE(entry.header + 26) + zip.readUInt16LE(entry.header + 28)
    const bytes = zip.subarray(start, start + entry.size)
    return entry.packed === 0 ? bytes : inflateRawSync(bytes)
}

// ---- a class file --------------------------------------------------------------------------------

const PUBLIC = 0x0001
const STATIC = 0x0008
const FINAL = 0x0010
const BRIDGE = 0x0040
const INTERFACE = 0x0200
const ABSTRACT = 0x0400
const SYNTHETIC = 0x1000

// The parts of a class file this tool needs: names, flags, fields with their constant values, methods.
function parseClass(bytes) {
    let at = 8
    const u1 = () => bytes[at++]
    const u2 = () => { at += 2; return bytes.readUInt16BE(at - 2) }
    const u4 = () => { at += 4; return bytes.readUInt32BE(at - 4) }
    const pool = [null]
    const poolCount = u2()
    for (let n = 1; n < poolCount; n++) {
        const tag = u1()
        if (tag === 1) { const length = u2(); pool.push({ text: bytes.toString('utf8', at, at + length) }); at += length }
        else if (tag === 3) { pool.push({ int: bytes.readInt32BE(at) }); at += 4 }
        else if (tag === 4) { pool.push({ float: bytes.readFloatBE(at) }); at += 4 }
        else if (tag === 5) { pool.push({ long: bytes.readBigInt64BE(at) }); pool.push(null); at += 8; n++ }
        else if (tag === 6) { pool.push({ double: bytes.readDoubleBE(at) }); pool.push(null); at += 8; n++ }
        else if (tag === 7 || tag === 8 || tag === 16 || tag === 19 || tag === 20) { pool.push({ ref: u2(), tag }) }
        else if (tag === 15) { at += 3; pool.push(null) }
        else { at += 4; pool.push(null) }
    }
    const text = (index) => pool[index].text
    const className = (index) => (index === 0 ? null : text(pool[index].ref))
    const flags = u2()
    const name = className(u2())
    const above = className(u2())
    const faces = []
    for (let n = u2(); n > 0; n--) faces.push(className(u2()))
    const members = () => {
        const found = []
        for (let n = u2(); n > 0; n--) {
            const member = { flags: u2(), name: text(u2()), descriptor: text(u2()), value: null }
            for (let a = u2(); a > 0; a--) {
                const attribute = text(u2())
                const length = u4()
                if (attribute === 'ConstantValue') {
                    const entry = pool[bytes.readUInt16BE(at)]
                    member.value = entry.tag === 8 ? { string: text(entry.ref) } : entry
                }
                at += length
            }
            found.push(member)
        }
        return found
    }
    return { flags, name, above, faces, fields: members(), methods: members() }
}

// ---- which classes -------------------------------------------------------------------------------

const entries = zipEntries(jar)
const parsed = new Map()
const classOf = (name) => {
    if (!parsed.has(name)) {
        const entry = entries.get(`${name}.class`)
        parsed.set(name, entry ? parseClass(zipBytes(jar, entry)) : null)
    }
    return parsed.get(name)
}

// A class that is written out: public, and no class without a name (Outer$1).
const usable = (name) => {
    const found = classOf(name)
    return found !== null && (found.flags & PUBLIC) !== 0 && !/\$\d/.test(name) && !name.endsWith('package-info')
}

const picked = new Set(['java/lang/Object', 'java/lang/String', 'java/lang/CharSequence'])
for (const file of entries.keys()) {
    if (!file.endsWith('.class')) continue
    const name = file.slice(0, -6)
    const top = name.split('$')[0]
    if (PREFIXES.some((prefix) => (prefix.endsWith('/') ? top.startsWith(prefix) && !top.slice(prefix.length).includes('/') : top === prefix)) && usable(name)) {
        picked.add(name)
    }
}
// The classes above come along, so that what a class takes over from them is there.
for (const name of [...picked]) {
    for (let above = classOf(name).above; above && usable(above) && !picked.has(above); above = classOf(above).above) picked.add(above)
}

// ---- names ---------------------------------------------------------------------------------------

const WORDS = new Set(('as async await break const continue crate dyn else enum extern false fn for if impl in let loop match mod '
    + 'move mut pub ref return self Self static struct super trait true type unsafe use where while abstract become box '
    + 'do final macro override priv typeof unsized virtual yield try gen union safe raw auto void noreturn switch choose '
    + 'require with goto typedef variant define emit is catch').split(' '))
const HELPERS = new Set(['new', 'borrowed', 'owned', 'null', 'keep', 'raw', 'is_null', 'cast', 'deref'])
const safe = (word) => (WORDS.has(word) ? `${word}_` : word)

const modulesOf = (name) => name.split('/').slice(0, -1).map(safe)
const typeOf = (name) => name.split('/').pop().replaceAll('$', '_')
const pathOf = (name) => `crate::${[...modulesOf(name), typeOf(name)].join('::')}`
const OBJECT = 'java/lang/Object'

// Two classes may come down to one CRust name (A_B and A$B): the first keeps it.
const taken = new Map()
for (const name of [...picked].sort()) {
    const path = pathOf(name)
    if (taken.has(path)) picked.delete(name)
    else taken.set(path, name)
}

// ---- types ---------------------------------------------------------------------------------------

const PRIMITIVES = {
    Z: { crs: 'bool', kind: 'BOOLEAN', read: 'u8', java: 'boolean' },
    B: { crs: 'i8', kind: 'BYTE', read: 'i8', java: 'byte' },
    C: { crs: 'u16', kind: 'CHAR', read: 'u16', java: 'char' },
    S: { crs: 'i16', kind: 'SHORT', read: 'i16', java: 'short' },
    I: { crs: 'i32', kind: 'INT', read: 'i32', java: 'int' },
    J: { crs: 'i64', kind: 'LONG', read: 'i64', java: 'long' },
    F: { crs: 'f32', kind: 'FLOAT', read: 'f32', java: 'float' },
    D: { crs: 'f64', kind: 'DOUBLE', read: 'f64', java: 'double' }
}
const TEXT = new Set(['java/lang/String', 'java/lang/CharSequence'])

// (Landroid/content/Context;I)V → the parameter types and what comes back. null when an array is in it.
function signatureOf(descriptor) {
    const types = []
    let at = 1
    let array = false
    const one = () => {
        const letter = descriptor[at]
        if (letter === '[') { array = true; at++; return one() }
        if (letter === 'L') {
            const end = descriptor.indexOf(';', at)
            const name = descriptor.slice(at + 1, end)
            at = end + 1
            return { object: name }
        }
        at++
        return letter === 'V' ? { nothing: true } : { primitive: letter }
    }
    while (descriptor[at] !== ')') types.push(one())
    at++
    const back = one()
    return array ? null : { params: types, back }
}

// The class a type is written as: itself when it is written out, else the nearest class above that is, else Object.
const writtenAs = (name) => {
    for (let at = name; at; at = classOf(at) ? classOf(at).above : null) {
        if (picked.has(at)) return at
    }
    return OBJECT
}
const simple = (type) => (type.primitive ? PRIMITIVES[type.primitive].java : type.object.split('/').pop().replaceAll('$', '_'))

// ---- one class -----------------------------------------------------------------------------------

const counts = { classes: 0, methods: 0, constants: 0, listeners: 0, arrays: 0, clashes: 0 }

// The CRust names of a class's methods. Constructors are the methods named <init>.
function nameMethods(methods) {
    const groups = new Map()
    for (const method of methods) {
        const name = method.name === '<init>' ? 'new' : method.name
        if (!groups.has(name)) groups.set(name, [])
        groups.get(name).push(method)
    }
    const named = []
    const used = new Set()
    for (const [name, group] of groups) {
        const base = name !== 'new' && (WORDS.has(name) || HELPERS.has(name)) ? `${name}_` : name
        const numbers = (method) => method.signature.params.filter((type) => type.primitive).length
        const ranked = [...group].sort((a, b) => a.signature.params.length - b.signature.params.length || numbers(a) - numbers(b))
        const first = ranked[0]
        const second = ranked[1]
        const plain = !second || first.signature.params.length < second.signature.params.length || numbers(first) < numbers(second)
        for (const method of ranked) {
            let crs = method === first && plain ? base : `${base}_${method.signature.params.map(simple).join('_')}`
            for (let n = 2; used.has(crs); n++) crs = `${crs.replace(/_\d+$/, '')}_${n}`
            used.add(crs)
            named.push({ ...method, crs })
        }
    }
    return named
}

// The parameters of a method: how each is written, what is made ready before the call, and what goes over.
function paramsOf(signature) {
    const names = new Set()
    const fresh = (wanted) => {
        let name = safe(wanted)
        for (let n = 2; names.has(name); n++) name = `${wanted}${n}`
        names.add(name)
        return name
    }
    return signature.params.map((type) => {
        if (type.primitive) {
            const name = fresh(type.primitive === 'Z' ? 'flag' : 'value')
            const over = type.primitive === 'F' ? `crate::jni::float(${name})` : type.primitive === 'D' ? `crate::jni::double(${name})` : type.primitive === 'J' ? name : `${name} as i64`
            return { written: `${PRIMITIVES[type.primitive].crs} ${name}`, ready: null, over }
        }
        if (TEXT.has(type.object)) {
            const name = fresh('text')
            return { written: `&str ${name}`, ready: `crate::jni::Ref ${name}_ref = crate::jni::text(${name});`, over: `${name}_ref.raw() as i64` }
        }
        const simpleName = type.object.split('/').pop().split('$').pop()
        const name = fresh(simpleName[0].toLowerCase() + simpleName.slice(1))
        return { written: `&${pathOf(writtenAs(type.object))} ${name}`, ready: null, over: `${name}.raw() as i64` }
    })
}

const cstr = (text) => `c"${text}"`

function writeMethod(lines, pad, owner, method, isAbstractClass) {
    const params = paramsOf(method.signature)
    const fixed = (method.flags & STATIC) !== 0
    const constructor = method.name === '<init>'
    if (constructor && isAbstractClass) return
    const back = method.signature.back
    const type = pathOf(owner)
    let returns = 'void'
    if (constructor) returns = type
    else if (back.primitive) returns = PRIMITIVES[back.primitive].crs
    else if (back.object === 'java/lang/String') returns = 'std::string::String'
    else if (back.object) returns = pathOf(writtenAs(back.object))

    const self = fixed || constructor ? [] : ['&self']
    lines.push(`${pad}pub ${returns} ${method.crs}(${[...self, ...params.map((p) => p.written)].join(', ')}) {`)
    lines.push(`${pad}    static crate::jni::Member M = crate::jni::Member { class = ${cstr(owner)}, name = ${cstr(method.name)}, signature = ${cstr(method.descriptor)}, fixed = ${fixed}, id = crate::jni::EMPTY };`)
    for (const param of params) if (param.ready) lines.push(`${pad}    ${param.ready}`)
    const args = `&[${params.map((p) => p.over).join(', ')}]`
    const call = (kind, read) => (fixed
        ? `crate::jni::call_static::<${read}>(crate::jni::${kind}, &M, ${args})`
        : `crate::jni::call::<${read}>(crate::jni::${kind}, self.raw(), &M, ${args})`)
    if (constructor) lines.push(`${pad}    return(${type}::owned(crate::jni::construct(&M, ${args})));`)
    else if (back.nothing) lines.push(`${pad}    ${call('VOID', '()')};`)
    else if (back.primitive === 'Z') lines.push(`${pad}    return(${call('BOOLEAN', 'u8')} != 0);`)
    else if (back.primitive) lines.push(`${pad}    return(${call(PRIMITIVES[back.primitive].kind, PRIMITIVES[back.primitive].read)});`)
    else if (back.object === 'java/lang/String') lines.push(`${pad}    return(crate::jni::text_of(${call('OBJECT', 'usize')} as crate::jni::Raw));`)
    else lines.push(`${pad}    return(${returns}::owned(${call('OBJECT', 'usize')} as crate::jni::Raw));`)
    lines.push(`${pad}}`)
    lines.push('')
    counts.methods++
}

// A constant of a class, as CRust writes its value. null when it has no plain form.
function constantOf(field) {
    const value = field.value
    const letter = field.descriptor
    if (value === null) return null
    if (letter === 'Z') return { type: 'bool', text: value.int !== 0 ? 'true' : 'false' }
    if ('BSI'.includes(letter) && letter.length === 1) return { type: PRIMITIVES[letter].crs, text: String(value.int) }
    if (letter === 'C') return { type: 'u16', text: String(value.int) }
    if (letter === 'J') return { type: 'i64', text: String(value.long) }
    if (letter === 'F' || letter === 'D') {
        const number = letter === 'F' ? value.float : value.double
        if (!Number.isFinite(number)) return null
        const text = String(number)
        return { type: letter === 'F' ? 'f32' : 'f64', text: /[.e]/.test(text) ? text.replace(/e\+?/, 'e') : `${text}.0` }
    }
    if (letter === 'Ljava/lang/String;' && value.string !== undefined && !/[\u0000-\u001f\\"\ud800-\udfff]/.test(value.string)) {
        return { type: "&'static str", text: `"${value.string}"` }
    }
    return null
}

function writeClass(lines, depth, name) {
    const found = classOf(name)
    const pad = '    '.repeat(depth)
    const inner = `${pad}    `
    const type = typeOf(name)
    const path = pathOf(name)
    const face = (found.flags & INTERFACE) !== 0
    const above = name === OBJECT ? null : face ? OBJECT : writtenAs(found.above || OBJECT)

    lines.push(`${pad}// ${name.replaceAll('/', '.').replaceAll('$', '.')}`)
    lines.push(`${pad}#[repr(transparent)]`)
    lines.push(`${pad}pub struct ${type} {`)
    lines.push(`${inner}pub crate::jni::Ref object;`)
    lines.push(`${pad}}`)
    lines.push('')
    lines.push(`${pad}impl crate::jni::Java for ${type} {}`)
    lines.push('')
    if (above) {
        lines.push(`${pad}impl std::ops::Deref for ${type} {`)
        lines.push(`${inner}typedef ${pathOf(above)} Target;`)
        lines.push('')
        lines.push(`${inner}&${pathOf(above)} deref(&self) {`)
        lines.push(`${inner}    return(crate::jni::up(self));`)
        lines.push(`${inner}}`)
        lines.push(`${pad}}`)
        lines.push('')
    }

    lines.push(`${pad}impl ${type} {`)
    // What every class has: made from a reference Java handed in, from one a call gave back, empty, and kept.
    lines.push(`${inner}pub ${path} borrowed(crate::jni::Raw raw) {`)
    lines.push(`${inner}    return(${path} { object = crate::jni::Ref::borrowed(raw) });`)
    lines.push(`${inner}}`)
    lines.push('')
    lines.push(`${inner}pub ${path} owned(crate::jni::Raw raw) {`)
    lines.push(`${inner}    return(${path} { object = crate::jni::Ref::local(raw) });`)
    lines.push(`${inner}}`)
    lines.push('')
    lines.push(`${inner}pub ${path} null() {`)
    lines.push(`${inner}    return(${path} { object = crate::jni::Ref::null() });`)
    lines.push(`${inner}}`)
    lines.push('')
    lines.push(`${inner}pub ${path} keep(&self) {`)
    lines.push(`${inner}    return(${path} { object = self.object.keep() });`)
    lines.push(`${inner}}`)
    lines.push('')
    if (name === OBJECT) {
        lines.push(`${inner}pub crate::jni::Raw raw(&self) {`)
        lines.push(`${inner}    return(self.object.raw());`)
        lines.push(`${inner}}`)
        lines.push('')
        lines.push(`${inner}pub bool is_null(&self) {`)
        lines.push(`${inner}    return(self.object.raw().is_null());`)
        lines.push(`${inner}}`)
        lines.push('')
        lines.push(`${inner}pub &T cast<crate::jni::Java T>(&self) {`)
        lines.push(`${inner}    return(crate::jni::up(self));`)
        lines.push(`${inner}}`)
        lines.push('')
    }

    // The methods: public ones, without the copies the Java compiler adds.
    const methods = []
    const seen = new Set()
    for (const method of found.methods) {
        if ((method.flags & PUBLIC) === 0 || (method.flags & (BRIDGE | SYNTHETIC)) !== 0 || method.name === '<clinit>') continue
        const signature = signatureOf(method.descriptor)
        if (signature === null) { counts.arrays++; continue }
        const key = `${method.name}(${method.descriptor.slice(0, method.descriptor.indexOf(')'))}`
        if (seen.has(key) || method.name.includes('$')) continue
        seen.add(key)
        methods.push({ ...method, signature })
    }
    const named = nameMethods(methods)
    const used = new Set(named.map((method) => method.crs))

    for (const field of found.fields) {
        const constant = (field.flags & PUBLIC) !== 0 && (field.flags & STATIC) !== 0 && (field.flags & FINAL) !== 0 ? constantOf(field) : null
        if (constant === null) continue
        const fieldName = safe(field.name)
        if (used.has(fieldName) || HELPERS.has(fieldName)) { counts.clashes++; continue }
        used.add(fieldName)
        lines.push(`${inner}pub const ${constant.type} ${fieldName} = ${constant.text};`)
        counts.constants++
    }
    if (lines[lines.length - 1] !== '') lines.push('')

    // A listener: an interface with one method to answer, which gives nothing back and takes objects.
    const open = found.methods.filter((method) => (method.flags & ABSTRACT) !== 0 && (method.flags & STATIC) === 0)
    if (face && open.length === 1 && !used.has('new')) {
        const signature = signatureOf(open[0].descriptor)
        if (signature !== null && signature.back.nothing && signature.params.every((type) => type.object)) {
            const types = signature.params.map((type) => pathOf(writtenAs(type.object)))
            lines.push(`${inner}// ${open[0].name}: answered by a closure.`)
            lines.push(`${inner}pub ${path} new(impl FnMut(${types.map((t) => `&${t}`).join(', ')}) + 'static run) {`)
            lines.push(`${inner}    mut auto run = run;`)
            lines.push(`${inner}    crate::jni::Answer answer = Box::new(move (&[crate::jni::Raw] ${types.length > 0 ? 'args' : '_args'}) -> {`)
            lines.push(`${inner}        run(${types.map((t, n) => `&${t}::borrowed(args[${n}])`).join(', ')});`)
            lines.push(`${inner}    });`)
            lines.push('')
            lines.push(`${inner}    return(${path}::owned(crate::jni::implement(${cstr(name)}, answer)));`)
            lines.push(`${inner}}`)
            lines.push('')
            counts.listeners++
        }
    }

    for (const method of named) writeMethod(lines, inner, name, method, (found.flags & ABSTRACT) !== 0)
    while (lines[lines.length - 1] === '') lines.pop()
    lines.push(`${pad}}`)
    lines.push('')
    counts.classes++
}

// ---- the files: one for each top package, its packages as modules inside --------------------------

const tree = { modules: new Map(), classes: [] }
for (const name of [...picked].sort()) {
    let at = tree
    for (const part of modulesOf(name)) {
        if (!at.modules.has(part)) at.modules.set(part, { modules: new Map(), classes: [] })
        at = at.modules.get(part)
    }
    at.classes.push(name)
}

function writeModule(lines, depth, node) {
    for (const name of node.classes) writeClass(lines, depth, name)
    for (const [part, below] of node.modules) {
        lines.push(`${'    '.repeat(depth)}pub mod ${part} {`)
        writeModule(lines, depth + 1, below)
        while (lines[lines.length - 1] === '') lines.pop()
        lines.push(`${'    '.repeat(depth)}}`)
        lines.push('')
    }
}

const NOTE = `// Written out by crust/android/generate.mjs from ${JAR.split('/').slice(-2).join('/')}: do not change by hand.\n// generate.mjs 가 찍어 낸 파일. 손으로 고치지 않는다.\n`
mkdirSync(OUT, { recursive: true })
const tops = []
for (const [part, node] of tree.modules) {
    const lines = []
    writeModule(lines, 0, node)
    writeFileSync(`${OUT}/${part}.crs`, `${NOTE}\n${lines.join('\n')}`)
    tops.push(part)
}
writeFileSync(`${OUT}/lib.crs`, `${NOTE}#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]\n\n#[path = "jni.crs"]\npub mod jni;\n\n${tops.map((part) => `#[path = "${part}.crs"]\npub mod ${part};\n`).join('\n')}`)

console.log(`${counts.classes} classes, ${counts.methods} methods, ${counts.constants} constants, ${counts.listeners} listeners made from closures`)
console.log(`left out: ${counts.arrays} methods with arrays, ${counts.clashes} constants named like a method`)
