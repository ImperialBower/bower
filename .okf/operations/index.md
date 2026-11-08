# Operations

How the project is built, gated, and shipped.

* [make ayce — the gate](make-ayce.md) - the whole pre-push sweep, the rule that keeps its contract fixed, and a map of every other Makefile target. `make` alone prints help.
* [CI — the fast lane, the slow lane, and figures](ci-lanes.md) - five parallel jobs on every PR; the tool-dependent lanes on `main` only; a path-filtered figures job; `bin/check-branches`.
* [Releases and the site branch](releases-and-site.md) - shipping the repository, its rendered site, and its downloads in one command.
* [Figures — drawn by tools, committed like the lock](figures.md) - `make figures`, `make figures-check`, and `figures.yml` for the sample book's figures appendix (EPIC-18).
