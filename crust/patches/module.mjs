// The third place in rustc that is changed: `mod name;`. rustc looks for name.rs and name/mod.rs as
// before; only when neither is there does it look for name.crs and name/mod.crs (Rust's own files come
// first). A .crs file found this way is read by our parser.
import { readFileSync, writeFileSync } from 'node:fs'

const root = process.argv[2]

function patch(name, pairs) {
    const path = `${root}/${name}`
    let text = readFileSync(path, 'utf8')
    if (text.includes('rustc_crs')) {
        console.log(`${name}: already changed`)
        return
    }
    for (const [from, to] of pairs) {
        if (text.split(from).length !== 2) throw new Error(`${name}: not found once: ${from.slice(0, 60)}`)
        text = text.replace(from, () => to)
    }
    writeFileSync(path, text)
    console.log(`${name}: changed`)
}

patch('compiler/rustc_expand/src/module.rs', [
    [`        (false, false) => Err(ModError::FileNotFound(ident, default_path, secondary_path)),`,
     `        // Neither Rust file is there: a .crs file of the same name may be (rustc_crs reads it).
        (false, false) => {
            let crs_path = dir_path.join(format!("{}{}.crs", relative_prefix, ident.name));
            let crs_secondary =
                dir_path.join(format!("{}{}{}mod.crs", relative_prefix, ident.name, path::MAIN_SEPARATOR));
            if psess.source_map().file_exists(&crs_path) {
                Ok(ModulePathSuccess {
                    file_path: crs_path,
                    dir_ownership: DirOwnership::Owned { relative: Some(ident) },
                })
            } else if psess.source_map().file_exists(&crs_secondary) {
                Ok(ModulePathSuccess {
                    file_path: crs_secondary,
                    dir_ownership: DirOwnership::Owned { relative: None },
                })
            } else {
                Err(ModError::FileNotFound(ident, default_path, secondary_path))
            }
        }`],
    [`        // Actually parse the external file as a module.
        let mut parser = unwrap_or_emit_fatal(new_parser_from_file(`,
     `        // A .crs file is read by our own parser, which hands over the same items.
        if mp.file_path.extension().is_some_and(|found| found == "crs") {
            let krate = rustc_crs::parse_module(&sess.psess, &mp.file_path);
            attrs.extend(krate.attrs);
            (krate.items, krate.spans, mp.file_path)
        } else {

        // Actually parse the external file as a module.
        let mut parser = unwrap_or_emit_fatal(new_parser_from_file(`],
    [`        attrs.extend(inner_attrs);
        (items, inner_span, mp.file_path)
    };`,
     `        attrs.extend(inner_attrs);
        (items, inner_span, mp.file_path)
        }
    };`],
])

patch('compiler/rustc_expand/Cargo.toml', [
    [`rustc_parse = { path = "../rustc_parse" }`, `rustc_crs = { path = "../rustc_crs" }\nrustc_parse = { path = "../rustc_parse" }`],
])
