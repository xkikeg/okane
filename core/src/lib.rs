//! okane-core crate is the library to support
//! [okane](https://crates.io/crates/okane) CLI tool functionality,
//! withreusable components.

// Tests may build dates with the panicking const constructors that clippy.toml bans.
#![cfg_attr(test, allow(clippy::disallowed_methods))]

pub mod format;
pub mod load;
pub mod parse;
pub mod report;
pub mod syntax;
pub(crate) mod testing;

#[cfg(test)]
#[ctor::ctor(unsafe)]
fn unit_test_logger() {
    let _ = env_logger::builder()
        .is_test(true)
        .filter_level(log::LevelFilter::max())
        .try_init();
}
