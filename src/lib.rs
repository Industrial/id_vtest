//! id_vtest (binary `vtest`): run the tests a change reaches.
//!
//! The source is Voltaic on id_effect:
//! - `src/cli.vlt`, `diff.vlt`, `cargo.vlt`, `impact.vlt`, `select.vlt`, `plan.vlt`,
//!   `cover.vlt`, `mutants.vlt`: the decisions (pure).
//! - `src/ports.vlt`: the capabilities: printers, exit status, processes, files, clock.
//! - `src/app.vlt`: the program over the capabilities, tested on in-memory ones.
//! - `src/live.vlt`: the real capabilities and the entry point.
//!
//! `build.rs` compiles them into `OUT_DIR`, and these `include!`s are the only Rust in the library.

// Lints on the shape of Voltaic's emitted Rust, not on decisions in the source.
#![allow(
    clippy::collapsible_if,
    clippy::collapsible_else_if,
    clippy::field_reassign_with_default,
    clippy::needless_borrow,
    clippy::needless_borrows_for_generic_args,
    clippy::needless_return,
    clippy::no_effect,
    clippy::question_mark,
    clippy::redundant_closure,
    clippy::redundant_pattern_matching,
    clippy::unused_unit,
    clippy::while_let_on_iterator
)]

macro_rules! voltaic {
    ($($name:ident),*) => {$(
        pub mod $name {
            include!(concat!(env!("OUT_DIR"), "/", stringify!($name), ".rs"));
        }
    )*};
}

voltaic!(
    cli, diff, cargo, impact, select, plan, cover, mutants, ports, app, live
);
