# Configuration

Two files at a book's root. One is written by hand; one is generated and
reviewed.

* [bower.toml](bower-toml.md) - epoch, identity, and per-repo remotes, templates, commands, toolchain, timeout, REPL build, and link templates. Unknown fields are a load-time error.
* [bower.lock](bower-lock.md) - the resolved plan as text — steps, branch lines, recorded outputs and transcripts — checked in so any change shows up in review. Written by the kernel, never parsed.
