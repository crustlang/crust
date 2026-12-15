//! Writes a crate read by rustc back out as .crs: `rustc -Zunpretty=crs lib.rs > lib.crs`.
//! It is rustc's own Rust printer (rustc_ast_pretty), copied over and changed where our forms differ.
//! The comments come back in their places, as in rustc's printer.
//! rustc가 읽은 크레이트를 .crs 로 다시 쓴다. rustc 의 Rust 출력기를 복사해서 우리 형태가 다른 곳만 고쳤다.

use rustc_ast as ast;
use rustc_ast::attr::AttrIdGenerator;
use rustc_span::FileName;
use rustc_span::edition::Edition;
use rustc_span::source_map::SourceMap;

pub mod pp;
pub mod pprust;

struct NoAnn;

impl pprust::PpAnn for NoAnn {}

pub fn print_crate(
    sm: &SourceMap,
    krate: &ast::Crate,
    filename: FileName,
    input: String,
    edition: Edition,
    g: &AttrIdGenerator,
) -> String {
    return pprust::print_crate(sm, krate, filename, input, &NoAnn, false, edition, g);
}
