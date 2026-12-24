//! # bower — the replay layer
//!
//! Everything `bower-core` refuses to do: reading a book off disk, parsing
//! `bower.toml`, writing git objects, running compilers, and rewriting chapters
//! at render time. The kernel stays pure and dependency-free; every side effect
//! in the system lives in this crate.
//!
//! This is a library so that the crate's two binaries — `bower` and
//! `mdbook-bower` — can share it. Two binaries cannot share modules any other
//! way, and duplicating the configuration parser between them would be the
//! first step toward two tools that disagree about the same book.

#![warn(clippy::pedantic, clippy::unwrap_used, clippy::expect_used)]

pub mod backmatter;
pub mod branch_report;
pub mod child_env;
pub mod config;
pub mod display;
pub mod forge;
pub mod home;
pub mod loader;
pub mod materialize;
pub mod media;
pub mod publish;
pub mod push;
pub mod record;
pub mod render;
pub mod repl;
pub mod replay;
pub mod runner;
pub mod sandbox;
pub mod schedule;
pub mod scratch;
pub mod seal;
pub mod status;
/// The `bowery` fence: a checked poker table in a chapter (EPIC-21). Behind
/// the `tables` feature, which is what links bowery and pkcore; without it
/// the same face finds no tables.
#[cfg(feature = "tables")]
pub mod tables;
#[cfg(not(feature = "tables"))]
#[path = "tables_off.rs"]
pub mod tables;
pub mod trailers;
pub mod verify;

/// mdBook's JSON protocol. Behind the `preprocessor` feature, because it is the
/// only thing here that needs `serde_json`.
#[cfg(feature = "preprocessor")]
pub mod mdbook;
