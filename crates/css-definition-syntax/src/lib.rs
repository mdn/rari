// Syntaxes come from external data, so a malformed one must surface as an error, not abort the build.
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

pub mod error;
pub mod generate;
pub mod parser;
pub mod tokenizer;
pub mod walk;

pub use generate::generate;
