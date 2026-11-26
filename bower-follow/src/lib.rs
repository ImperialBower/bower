//! # bower-follow — the reader's CLI (EPIC-14)
//!
//! A repository Bower generates carries `.bower/steps` in its final tree: every
//! step's tag, claim, chapter, book URL, and the commands that judged it.
//! `bower-follow` reads that file off `main` and walks a reader through the
//! steps on a branch of their own, `follow`.
//!
//! It depends on `bower-core` and nothing else, so it builds before the
//! reader has installed anything the book asks for. It shells out to `git`
//! (Decision 10) through one seam, [`git::Git`], which is the only side
//! effect besides the working tree and the state file in the git directory.

#![warn(clippy::pedantic, clippy::unwrap_used, clippy::expect_used)]

pub mod args;
pub mod error;
pub mod git;
pub mod reader;
pub mod run;
pub mod state;
pub mod worktree;

pub use args::Verb;
pub use error::FollowError;
pub use git::{Git, ShellGit, Tree};
pub use reader::{Follow, Report};
pub use run::{ProcessRunner, Runner};
pub use state::State;
