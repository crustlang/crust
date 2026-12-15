// The one place in rustc that is changed: where a source file becomes a tree. A .crs file goes to our
// parser; everything else goes on to rustc's own, as before.
import { readFileSync, writeFileSync } from 'node:fs'

const path = process.argv[2]
let text = readFileSync(path, 'utf8')

if (text.includes('rustc_crs::parse_file')) {
    console.log('already hooked')
} else {
    const from = `pub fn parse<'a>(sess: &'a Session) -> ast::Crate {
    let mut krate = sess
        .time("parse_crate", || {`
    const to = `pub fn parse<'a>(sess: &'a Session) -> ast::Crate {
    // A .crs file is read by our own lexer and parser, which hand over the same kind of tree.
    let crs = match &sess.io.input {
        Input::File(file) if file.extension().is_some_and(|found| found == "crs") => Some(file.clone()),
        _ => None,
    };

    let mut krate = sess
        .time("parse_crate", || {
            if let Some(file) = &crs {
                return Ok(rustc_crs::parse_file(&sess.psess, file));
            }
`
    if (text.split(from).length !== 2) throw new Error('the head of parse() is not as expected')
    writeFileSync(path, text.replace(from, () => to))
    console.log('hooked')
}
