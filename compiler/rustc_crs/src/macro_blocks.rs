//! .crs blocks inside macro calls, for `-Zunpretty=normal` on a .crs file.
//! Only the macro knows what its { } holds: a block, or data such as json!({ "a": 1 }). So the
//! driver expands the macros first. Each block that rustc reads as a block on the way is noted
//! down here. Then the crate is printed as it was written, with only those blocks swapped for Rust.
//! 매크로 인자 안의 .crs 블록. { } 가 블록인지 데이터인지는 매크로만 안다. 그래서 먼저 매크로를
//! 전개하고, 그 사이 rustc 가 블록으로 읽은 것을 여기 적어 둔다. 출력은 쓴 그대로 하되 그 블록만
//! Rust 로 바꾼다.

use std::cell::{Cell, RefCell};

use rustc_ast as ast;
use rustc_ast::mut_visit::MutVisitor;
use rustc_ast::token::Delimiter;
use rustc_ast::tokenstream::{TokenStream, TokenTree};
use rustc_session::parse::ParseSess;
use rustc_span::{BytePos, FileName};

// A block rustc read as a block: where its inside starts and ends, and what our parser made of it.
// 블록으로 읽힌 블록: 안쪽의 시작과 끝 자리, 그리고 우리 파서가 만든 트리.
struct Seen {
    lo: BytePos,
    hi: BytePos,
    block: Box<ast::Block>,
}

thread_local! {
    // Turned on by the driver only while it prints a .crs file as Rust.
    // 드라이버가 .crs 파일을 Rust 로 찍을 때만 켠다.
    static KEEPING: Cell<bool> = Cell::new(false);
    static SEEN: RefCell<Vec<Seen>> = RefCell::new(Vec::new());
}

// From now on, write down the blocks the block hook reads.
// 이제부터 블록 훅이 읽는 블록을 적어 둔다.
pub fn keep_blocks() {
    KEEPING.set(true);
}

// The block hook calls this for each block it reads. A block handed on more than once is kept once.
// 블록 훅이 읽을 때마다 부른다. 여러 번 넘겨진 블록은 한 번만 적는다.
pub(crate) fn note_block(lo: BytePos, hi: BytePos, block: &ast::Block) {
    if KEEPING.get() {
        SEEN.with_borrow_mut(|seen| {
            if seen.iter().any(|found| found.lo == lo && found.hi == hi) == false {
                seen.push(Seen { lo, hi, block: Box::new(block.clone()) });
            }
        });
    }
}

// Swaps each noted block inside the macro calls of `krate` for the same block written in Rust.
// krate 의 매크로 호출 안에서 적어 둔 블록을 Rust 로 쓴 같은 블록으로 바꾼다.
pub fn swap_blocks(psess: &ParseSess, krate: &mut ast::Crate) {
    let seen = SEEN.take();
    let mut swapper = Swapper { psess, seen: &seen };

    swapper.visit_crate(krate);
}

struct Swapper<'a> {
    psess: &'a ParseSess,
    seen: &'a [Seen],
}

impl MutVisitor for Swapper<'_> {
    fn visit_mac_call(&mut self, mac: &mut ast::MacCall) {
        mac.args.tokens = self.swapped(&mac.args.tokens);
    }
}

impl Swapper<'_> {
    // The tokens with every noted { } group in them swapped, at any depth.
    // 적어 둔 { } 묶음을 깊이에 상관없이 바꾼 토큰들.
    fn swapped(&mut self, stream: &TokenStream) -> TokenStream {
        let mut trees: Vec<TokenTree> = Vec::new();

        for tree in stream.iter() {
            match tree {
                TokenTree::Delimited(dspan, spacing, delim, inner) => {
                    let rust = if *delim == Delimiter::Brace { self.rust_for(inner) } else { None };
                    match rust {
                        Some(found) => trees.extend(found.iter().cloned()),
                        None => trees.push(TokenTree::Delimited(*dspan, *spacing, *delim, self.swapped(inner))),
                    }
                }
                _ => trees.push(tree.clone()),
            }
        }

        return TokenStream::new(trees);
    }

    // The Rust tokens for a { } group whose inside was read as a block, or None.
    // 안쪽이 블록으로 읽힌 { } 묶음이면 그 Rust 토큰, 아니면 None.
    fn rust_for(&mut self, inner: &TokenStream) -> Option<TokenStream> {
        let lo = inner.iter().next()?.span().lo();
        let hi = inner.iter().last()?.span().hi();
        let found = self.seen.iter().find(|found| found.lo == lo && found.hi == hi)?;
        // Blocks inside this one, in macros of their own, are swapped first.
        // 이 블록 안의 매크로에 든 블록부터 바꾼다.
        let mut block = found.block.clone();
        self.visit_block(&mut block);
        let span = block.span;
        let expr = ast::Expr {
            id: ast::DUMMY_NODE_ID,
            kind: ast::ExprKind::Block(block, None),
            span,
            attrs: ast::AttrVec::new(),
            tokens: None,
        };
        let text = rustc_ast_pretty::pprust::expr_to_string(&expr);
        let name = FileName::anon_source_code(&text);

        return match rustc_parse::source_str_to_stream(self.psess, name, text, None) {
            Ok(stream) => Some(stream),
            Err(errors) => {
                errors.into_iter().for_each(|error| error.cancel());
                None
            }
        };
    }
}
