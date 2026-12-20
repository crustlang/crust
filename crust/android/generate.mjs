// Writes the Android classes out as CRust: reads android.jar (the class files of the SDK) and gives each public
// class a CRust type whose methods go across the bridge to Java (src/jni.crs).
//   node generate.mjs <android.jar> <out folder> [prefix ...]
//   node generate.mjs <android.jar> --extend <out folder> [other.jar ...] <Class:method,method> ...
//   node generate.mjs <android.jar> --bind <out folder> <other.jar> ...
// A prefix picks classes by their Java name with slashes: android/widget/ takes the package, android/net/Uri
// one class, and the classes above a picked one come along. With no prefix every public class is written out.
//
// What a class becomes:
//   a type            android.widget.Button → android::widget::Button; a class inside a class joins the names
//                     with _ (View.OnClickListener → View_OnClickListener)
//   its type parameters   List<E> stays List<E>: list.get(0) gives an E. A type written with none means Object
//                     (List is List<Object>), as Java's raw types do
//   the class above   read through: a Button is used as a TextView, a View, an Object without a word
//   a constructor     Button::new(context)
//   a method          button.setText("…"); a static one Toast::makeText(…)
//   a constant        LinearLayout::VERTICAL
//   a field           params.width(), params.set_width(8); a static one Build::MODEL()
//   an interface      answered by a closure when it leaves one method open,
//                     View_OnClickListener::new((&View v) -> { … }), and by a type that fills in X_Methods for
//                     any number of them: TextWatcher::implement(mine)
// Java lets several methods share a name; CRust has one function to a name. The one with the fewest parameters
// keeps the plain name (among those, the one with the fewest numbers in it: setText(CharSequence) before
// setText(int); and then the one with the smaller numbers: setColor(int) before setColor(long)); the others get
// their parameter types behind the name: setText_int, setColor_long, new_Context_AttributeSet.
// Text goes in as &str and comes back as String; an array of numbers goes in as &mut [T] (Java may write into
// it) and comes back as a Vec; arrays of arrays, however deep, go in in whatever form CRust has them (its own
// arrays, i32 grid[2][3]; Vecs of Vecs; slices of slices) and come back as Vecs of Vecs.
//
// --bind writes the classes of other jars out for an app that stands on the library: <out>/bound.crs, to be
// brought in as `mod bound;` at the root of the app. The app puts the jar's classes into its own classes.dex.
//
// --extend writes a Java class that stands below the class named and passes the methods named on to CRust
// (dev.crust.gen.View_Crust for android/view/View), and the CRust that goes with it: the trait View_Over with
// one method for each, and View_Crust::new(mine, context).
//
// 안드로이드 클래스를 CRust 로 찍어 낸다. android.jar 를 읽어 공개 클래스마다 CRust 타입을 만들고,
// 그 메서드는 자바로 가는 다리(src/jni.crs)를 건넌다. 타입 매개변수는 그대로 남는다(List<E>).
// 자바는 같은 이름의 메서드를 여럿 둘 수 있고 CRust 는 이름 하나에 함수 하나다. 매개변수가 가장 적은 것이 이름을
// 그대로 갖고(그중에서는 숫자가 가장 적은 것, 그다음은 숫자가 작은 타입인 것), 나머지는 이름 뒤에 매개변수 타입이 붙는다.
// --bind 는 다른 jar 의 클래스를 앱에 묶고, --extend 는 이름을 준 클래스 아래에 서는 자바 클래스와 거기에 맞는 CRust 를 찍어 낸다.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { inflateRawSync } from 'node:zlib'

const [JAR, ...REST] = process.argv.slice(2)
const EXTEND = REST[0] === '--extend'
const BIND = REST[0] === '--bind'
const OUT = EXTEND || BIND ? REST[1] : REST[0]
const GIVEN = REST.slice(EXTEND || BIND ? 2 : 1)
if (!JAR || !OUT || ((EXTEND || BIND) && GIVEN.length === 0)) {
    console.log('node generate.mjs <android.jar> <out folder> [prefix ...]\nnode generate.mjs <android.jar> --extend <out folder> <Class:method,method> ...\nnode generate.mjs <android.jar> --bind <out folder> <other.jar> ...')
    process.exit(2)
}
// Where the classes written out are found from the code being written: in this crate, or in the library.
const ROOT = EXTEND || BIND ? 'sdk' : 'crate'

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
        entries.set(name, { packed: zip.readUInt16LE(at + 10), size: zip.readUInt32LE(at + 20), header: zip.readUInt32LE(at + 42), zip })
        at += 46 + nameLength + zip.readUInt16LE(at + 30) + zip.readUInt16LE(at + 32)
    }
    return entries
}

function zipBytes(entry) {
    const zip = entry.zip
    const start = entry.header + 30 + zip.readUInt16LE(entry.header + 26) + zip.readUInt16LE(entry.header + 28)
    const bytes = zip.subarray(start, start + entry.size)
    return entry.packed === 0 ? bytes : inflateRawSync(bytes)
}

// ---- a class file --------------------------------------------------------------------------------

const PUBLIC = 0x0001
const PROTECTED = 0x0004
const STATIC = 0x0008
const FINAL = 0x0010
const BRIDGE = 0x0040
const INTERFACE = 0x0200
const ABSTRACT = 0x0400
const SYNTHETIC = 0x1000

// The parts of a class file this tool needs: names, flags, fields with their constant values, methods, and
// the signatures that keep the type parameters (the descriptors have lost them).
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
    // The attributes at the place: the constant value and the signature are kept, the rest stepped over.
    const attributes = (into) => {
        for (let a = u2(); a > 0; a--) {
            const attribute = text(u2())
            const length = u4()
            if (attribute === 'ConstantValue') {
                const entry = pool[bytes.readUInt16BE(at)]
                into.value = entry.tag === 8 ? { string: text(entry.ref) } : entry
            } else if (attribute === 'Signature') {
                into.generic = text(bytes.readUInt16BE(at))
            }
            at += length
        }
    }
    const members = () => {
        const found = []
        for (let n = u2(); n > 0; n--) {
            const member = { flags: u2(), name: text(u2()), descriptor: text(u2()), value: null, generic: null }
            attributes(member)
            found.push(member)
        }
        return found
    }
    const found = { flags, name, above, faces, fields: members(), methods: members(), generic: null }
    attributes(found)
    return found
}

// ---- which classes -------------------------------------------------------------------------------

const entries = zipEntries(jar)
// The classes of the other jars (named with --bind, or in front of the classes to --extend): found like
// Android's own, written out apart.
const extras = new Set()
const JARS = EXTEND || BIND ? GIVEN.filter((item) => item.endsWith('.jar')) : []
for (const path of JARS) {
    for (const [file, entry] of zipEntries(readFileSync(path))) {
        entries.set(file, entry)
        if (file.endsWith('.class')) extras.add(file.slice(0, -6))
    }
}
const parsed = new Map()
const classOf = (name) => {
    if (!parsed.has(name)) {
        const entry = entries.get(`${name}.class`)
        parsed.set(name, entry ? parseClass(zipBytes(entry)) : null)
    }
    return parsed.get(name)
}

// A class that is written out: public, and no class without a name (Outer$1).
const usable = (name) => {
    const found = classOf(name)
    return found !== null && (found.flags & PUBLIC) !== 0 && !/\$\d/.test(name) && !name.endsWith('package-info')
}

const picked = new Set(['java/lang/Object', 'java/lang/String', 'java/lang/CharSequence', 'java/lang/Throwable'])
const wanted = (top) => EXTEND || BIND || GIVEN.length === 0
    || GIVEN.some((prefix) => (prefix.endsWith('/') ? top.startsWith(prefix) && !top.slice(prefix.length).includes('/') : top === prefix))
for (const file of entries.keys()) {
    if (!file.endsWith('.class')) continue
    const name = file.slice(0, -6)
    if (wanted(name.split('$')[0]) && usable(name)) picked.add(name)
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
const HELPERS = new Set(['new', 'borrowed', 'owned', 'null', 'keep', 'raw', 'is_null', 'cast', 'is_a', 'deref', 'implement', 'from_text'])
const safe = (word) => (WORDS.has(word) ? `${word}_` : word)

const modulesOf = (name) => name.split('/').slice(0, -1).map(safe)
const typeOf = (name) => name.split('/').pop().replaceAll('$', '_')
const pathOf = (name) => `${extras.has(name) ? 'crate::bound' : ROOT}::${[...modulesOf(name), typeOf(name)].join('::')}`
const OBJECT = 'java/lang/Object'
const JNI = `${ROOT}::jni`
const cstr = (text) => `c"${text}"`

// Two classes may come down to one CRust name (A_B and A$B): the first keeps it.
const taken = new Map()
for (const name of [...picked].sort()) {
    const path = pathOf(name)
    if (taken.has(path)) picked.delete(name)
    else taken.set(path, name)
}

// ---- types ---------------------------------------------------------------------------------------

const PRIMITIVES = {
    Z: { crs: 'bool', kind: 'BOOLEAN', read: 'u8', java: 'boolean', zero: 'false', box: 'Boolean' },
    B: { crs: 'i8', kind: 'BYTE', read: 'i8', java: 'byte', zero: '0', box: 'Byte' },
    C: { crs: 'u16', kind: 'CHAR', read: 'u16', java: 'char', zero: '0', box: 'Character' },
    S: { crs: 'i16', kind: 'SHORT', read: 'i16', java: 'short', zero: '0', box: 'Short' },
    I: { crs: 'i32', kind: 'INT', read: 'i32', java: 'int', zero: '0', box: 'Integer' },
    J: { crs: 'i64', kind: 'LONG', read: 'i64', java: 'long', zero: '0', box: 'Long' },
    F: { crs: 'f32', kind: 'FLOAT', read: 'f32', java: 'float', zero: '0.0', box: 'Float' },
    D: { crs: 'f64', kind: 'DOUBLE', read: 'f64', java: 'double', zero: '0.0', box: 'Double' }
}
const TEXT = new Set(['java/lang/String', 'java/lang/CharSequence'])

// One type of a descriptor or a signature, starting at `at`, and where it ends:
// { primitive | nothing | object, args | variable } with dims for arrays. In a signature a class may carry type
// arguments (Ljava/util/List<TE;>;) and a type may be a type parameter (TE;).
function typeAt(text, at) {
    let dims = 0
    while (text[at] === '[') { dims++; at++ }
    const letter = text[at]
    if (letter === 'T') {
        const end = text.indexOf(';', at)
        return { type: { variable: text.slice(at + 1, end), dims }, end: end + 1 }
    }
    if (letter !== 'L') return { type: letter === 'V' ? { nothing: true, dims } : { primitive: letter, dims }, end: at + 1 }
    let name = ''
    let args = null
    at++
    for (;;) {
        const start = at
        while (!'<;.'.includes(text[at])) at++
        name += text.slice(start, at)
        args = null
        if (text[at] === '<') {
            args = []
            at++
            while (text[at] !== '>') {
                if (text[at] === '*') { args.push(null); at++; continue }
                const wild = text[at] === '+' || text[at] === '-' ? text[at++] : null
                const inner = typeAt(text, at)
                args.push(wild ? { ...inner.type, wild } : inner.type)
                at = inner.end
            }
            at++
        }
        if (text[at] === '.') { name += '$'; at++; continue }
        return { type: { object: name, args, dims }, end: at + 1 }
    }
}

// <T:Ljava/lang/Object;U::Ljava/lang/Comparable<TU;>;> at `at`: the names, and where the list ends.
function typeParamsAt(text, at) {
    const names = []
    if (text[at] !== '<') return { names, end: at }
    at++
    while (text[at] !== '>') {
        const colon = text.indexOf(':', at)
        names.push(text.slice(at, colon))
        at = colon
        while (text[at] === ':') {
            at++
            if ('LT['.includes(text[at])) at = typeAt(text, at).end
        }
    }
    return { names, end: at + 1 }
}

// The type parameters of a class, by its own signature (one that is a word of the language is not kept).
const paramsMemo = new Map()
function classParams(name) {
    if (!paramsMemo.has(name)) {
        const found = classOf(name)
        const names = found && found.generic ? typeParamsAt(found.generic, 0).names : []
        paramsMemo.set(name, names.some((param, n) => WORDS.has(param) || names.indexOf(param) !== n) ? [] : names)
    }
    return paramsMemo.get(name)
}

// (Landroid/content/Context;I)V → the parameter types and what comes back, with the type parameters the
// signature keeps when it tells of the same parameters; `own` are the method's own type parameters.
function signatureOf(member) {
    const plain = (text) => {
        const params = []
        let at = text.indexOf('(') + 1
        while (text[at] !== ')') {
            const found = typeAt(text, at)
            params.push(found.type)
            at = found.end
        }
        return { params, back: typeAt(text, at + 1).type }
    }
    const erased = plain(member.descriptor)
    if (!member.generic) return { ...erased, own: [] }
    const own = typeParamsAt(member.generic, 0)
    const kept = plain(member.generic.slice(own.end))
    if (kept.params.length !== erased.params.length) return { ...erased, own: [] }
    // A type parameter is remembered with the class it comes down to in the descriptor.
    const merge = (generic, flat) => (generic.variable ? { ...generic, object: flat.object }
        : generic.object && flat.object ? generic : flat)
    return { params: kept.params.map((type, n) => merge(type, erased.params[n])), back: merge(kept.back, erased.back), own: own.names.filter((name) => !WORDS.has(name)) }
}

// The type of a field, the same way.
function fieldType(field) {
    const flat = typeAt(field.descriptor, 0).type
    if (!field.generic) return flat
    const generic = typeAt(field.generic, 0).type
    return generic.variable ? { ...generic, object: flat.object } : generic.object && flat.object ? generic : flat
}

// The class a type is written as: itself when it is written out, else the nearest class above that is, else Object.
const writtenAs = (name) => {
    for (let at = name; at; at = classOf(at) ? classOf(at).above : null) {
        if (picked.has(at)) return at
    }
    return OBJECT
}

// The type parameters that may be named where the code is being written (the class's, then the method's).
let SCOPE = []

// While the parameters of a call are written: the names made for the wildcards in their types (List<?>,
// Collection<? extends E>). Each takes any type argument, as Java's wildcard does. null: no names are made,
// and a wildcard is read as its bound, or as Object.
let WILDS = null

const isNumber = (type) => type.primitive !== undefined
const isText = (type) => !type.variable && type.object !== undefined && TEXT.has(type.object)
const isString = (type) => !type.variable && type.object === 'java/lang/String'
const simple = (type) => (isNumber(type) ? PRIMITIVES[type.primitive].java : type.object.split('/').pop().replaceAll('$', '_')) + 'Array'.repeat(type.dims)

// A class type as CRust writes it, with its type arguments: List<E>, Map<String, Object>.
function classPath(type) {
    if (type.variable && SCOPE.includes(type.variable)) return type.variable
    const name = writtenAs(type.object)
    const params = classParams(name)
    if (params.length === 0 || name !== type.object || type.variable || !type.args || type.args.length !== params.length) return pathOf(name)
    const arg = (inner) => {
        if (WILDS && (inner === null || inner.wild)) {
            WILDS.push(`W${WILDS.length + 1}`)
            return WILDS[WILDS.length - 1]
        }
        if (inner === null || inner.wild === '-' || inner.dims || isNumber(inner) || (!inner.object && !inner.variable)) return pathOf(OBJECT)
        return inner.variable && !SCOPE.includes(inner.variable) ? pathOf(OBJECT) : classPath(inner)
    }
    return `${pathOf(name)}<${type.args.map(arg).join(', ')}>`
}

// One element of a type (what an array of it holds).
const one = (type) => (isNumber(type) ? PRIMITIVES[type.primitive].crs : isString(type) ? 'std::string::String' : classPath(type))

// What a call gives back, as CRust writes the type.
const backType = (type) => (type.nothing ? 'void' : `${'std::vec::Vec<'.repeat(type.dims)}${one(type)}${'>'.repeat(type.dims)}`)

// The Java name of the rows of an array, `depth` levels down: [I, [[Ljava/lang/String;
const rowClass = (type, depth) => cstr(`${'['.repeat(depth)}${isNumber(type) ? type.primitive : `L${type.object};`}`)

// A reference that a call gave back (the expression `raw`), as a value of the type.
function backValue(type, raw, depth = type.dims) {
    if (depth > 1) return `${JNI}::unnest(${raw}, (${JNI}::Raw row) -> ${backValue(type, 'row', depth - 1)})`
    if (depth === 1 && isNumber(type)) return `${JNI}::numbers::<${PRIMITIVES[type.primitive].crs}>(${raw})`
    if (depth === 1 && isString(type)) return `${JNI}::texts_of(${raw})`
    if (depth === 1) return `${JNI}::made_all::<${classPath(type)}>(${raw})`
    if (isString(type)) return `${JNI}::text_of(${raw})`
    return `${JNI}::made::<${classPath(type)}>(${raw})`
}

// One cell of an array as a call takes it: i32, &str, &View.
const cellType = (type) => (isNumber(type) ? PRIMITIVES[type.primitive].crs : isText(type) ? '&str' : `&${classPath(type)}`)

// The Java array made of ours (the expression `value`). Below the top, each level of rows is a type of the
// caller's, named in `rows`, that is read as a slice with cells().
function arrayValue(type, value, rows, depth = type.dims) {
    if (depth > 1) return `${JNI}::nest(${rowClass(type, depth - 1)}, ${value}, (&${rows[0]} row) -> ${arrayValue(type, `${JNI}::Row::cells(row)`, rows.slice(1), depth - 1)})`
    if (isNumber(type)) return `${JNI}::array(${value})`
    return isText(type) ? `${JNI}::texts(${value})` : `${JNI}::objects(${value})`
}

// ---- one class -----------------------------------------------------------------------------------

const counts = { classes: 0, generic: 0, methods: 0, constants: 0, fields: 0, listeners: 0, faces: 0, clashes: 0 }

// The CRust names of a class's methods. Constructors are the methods named <init>.
function nameMethods(methods, reserved = new Set()) {
    const groups = new Map()
    for (const method of methods) {
        const name = method.name === '<init>' ? 'new' : method.name
        if (!groups.has(name)) groups.set(name, [])
        groups.get(name).push(method)
    }
    const named = []
    const used = new Set(reserved)
    for (const [name, group] of groups) {
        const base = name !== 'new' && (WORDS.has(name) || HELPERS.has(name)) ? `${name}_` : name
        const numbers = (method) => method.signature.params.filter(isNumber).length
        const width = (method) => method.signature.params.reduce((sum, type) => sum + (isNumber(type) ? 'ZBCSIFJD'.indexOf(type.primitive) : 0), 0)
        const order = (a, b) => a.signature.params.length - b.signature.params.length || numbers(a) - numbers(b) || width(a) - width(b)
        const ranked = [...group].sort(order)
        const first = ranked[0]
        const second = ranked[1]
        const plain = !second || order(first, second) < 0
        for (const method of ranked) {
            let crs = method === first && plain ? base : `${base}_${method.signature.params.map(simple).join('_')}`
            for (let n = 2; used.has(crs); n++) crs = `${crs.replace(/_\d+$/, '')}_${n}`
            used.add(crs)
            named.push({ ...method, crs })
        }
    }
    return named
}

// Names for the parameters of one method, made from their types.
function namer() {
    const names = new Set()
    return (type) => {
        let wanted = 'value'
        if (type.dims) wanted = isText(type) ? 'texts' : 'items'
        else if (type.primitive === 'Z') wanted = 'flag'
        else if (isText(type)) wanted = 'text'
        else if (type.object) {
            const last = type.object.split('/').pop().split('$').pop()
            wanted = last[0].toLowerCase() + last.slice(1)
        }
        let name = safe(wanted)
        for (let n = 2; names.has(name); n++) name = `${wanted}${n}`
        names.add(name)
        return name
    }
}

// The parameters of a call into Java: how each is written, what is made ready before the call, what goes over,
// and what is brought back after it.
function paramsOf(signature, wild = true) {
    const fresh = namer()
    let levels = 0
    WILDS = wild ? [] : null
    const found = signature.params.map((type) => {
        const name = fresh(type)
        if (type.dims > 1) {
            // An array of arrays: the rows of each level are a type of the caller's (A1, A2, …).
            const rows = Array.from({ length: type.dims - 1 }, () => `A${++levels}`)
            // A cell that is a reference (text, an object) lives as long as the rows do: that is said with 'r.
            const cell = isNumber(type) ? cellType(type) : cellType(type).replace('&', "&'r ")
            const generics = rows.map((row, n) => `${JNI}::Row<${n + 1 < rows.length ? rows[n + 1] : cell}> ${row}`)
            return { written: `&[${rows[0]}] ${name}`, generics, lives: !isNumber(type), ready: `${JNI}::Ref ${name}_ref = ${arrayValue(type, name, rows)};`, over: `${name}_ref.raw() as i64` }
        }
        if (type.dims) {
            const written = isNumber(type) ? `&mut [${cellType(type)}]` : `&[${cellType(type)}]`
            const back = isNumber(type) ? `${JNI}::array_back(&${name}_ref, ${name});` : null
            return { written: `${written} ${name}`, ready: `${JNI}::Ref ${name}_ref = ${arrayValue(type, name, [])};`, over: `${name}_ref.raw() as i64`, after: back }
        }
        if (isNumber(type)) {
            const over = type.primitive === 'F' ? `${JNI}::float(${name})` : type.primitive === 'D' ? `${JNI}::double(${name})` : type.primitive === 'J' ? name : `${name} as i64`
            return { written: `${PRIMITIVES[type.primitive].crs} ${name}`, over }
        }
        if (isText(type)) {
            return { written: `&str ${name}`, ready: `${JNI}::Ref ${name}_ref = ${JNI}::text(${name});`, over: `${name}_ref.raw() as i64` }
        }
        return { written: `&${classPath(type)} ${name}`, over: `${JNI}::raw_of(${name}) as i64` }
    })
    found.wilds = WILDS || []
    WILDS = null
    return found
}

const member = (owner, method, fixed) => `static ${JNI}::Member M = ${JNI}::Member { class = ${cstr(owner)}, name = ${cstr(method.name)}, signature = ${cstr(method.descriptor)}, fixed = ${fixed}, id = ${JNI}::EMPTY };`

// The lines that make the call and hand its answer back. `call(kind, read)` writes the call for one kind.
function callLines(lines, pad, back, params, call) {
    for (const param of params) if (param.ready) lines.push(`${pad}${param.ready}`)
    const after = params.filter((param) => param.after).map((param) => param.after)
    const number = isNumber(back) && !back.dims
    let value = null
    if (back.nothing) lines.push(`${pad}${call('VOID', '()')};`)
    else if (number && back.primitive === 'Z') value = `${call('BOOLEAN', 'u8')} != 0`
    else if (number) value = call(PRIMITIVES[back.primitive].kind, PRIMITIVES[back.primitive].read)
    else value = backValue(back, `${call('OBJECT', 'usize')} as ${JNI}::Raw`)
    if (value !== null && after.length > 0) {
        lines.push(`${pad}${backType(back)} found = ${value};`)
        lines.push('')
    }
    for (const line of after) lines.push(`${pad}${line}`)
    if (value !== null) lines.push(`${pad}return(${after.length > 0 ? 'found' : value});`)
}

// The type parameters a method names itself (one named like the class's is the class's).
function ownParams(signature, outer) {
    const names = signature.own.filter((name, n, all) => !outer.includes(name) && all.indexOf(name) === n)
    return { names }
}

// <Java T, Row<i32> A1>: a method's own type parameters, then the rows of the arrays of arrays it takes.
function genericsText(names, params) {
    const all = [...(params.some((param) => param.lives) ? ["'r"] : []), ...[...names, ...(params.wilds || [])].map((name) => `${JNI}::Java ${name}`), ...params.flatMap((param) => param.generics || [])]
    return all.length > 0 ? `<${all.join(', ')}>` : ''
}

function writeMethod(lines, pad, owner, type, method, outer) {
    const own = ownParams(method.signature, outer)
    SCOPE = [...outer, ...own.names]
    const params = paramsOf(method.signature)
    const fixed = (method.flags & STATIC) !== 0
    const constructor = method.name === '<init>'
    const returns = constructor ? type : backType(method.signature.back)
    const self = fixed || constructor ? [] : ['&self']
    const args = `&[${params.map((p) => p.over).join(', ')}]`

    lines.push(`${pad}pub ${returns} ${method.crs}${genericsText(own.names, params)}(${[...self, ...params.map((p) => p.written)].join(', ')}) {`)
    lines.push(`${pad}    ${member(owner, method, fixed)}`)
    if (constructor) {
        for (const param of params) if (param.ready) lines.push(`${pad}    ${param.ready}`)
        lines.push(`${pad}    return(${JNI}::made::<${type}>(${JNI}::construct(&M, ${args})));`)
    } else {
        callLines(lines, `${pad}    `, method.signature.back, params, (kind, read) => (fixed
            ? `${JNI}::call_static::<${read}>(${JNI}::${kind}, &M, ${args})`
            : `${JNI}::call::<${read}>(${JNI}::${kind}, ${JNI}::raw_of(self), &M, ${args})`))
    }
    lines.push(`${pad}}`)
    lines.push('')
    SCOPE = outer
    counts.methods++
}

// A constant of a class, as CRust writes its value. null when it has no plain form.
function constantOf(field) {
    const value = field.value
    const letter = field.descriptor
    if (value === null) return null
    if (letter === 'Z') return { type: 'bool', text: value.int !== 0 ? 'true' : 'false' }
    if (letter.length === 1 && 'BSI'.includes(letter)) return { type: PRIMITIVES[letter].crs, text: String(value.int) }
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

// A field that is no constant: read by a function of its name, written by set_<name>.
function writeField(lines, pad, owner, field, used) {
    const type = fieldType(field)
    const fixed = (field.flags & STATIC) !== 0
    let getter = safe(field.name)
    if (used.has(getter) || HELPERS.has(getter)) getter = `${getter}_`
    const setter = `set_${field.name}`
    if (used.has(getter) || used.has(setter)) { counts.clashes++; return }
    used.add(getter)
    used.add(setter)
    const target = fixed ? 'std::ptr::null_mut()' : `${JNI}::raw_of(self)`
    const place = `static ${JNI}::Field F = ${JNI}::Field { class = ${cstr(owner)}, name = ${cstr(field.name)}, signature = ${cstr(field.descriptor)}, fixed = ${fixed}, id = ${JNI}::EMPTY };`

    lines.push(`${pad}pub ${backType(type)} ${getter}(${fixed ? '' : '&self'}) {`)
    lines.push(`${pad}    ${place}`)
    callLines(lines, `${pad}    `, type, [], (kind, read) => `${JNI}::get::<${read}>(${JNI}::${kind}, ${target}, &F)`)
    lines.push(`${pad}}`)
    lines.push('')
    if ((field.flags & FINAL) === 0 && !type.dims) {
        const [param] = paramsOf({ params: [type] }, false)
        const name = param.written.split(' ').pop()
        const value = type.primitive === 'Z' ? `${name} as u8` : isNumber(type) ? name : param.over.replace(' as i64', '')
        lines.push(`${pad}pub void ${setter}(${[...(fixed ? [] : ['&self']), param.written].join(', ')}) {`)
        lines.push(`${pad}    ${place}`)
        if (param.ready) lines.push(`${pad}    ${param.ready}`)
        lines.push(`${pad}    ${JNI}::set(${JNI}::${isNumber(type) ? PRIMITIVES[type.primitive].kind : 'OBJECT'}, ${target}, &F, ${value});`)
        lines.push(`${pad}}`)
        lines.push('')
    }
    counts.fields++
}

// ---- Java calling CRust: the arguments as they come (always objects) and the answer as it goes back --------

// An argument Java handed over (the expression `raw`) as the value a CRust method takes.
function arriving(type, raw) {
    if (type.dims) return `&${backValue(type, raw)}`
    if (isNumber(type)) return `<${PRIMITIVES[type.primitive].crs} as ${JNI}::Boxed>::unboxed(${raw})`
    if (isString(type)) return `&${JNI}::text_in(${raw})`
    return `&${JNI}::lent::<${classPath(type)}>(${raw})`
}

// How a CRust method that answers Java writes a parameter of the type.
function arrivingType(type) {
    if (type.dims) return `&[${backType({ ...type, dims: type.dims - 1 })}]`
    if (isNumber(type)) return PRIMITIVES[type.primitive].crs
    return isString(type) ? '&str' : `&${classPath(type)}`
}

// A Java array made of the Vecs a CRust method gave back (the expression `value`, a reference to them).
function outValue(type, value, depth) {
    if (depth > 1) return `${JNI}::nest(${rowClass(type, depth - 1)}, ${value}, (&${backType({ ...type, dims: depth - 1 })} row) -> ${outValue(type, 'row', depth - 1)})`
    if (isNumber(type)) return `${JNI}::array(${value})`
    return isString(type) ? `${JNI}::texts_out(${value})` : `${JNI}::objects_out(${value})`
}

// What a CRust method gave back (the expression `value`), as the reference Java takes.
function leaving(type, value) {
    if (type.dims) return `${outValue(type, `&${value}`, type.dims)}.give()`
    if (isNumber(type)) return `${JNI}::Boxed::boxed(${value})`
    return isString(type) ? `${JNI}::text(&${value}).give()` : `${JNI}::give(${value})`
}

// What a method gives back when nobody filled it in.
function zeroOf(type) {
    if (type.dims) return 'std::vec::Vec::new()'
    if (isNumber(type)) return PRIMITIVES[type.primitive].zero
    return isString(type) ? 'std::string::String::new()' : `${JNI}::none::<${classPath(type)}>()`
}

// What every Java object has: an interface may name these again, and Java answers them itself.
const OF_EVERY_OBJECT = new Set(['equals(Ljava/lang/Object;)Z', 'hashCode()I', 'toString()Ljava/lang/String;'])

// The methods of an interface that are its own: no static ones, none of the Java compiler's, none of every object's.
const ownMethods = (found) => found.methods.filter((method) => (method.flags & PUBLIC) !== 0
    && (method.flags & (STATIC | BRIDGE | SYNTHETIC)) === 0 && !method.name.includes('$') && !method.name.startsWith('<')
    && !OF_EVERY_OBJECT.has(method.name + method.descriptor))

// The methods of an interface that CRust code can answer, with their CRust names: the ones it leaves open, and
// the ones it gives a body of its own (default methods), which run as Java wrote them when they are left out.
// A method with type parameters of its own is answered with those read as the classes they come down to.
function answerable(found) {
    const open = ownMethods(found)
        .map((method) => ({ ...method, signature: { ...signatureOf(method), own: [] }, written: (method.flags & ABSTRACT) === 0 }))
    return nameMethods(open)
}

// The lines inside an answer: one branch for each method, picked by `test`.
function branches(lines, pad, methods, test, callOf, otherwise = null) {
    methods.forEach((method, n) => {
        const args = method.signature.params.map((type, at) => arriving(type, `args[${at}]`))
        const call = callOf(method, args)
        lines.push(`${pad}${n === 0 ? '' : '} else '}if(${test(method, n)}) {`)
        lines.push(`${pad}    ${method.signature.back.nothing ? `${call};` : `back = ${leaving(method.signature.back, call)};`}`)
    })
    // A call that is none of these is handed back to Java: a default method runs as Java wrote it.
    if (methods.length > 0 && otherwise) {
        lines.push(`${pad}} else {`)
        lines.push(`${pad}    ${otherwise}`)
    }
    if (methods.length > 0) lines.push(`${pad}}`)
}

const mutIf = (methods) => (methods.every((method) => method.signature.back.nothing) ? '' : 'mut ')

function writeFace(lines, inner, name, type, traitArgs, found, used) {
    const methods = answerable(found)
    const open = ownMethods(found).filter((method) => (method.flags & ABSTRACT) !== 0)
    const only = methods.find((method) => !method.written)
    if (methods.length === 0 || used.has('implement')) return
    const answerLines = (list, callOf) => {
        lines.push(`${inner}    ${JNI}::Answer answer = Box::new(move (&str name, &[${JNI}::Raw] args) -> {`)
        lines.push(`${inner}        ${mutIf(list)}${JNI}::Raw back = std::ptr::null_mut();`)
        lines.push('')
        branches(lines, `${inner}        `, list, (method) => `name == "${method.name}" && args.len() == ${method.signature.params.length}`, callOf, `${JNI}::pass();`)
        lines.push('')
        lines.push(`${inner}        return(back);`)
        lines.push(`${inner}    });`)
        lines.push('')
        lines.push(`${inner}    return(${JNI}::made::<${type}>(${JNI}::implement(${cstr(name)}, answer)));`)
        lines.push(`${inner}}`)
        lines.push('')
    }

    // One method left open: a closure answers it.
    if (open.length === 1 && only && only.name === open[0].name && only.descriptor === open[0].descriptor && !used.has('new')) {
        const types = only.signature.params.map(arrivingType)
        const gives = only.signature.back.nothing ? '' : ` -> ${backType(only.signature.back)}`
        lines.push(`${inner}// ${only.name}: answered by a closure.`)
        lines.push(`${inner}pub ${type} new(impl FnMut(${types.join(', ')})${gives} + 'static run) {`)
        lines.push(`${inner}    mut auto run = run;`)
        answerLines([only], (method, args) => `run(${args.join(', ')})`)
        counts.listeners++
    }

    // Any number of methods: a type that fills in the trait written out after this class.
    lines.push(`${inner}// Answered by a type that fills in ${typeOf(name)}_Methods. A method left out does nothing; one that Java gave`)
    lines.push(`${inner}// a body of its own (a default method) runs as Java wrote it.`)
    lines.push(`${inner}pub ${type} implement(impl ${pathOf(name)}_Methods${traitArgs} + 'static methods) {`)
    lines.push(`${inner}    mut auto methods = methods;`)
    answerLines(methods, (method, args) => `methods.${method.crs}(${args.join(', ')})`)
    counts.faces++
}

// The trait a type fills in to answer methods: each has a body, so only what matters is written.
function writeTrait(lines, pad, head, methods, first, bodyOf) {
    lines.push(`${pad}pub trait ${head} {`)
    for (const method of methods) {
        const fresh = namer()
        const params = method.signature.params.map((type) => `${arrivingType(type)} ${fresh(type)}`)
        const names = params.map((param) => param.split(' ').pop())
        lines.push(`${pad}    ${backType(method.signature.back)} ${method.crs}(${['&mut self', ...first, ...params].join(', ')}) {`)
        for (const line of [].concat(bodyOf(method, names) || [])) lines.push(`${pad}        ${line}`)
        lines.push(`${pad}    }`)
        lines.push('')
    }
    while (lines[lines.length - 1] === '') lines.pop()
    lines.push(`${pad}}`)
    lines.push('')
}

// What every class has: made from a reference Java handed in, from one a call gave back, empty, and kept.
function writeBasics(lines, inner, type) {
    for (const [name, made] of [['borrowed', `${JNI}::lent::<${type}>(raw)`], ['owned', `${JNI}::made::<${type}>(raw)`], ['null', `${JNI}::none::<${type}>()`], ['keep', `${JNI}::kept(self)`]]) {
        const param = name === 'null' ? '' : name === 'keep' ? '&self' : `${JNI}::Raw raw`
        lines.push(`${inner}pub ${type} ${name}(${param}) {`)
        lines.push(`${inner}    return(${made});`)
        lines.push(`${inner}}`)
        lines.push('')
    }
}

// The type itself: a reference under the class's name, what the class is in Java, and the class above read through.
function writeHead(lines, pad, short, params, javaName, aboveType) {
    const bound = params.length > 0 ? `<${params.map((name) => `${JNI}::Java ${name}`).join(', ')}>` : ''
    const args = params.length > 0 ? `<${params.join(', ')}>` : ''
    lines.push(`${pad}#[repr(transparent)]`)
    lines.push(`${pad}pub struct ${short}${params.length > 0 ? `<${params.map((name) => `${name} = ${pathOf(OBJECT)}`).join(', ')}>` : ''} {`)
    lines.push(`${pad}    pub ${JNI}::Ref object;`)
    if (params.length > 0) lines.push(`${pad}    pub std::marker::PhantomData<(${params.join(', ')},)> of;`)
    lines.push(`${pad}}`)
    lines.push('')
    lines.push(`${pad}impl${bound} ${JNI}::Java for ${short}${args} {`)
    lines.push(`${pad}    const &'static std::ffi::CStr CLASS = ${cstr(javaName)};`)
    lines.push(`${pad}}`)
    lines.push('')
    if (aboveType) {
        lines.push(`${pad}impl${bound} std::ops::Deref for ${short}${args} {`)
        lines.push(`${pad}    typedef ${aboveType} Target;`)
        lines.push('')
        lines.push(`${pad}    &${aboveType} deref(&self) {`)
        lines.push(`${pad}        return(${JNI}::up(self));`)
        lines.push(`${pad}    }`)
        lines.push(`${pad}}`)
        lines.push('')
    }
    return { bound, args }
}

// The public methods of a class file, without the copies the Java compiler adds.
function methodsOf(found) {
    const methods = []
    const seen = new Set()
    for (const method of found.methods) {
        if ((method.flags & PUBLIC) === 0 || (method.flags & (BRIDGE | SYNTHETIC)) !== 0 || method.name === '<clinit>') continue
        const key = `${method.name}(${method.descriptor.slice(0, method.descriptor.indexOf(')'))}`
        if (seen.has(key) || method.name.includes('$')) continue
        seen.add(key)
        methods.push({ ...method, signature: signatureOf(method) })
    }
    return methods
}

function closeBlock(lines, pad) {
    while (lines[lines.length - 1] === '') lines.pop()
    lines.push(`${pad}}`)
    lines.push('')
}

function writeClass(lines, depth, name) {
    const found = classOf(name)
    const pad = '    '.repeat(depth)
    const inner = `${pad}    `
    const short = typeOf(name)
    const params = classParams(name)
    const face = (found.flags & INTERFACE) !== 0
    const abstract = (found.flags & ABSTRACT) !== 0
    SCOPE = params

    // The class above, with the type arguments this class hands up to it.
    let aboveType = null
    if (name !== OBJECT) {
        const aboveName = face ? OBJECT : writtenAs(found.above || OBJECT)
        const told = !face && found.generic ? typeAt(found.generic, typeParamsAt(found.generic, 0).end).type : null
        aboveType = told && told.object === aboveName ? classPath(told) : pathOf(aboveName)
    }

    lines.push(`${pad}// ${name.replaceAll('/', '.').replaceAll('$', '.')}`)
    const head = writeHead(lines, pad, short, params, name, aboveType)
    const type = `${pathOf(name)}${head.args}`
    const looseArgs = params.length > 0 ? `<${params.map(() => pathOf(OBJECT)).join(', ')}>` : ''
    if (params.length > 0) counts.generic++

    const named = nameMethods(methodsOf(found))
    const used = new Set(named.map((method) => method.crs))
    const constants = []
    const fields = []
    for (const field of found.fields) {
        if ((field.flags & PUBLIC) === 0 || (field.flags & SYNTHETIC) !== 0 || field.name.includes('$')) continue
        const constant = (field.flags & STATIC) !== 0 && (field.flags & FINAL) !== 0 ? constantOf(field) : null
        if (constant === null) { fields.push(field); continue }
        const fieldName = safe(field.name)
        if (used.has(fieldName) || HELPERS.has(fieldName)) { counts.clashes++; continue }
        used.add(fieldName)
        constants.push(`${inner}pub const ${constant.type} ${fieldName} = ${constant.text};`)
        counts.constants++
    }
    const fixed = (member) => (member.flags & STATIC) !== 0

    // What belongs to an object of the class: it may name the class's type parameters.
    lines.push(`${pad}impl${head.bound} ${short}${head.args} {`)
    writeBasics(lines, inner, type)
    if (name === OBJECT) {
        lines.push(`${inner}pub ${JNI}::Raw raw(&self) {`)
        lines.push(`${inner}    return(self.object.raw());`)
        lines.push(`${inner}}`)
        lines.push('')
        lines.push(`${inner}pub bool is_null(&self) {`)
        lines.push(`${inner}    return(self.object.raw().is_null());`)
        lines.push(`${inner}}`)
        lines.push('')
        lines.push(`${inner}// The object read as another class; is_a::<T>() tells whether it is one.`)
        lines.push(`${inner}pub &T cast<${JNI}::Java T>(&self) {`)
        lines.push(`${inner}    return(${JNI}::up(self));`)
        lines.push(`${inner}}`)
        lines.push('')
        lines.push(`${inner}pub bool is_a<${JNI}::Java T>(&self) {`)
        lines.push(`${inner}    return(${JNI}::is_a::<T>(self.object.raw()));`)
        lines.push(`${inner}}`)
        lines.push('')
    }
    if (name === 'java/lang/String') {
        lines.push(`${inner}// Our text as a Java string object, for where Java wants an object (a list, an array of objects).`)
        lines.push(`${inner}pub ${type} from_text(&str text) {`)
        lines.push(`${inner}    return(${type} { object = ${JNI}::text(text) });`)
        lines.push(`${inner}}`)
        lines.push('')
    }
    for (const field of fields.filter((field) => !fixed(field))) writeField(lines, inner, name, field, used)
    if (face) writeFace(lines, inner, name, type, head.args, found, used)
    for (const method of named.filter((method) => !fixed(method))) {
        if (method.name === '<init>' && abstract) continue
        writeMethod(lines, inner, name, type, method, params)
    }
    // A class with no type parameters has one block for everything.
    if (params.length > 0) {
        closeBlock(lines, pad)
        lines.push(`${pad}// What belongs to the class itself (static): written for the class with no type arguments.`)
        lines.push(`${pad}impl ${short}${looseArgs} {`)
        SCOPE = []
    }
    for (const line of constants) lines.push(line)
    if (constants.length > 0) lines.push('')
    for (const field of fields.filter(fixed)) writeField(lines, inner, name, field, used)
    for (const method of named.filter(fixed)) writeMethod(lines, inner, name, `${pathOf(name)}${looseArgs}`, method, [])
    closeBlock(lines, pad)

    SCOPE = params
    if (face && answerable(found).length > 0 && !used.has('implement')) {
        const defaults = params.length > 0 ? `<${params.map((param) => `${JNI}::Java ${param} = ${pathOf(OBJECT)}`).join(', ')}>` : ''
        writeTrait(lines, pad, `${short}_Methods${defaults}`, answerable(found), [], (method) => [
            ...(method.written ? [`${JNI}::pass();`] : []),
            ...(method.signature.back.nothing ? [] : [`return(${zeroOf(method.signature.back)});`])
        ])
    }
    SCOPE = []
    counts.classes++
}

// ---- --extend: a Java class below the one named, and the CRust that answers it ----------------------

// The Java source name of a type.
const javaType = (type) => (type.nothing ? 'void' : (isNumber(type) ? PRIMITIVES[type.primitive].java : type.object.replaceAll('/', '.').replaceAll('$', '.')) + '[]'.repeat(type.dims))

// A signature with the type parameters read as the classes they come down to.
const erased = (method) => signatureOf({ ...method, generic: null })

function writeExtension(spec, crs, javaOut) {
    const [base, list] = spec.split(':')
    const names = new Set((list || '').split(',').filter((name) => name !== ''))
    const found = classOf(base)
    if (!found) throw new Error(`no such class in the jar: ${base}`)
    const type = `${typeOf(base)}_Crust`
    const javaName = `dev/crust/gen/${type}`
    SCOPE = []
    // What the classes above leave open has to be answered, named or not: Java makes no object of a class
    // with a method left open.
    const asked = new Set(names)
    const nearest = new Set()
    for (let at = base; at && classOf(at); at = classOf(at).above) {
        for (const method of classOf(at).methods) {
            const key = `${method.name}${method.descriptor.slice(0, method.descriptor.indexOf(')'))}`
            if (nearest.has(key)) continue
            nearest.add(key)
            if ((method.flags & ABSTRACT) !== 0) names.add(method.name)
        }
    }

    // The methods to pass on: the nearest one of each name and parameter list, from the class up.
    const over = []
    const seen = new Set()
    for (let at = base; at && classOf(at); at = classOf(at).above) {
        for (const method of classOf(at).methods) {
            const key = `${method.name}${method.descriptor.slice(0, method.descriptor.indexOf(')'))}`
            const open = (method.flags & (PUBLIC | PROTECTED)) !== 0 && (method.flags & (STATIC | FINAL | BRIDGE | SYNTHETIC)) === 0
            const signature = erased(method)
            if (!names.has(method.name) || !open || seen.has(key)) continue
            seen.add(key)
            over.push({ ...method, signature, owner: at })
        }
    }
    const missing = [...asked].filter((name) => !over.some((method) => method.name === name))
    if (missing.length > 0) throw new Error(`${base}: no method to override named ${missing.join(', ')}`)
    const named = nameMethods(over)
    const makers = nameMethods(found.methods
        .filter((method) => method.name === '<init>' && (method.flags & (PUBLIC | PROTECTED)) !== 0)
        .map((method) => ({ ...method, signature: erased(method) })))

    // The Java class.
    const java = ['package dev.crust.gen;', '', `// Written out by crust/android/generate.mjs --extend ${spec}: passes the methods named on to CRust.`,
        `public class ${type} extends ${base.replaceAll('/', '.').replaceAll('$', '.')} {`, '    private long crust;', '',
        '    // Set when Android itself made the object (it knows no number): CRust is asked for one at the first call.', '    private boolean adopt;', '']
    const plainMaker = makers.find((maker) => maker.signature.params.length === 0)
    if (plainMaker) {
        java.push(`    public ${type}() {`)
        java.push('        super();')
        java.push('        this.adopt = true;')
        java.push('    }')
        java.push('')
    }
    for (const maker of makers) {
        const params = maker.signature.params.map((p, n) => `${javaType(p)} a${n}`)
        java.push(`    public ${type}(${['long crust', ...params].join(', ')}) {`)
        java.push(`        super(${params.map((_, n) => `a${n}`).join(', ')});`)
        java.push('        this.crust = crust;')
        java.push('    }')
        java.push('')
    }
    named.forEach((method, n) => {
        const params = method.signature.params.map((p, at) => `${javaType(p)} a${at}`)
        const args = params.map((_, at) => `a${at}`).join(', ')
        const back = method.signature.back
        const abstract = (method.flags & ABSTRACT) !== 0
        const above = `super.${method.name}(${args})`
        java.push('    @Override')
        java.push(`    ${(method.flags & PUBLIC) !== 0 ? 'public' : 'protected'} ${javaType(back)} ${method.name}(${params.join(', ')}) {`)
        java.push('        if (crust == 0 && adopt) crust = dev.crust.Handler.adopt(this);')
        // Before the constructor has set the number (the class above may call in from its own constructor).
        if (!abstract) java.push(`        if (crust == 0) { ${back.nothing ? `${above}; return;` : `return ${above};`} }`)
        java.push(`        Object back = ${abstract ? 'crust == 0 ? null : ' : ''}dev.crust.Handler.over(crust, ${n}, this, new Object[] { ${args} });`)
        // CRust left the call alone: the class above answers it, now that the object's answers are free again.
        if (abstract) java.push('        if (back == dev.crust.Handler.PASS) back = null;')
        else java.push(`        if (back == dev.crust.Handler.PASS) { ${back.nothing ? `${above}; return;` : `return ${above};`} }`)
        if (isNumber(back) && !back.dims) {
            java.push(`        return back == null ? (${PRIMITIVES[back.primitive].java}) dev.crust.Handler.zero(${PRIMITIVES[back.primitive].java}.class) : (${PRIMITIVES[back.primitive].box}) back;`)
        } else if (!back.nothing) java.push(`        return (${javaType(back)}) back;`)
        java.push('    }')
        java.push('')
    })
    java.pop()
    java.push('}')
    mkdirSync(`${javaOut}/dev/crust/gen`, { recursive: true })
    writeFileSync(`${javaOut}/dev/crust/gen/${type}.java`, `${java.join('\n')}\n`)

    // The CRust that goes with it.
    crs.push(`// ${base.replaceAll('/', '.')} with ${[...names].join(', ')} answered by CRust.`)
    writeHead(crs, '', type, [], javaName, pathOf(base))
    // A method that is not filled in is left to the class above: Java calls it once this call has returned.
    writeTrait(crs, '', `${typeOf(base)}_Over`, named, [`&${type} this`], (method) => [
        ...((method.flags & ABSTRACT) !== 0 ? [] : [`${JNI}::pass();`]),
        ...(method.signature.back.nothing ? [] : [`return(${zeroOf(method.signature.back)});`])
    ])
    crs.push(`impl ${type} {`)
    writeBasics(crs, '    ', type)
    crs.push('    // The answers of one object: each overridden method goes to the method of the same name in `over`.')
    crs.push(`    ${JNI}::Over answers(Box<dyn ${typeOf(base)}_Over> over) {`)
    // A class with no method to answer holds what it was given and is asked nothing.
    crs.push(named.length > 0 ? '        mut auto over = over;' : '        auto over = over;')
    crs.push(`        ${JNI}::Over answer = Box::new(move (i32 method, ${JNI}::Raw itself, &[${JNI}::Raw] args) -> {`)
    crs.push(`            ${type} this = ${type}::borrowed(itself);`)
    crs.push(`            ${mutIf(named)}${JNI}::Raw back = std::ptr::null_mut();`)
    crs.push('')
    branches(crs, '            ', named, (method, n) => `method == ${n}`, (method, args) => `over.${method.crs}(${['&this', ...args].join(', ')})`)
    crs.push('')
    crs.push('            return(back);')
    crs.push('        });')
    crs.push('')
    crs.push('        return(answer);')
    crs.push('    }')
    crs.push('')
    if (plainMaker) {
        crs.push('    // For a class named in the manifest, which Android itself makes: `make` gives the answers for each object')
        crs.push('    // Android makes. Call it from crust_android_load, so that it is set however the app was started.')
        crs.push(`    pub void made_by_android(impl FnMut(&${type}) -> Box<dyn ${typeOf(base)}_Over> + 'static make) {`)
        crs.push('        mut auto make = make;')
        crs.push('')
        crs.push(`        ${JNI}::adoptable("${javaName.replaceAll('/', '.')}", Box::new(move (${JNI}::Raw itself) -> ${type}::answers(make(&${type}::borrowed(itself)))));`)
        crs.push('    }')
        crs.push('')
    }
    for (const maker of makers) {
        const params = paramsOf(maker.signature)
        const descriptor = `(J${maker.descriptor.slice(1)}`
        crs.push(`    pub ${type} ${maker.crs}${genericsText([], params)}(${[`impl ${typeOf(base)}_Over + 'static over`, ...params.map((p) => p.written)].join(', ')}) {`)
        crs.push(`        static ${JNI}::Member M = ${JNI}::Member { class = ${cstr(javaName)}, name = c"<init>", signature = ${cstr(descriptor)}, fixed = false, id = ${JNI}::EMPTY };`)
        crs.push(`        i64 id = ${JNI}::extend(${type}::answers(Box::new(over)));`)
        for (const param of params) if (param.ready) crs.push(`        ${param.ready}`)
        crs.push('')
        crs.push(`        return(${type}::owned(${JNI}::construct(&M, &[${['id', ...params.map((p) => p.over)].join(', ')}])));`)
        crs.push('    }')
        crs.push('')
    }
    for (const method of named) {
        if ((method.flags & ABSTRACT) !== 0) continue
        const params = paramsOf(method.signature)
        const args = `&[${params.map((p) => p.over).join(', ')}]`
        crs.push(`    // ${method.name} as the class above has it.`)
        crs.push(`    pub ${backType(method.signature.back)} above_${method.crs}${genericsText([], params)}(${['&self', ...params.map((p) => p.written)].join(', ')}) {`)
        crs.push(`        ${member(method.owner, method, false)}`)
        callLines(crs, '        ', method.signature.back, params, (kind, read) => `${JNI}::call_above::<${read}>(${JNI}::${kind}, ${JNI}::raw_of(self), &M, ${args})`)
        crs.push('    }')
        crs.push('')
    }
    closeBlock(crs, '')
}

const NOTE = `// Written out by crust/android/generate.mjs from ${JAR.split('/').slice(-2).join('/')}: do not change by hand.\n// generate.mjs 가 찍어 낸 파일. 손으로 고치지 않는다.\n`
mkdirSync(OUT, { recursive: true })

if (EXTEND) {
    const crs = []
    const specs = GIVEN.filter((item) => !item.endsWith('.jar'))
    for (const spec of specs) writeExtension(spec, crs, `${OUT}/java`)
    writeFileSync(`${OUT}/extended.crs`, `${NOTE}#![allow(non_snake_case, non_camel_case_types, unused_variables, dead_code)]\n\n${crs.join('\n')}`)
    console.log(`${specs.length} classes extended: ${OUT}/extended.crs, ${OUT}/java`)
    process.exit(0)
}

// ---- the files: one for each top package, its packages as modules inside --------------------------

const tree = { modules: new Map(), classes: [] }
for (const name of [...picked].sort().filter((picked) => !BIND || extras.has(picked))) {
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
        closeBlock(lines, '    '.repeat(depth))
    }
}

if (BIND) {
    const lines = []
    writeModule(lines, 0, tree)
    writeFileSync(`${OUT}/bound.crs`, `${NOTE}#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_variables, dead_code)]\n\n${lines.join('\n')}`)
    console.log(`${counts.classes} classes of ${JARS.length} other jar(s) written out: ${OUT}/bound.crs (${counts.methods} methods)`)
    process.exit(0)
}

const tops = []
for (const [part, node] of tree.modules) {
    const lines = []
    writeModule(lines, 0, node)
    writeFileSync(`${OUT}/${part}.crs`, `${NOTE}\n${lines.join('\n')}`)
    tops.push(part)
}
writeFileSync(`${OUT}/lib.crs`, `${NOTE}#![feature(linkage)]\n#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_variables)]\n\n#[path = "jni.crs"]\npub mod jni;\n\n${tops.map((part) => `#[path = "${part}.crs"]\npub mod ${part};\n`).join('\n')}`)

console.log(`${counts.classes} classes (${counts.generic} with type parameters), ${counts.methods} methods, ${counts.constants} constants, ${counts.fields} fields`)
console.log(`${counts.faces} interfaces that CRust can answer, ${counts.listeners} of them by a closure`)
console.log(`left out: ${counts.clashes} fields named like a method`)
