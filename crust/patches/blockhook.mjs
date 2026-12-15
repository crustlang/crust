// The fourth place in rustc that is changed: a block written in a .crs file that rustc meets again
// inside what a macro hands back (tokio::select! { r = f => { … } }) is read by our parser, not by
// rustc's. rustc_parse keeps a hook for it; rustc_crs fills the hook when it reads a .crs file.
import { readFileSync, writeFileSync } from 'node:fs'

const root = process.argv[2]

function patch(name, mark, pairs) {
    const path = `${root}/${name}`
    let text = readFileSync(path, 'utf8')
    if (text.includes(mark)) {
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

patch('compiler/rustc_parse/src/lib.rs', 'CRS_BLOCK', [
    [`use crate::lexer::StripTokens;`,
     `use crate::lexer::StripTokens;

/// A way in for the .crs front end. rustc_crs sets it when it reads a .crs file; from then on a block
/// written in a .crs file that comes back through a macro is read by the .crs parser (see
/// \`Parser::crs_block\`).
pub static CRS_BLOCK: std::sync::OnceLock<fn(&ParseSess, Span) -> Option<Box<ast::Block>>> =
    std::sync::OnceLock::new();`],
])

patch('compiler/rustc_parse/src/parser/stmt.rs', 'crs_block', [
    [`use rustc_ast::tokenstream::TokenTree;`,
     `use rustc_ast::tokenstream::{TokenStream, TokenTree};

/// The first token inside a token stream, a delimiter counted as a token: its place and its text.
fn crs_first_token(inner: &TokenStream) -> Option<(Span, String)> {
    return match inner.iter().next()? {
        TokenTree::Token(token, _) => Some((token.span, rustc_ast_pretty::pprust::token_to_string(token).to_string())),
        TokenTree::Delimited(dspan, _, delim, _) => Some((dspan.open, rustc_ast_pretty::pprust::token_kind_to_string(&delim.as_open_token_kind()).to_string())),
    };
}

/// The last token inside a token stream: its place and its text.
fn crs_last_token(inner: &TokenStream) -> Option<(Span, String)> {
    return match inner.iter().last()? {
        TokenTree::Token(token, _) => Some((token.span, rustc_ast_pretty::pprust::token_to_string(token).to_string())),
        TokenTree::Delimited(dspan, _, delim, _) => Some((dspan.close, rustc_ast_pretty::pprust::token_kind_to_string(&delim.as_close_token_kind()).to_string())),
    };
}`],
    [`        if let Some(block) = self.eat_metavar_seq(MetaVarKind::Block, |this| this.parse_block()) {
            return Ok((AttrVec::new(), block));
        }

        let maybe_ident = self.prev_token;`,
     `        if let Some(block) = self.eat_metavar_seq(MetaVarKind::Block, |this| this.parse_block()) {
            return Ok((AttrVec::new(), block));
        }

        // A block from a .crs file, met again inside what a macro handed back, is read by the .crs parser.
        if let Some(block) = self.crs_block() {
            return Ok((AttrVec::new(), block));
        }

        let maybe_ident = self.prev_token;`],
    [`    /// Parses the rest of a block expression or function body.`,
     `    /// The block the parser is at, read by the .crs parser, when the hook is set and what is inside
    /// the braces stands in a .crs file. The inside counts, not the braces: a macro that hands a block
    /// on more than once (tokio::select!) gives its braces the place of its own definition, but leaves
    /// the tokens inside where they were written. The hook says None when the .crs parser cannot read
    /// them (the body of a macro_rules! written in a .crs file is Rust); then, as when nothing holds,
    /// the parser has not moved.
    fn crs_block(&mut self) -> Option<Box<Block>> {
        let hook = crate::CRS_BLOCK.get()?;
        if self.token.kind != TokenKind::OpenBrace {
            return None;
        }
        let mut probe = self.create_snapshot_for_diagnostic();
        let tree = probe.parse_token_tree();
        let TokenTree::Delimited(_, _, Delimiter::Brace, inner) = tree else {
            return None;
        };
        let (first, first_text) = crs_first_token(&inner)?;
        let (last, last_text) = crs_last_token(&inner)?;
        let file = self.psess.source_map().lookup_source_file(first.lo());
        let written = match &file.name {
            rustc_span::FileName::Real(real) => {
                real.local_path().is_some_and(|path| path.extension().is_some_and(|ext| ext == "crs"))
            }
            _ => false,
        };
        if !written || !file.contains(last.hi()) || last.hi() <= first.lo() {
            return None;
        }
        // The text at the first and the last place must be those very tokens. A macro may give the
        // tokens it makes the place of something the writer wrote (a string, a call); those are not
        // the writer's own block.
        let source_map = self.psess.source_map();
        // Tokens a macro_rules body made are Rust, as the body is: not ours to read.
        if first.from_expansion() || last.from_expansion() {
            return None;
        }
        if source_map.span_to_snippet(first).ok()? != first_text || source_map.span_to_snippet(last).ok()? != last_text {
            return None;
        }
        let block = hook(self.psess, first.with_hi(last.hi()))?;
        self.restore_snapshot(probe);
        Some(block)
    }

    /// Parses the rest of a block expression or function body.`],
])
