// The second place in rustc that is changed: a way in for the .crs front end to have rustc's own lexer
// read one piece of a file that is already loaded, keeping the piece's real places. The lexer that
// does it is crate-private; this is a thin public door to it.
import { readFileSync, writeFileSync } from 'node:fs'

const path = process.argv[2]
let text = readFileSync(path, 'utf8')

if (text.includes('pub fn source_piece_to_stream')) {
    console.log('already open')
} else {
    const anchor = `pub fn source_str_to_stream(`
    const door = `/// Lexes one piece of a source file that is already loaded, keeping the piece's own places in the file.
/// \`start_pos\` is where the piece starts. The .crs front end uses it for what it hands to this parser
/// as written (a use item, a macro call).
pub fn source_piece_to_stream<'psess>(
    psess: &'psess ParseSess,
    piece: &str,
    start_pos: rustc_span::BytePos,
) -> Result<TokenStream, Vec<Diag<'psess>>> {
    lexer::lex_token_trees(psess, piece, start_pos, None, StripTokens::Nothing)
}

`
    if (text.split(anchor).length !== 2) throw new Error('source_str_to_stream is not there once')
    writeFileSync(path, text.replace(anchor, () => door + anchor))
    console.log('opened')
}
