//! Reads `.crs` source files: our own lexer and parser (written in the language itself and turned into
//! Rust), and the bridge that hands rustc the tree it works with.
#![feature(deref_patterns)]
#![feature(negative_impls)]
#![allow(warnings)]
#![allow(unknown_lints)]
#![allow(rustc::internal)]

mod items;
mod lexer;
mod bridge;
mod fragment;
mod crustfmt;
mod macro_blocks;
mod parser;
mod print;
mod patterns;
mod places;
mod generics;
mod token;
mod tree;
mod types;

pub use bridge::{parse_file, parse_module};
pub use crustfmt::formatted;
pub use macro_blocks::{keep_blocks, swap_blocks};
pub use print::print_crate;
