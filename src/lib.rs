//! `tread` as a library: the parsers the reader is built on, for other programs
//! to read the same formats the same way.
//!
//! Only pure, allocation-only modules are exported — no terminal, no I/O, no
//! `unsafe`. Today that is the markdown parser: `md::parse` turns source text
//! into a `md::Document` of blocks and inlines, which a caller renders however
//! it draws. The binary uses this crate for the same module, so there is one
//! parser, not a copy.
#![deny(unsafe_code)]

pub mod md;
