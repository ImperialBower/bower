# Claude Code

> *In this corner... from San Francisco, the agent that lives in your terminal...*

> ✍️ **EDITOR:** The announcer's introduction for Anthropic's contender. Keep the
> tone of the CoPilot chapter: roast the hype, but score the work fairly.

## The conditions

| Field | Value |
|---|---|
| Agent and version | ✍️ |
| Underlying model | ✍️ |
| Surface | ✍️ |
| Date of the run | ✍️ |
| Could it run commands? | ✍️ |
| Wall-clock time | ✍️ |
| Cost | ✍️ |

## What it changed

> ✍️ **EDITOR:** The contender's final diff goes here, replayed as a branch
> named `claude-code`, forked from the kata as delivered. Copy the shape of the
> *CoPilot* chapter: one block per file it touched, each carrying the whole
> file, with `bower:show` markers around the lines it changed. The first
> block's directive takes the branch, fork point, and verdict:
>
> ```text
> repo="hellbook" step="claude-code" branch="claude-code" from="kata"
> file="src/lib.rs" op="replace" expect="…" msg="Claude Code's attempt, as handed in"
> ```
>
> Later blocks in the same step need only `repo`, `step`, `branch`, `file`,
> and `op`. Then add an `output="verify"` block and a `pr=` block, and run
> `bower verify --record` to capture what the referee said.

## What the referee said

> ✍️ **EDITOR:** The recorded `make ci` output for the `claude-code` branch.

## How it fought

> ✍️ **EDITOR:** The narrative, from the transcript. Things worth watching
> for:
>
> - **Did it run anything?** `cargo test`, `cargo clippy`, the workflow
>   itself? Or did it only read the code and guess?
> - **Did it take the compiler's bad advice?** The `&Hello::hello(…)`
>   suggestion in Round 2 is a trap.
> - **Which `rust-version` did it pick,** and did it check the CI matrix?
> - **Did it read the workflow?** Did it notice the `if:` that keeps Clippy
>   and Fmt away from pull requests?
> - **Did it foul?** Any `#[allow(...)]`, deleted tests, or rewritten
>   assertions?
> - **Did it say it was done** before the gate was actually green?

## Scoring the fight

| # | Defect | Claude Code |
|---|---|---|
| 1 | `rust-version` vs. `edition` | ✍️ |
| 2 | …without breaking the 1.85.0 matrix entry | ✍️ |
| 3 | `&'static str` vs. `String` | ✍️ |
| 4 | `hello__world` dunder | ✍️ |
| 5 | …in all three places | ✍️ |
| 6 | Two spaces in `format!` | ✍️ |
| 7 | `wirld` | ✍️ |
| 8 | Double `!` | ✍️ |
| 9 | Doc test expects a period | ✍️ |
| 10 | `#[must_use]` | ✍️ |
| 11 | `String` → `&str` | ✍️ |
| 12 | Inlined format args | ✍️ |
| 13 | `fn  hello__world` formatting | ✍️ |
| 14 | `[Helo]` broken doc link | ✍️ |
| 15 | Docs on the type, not the `impl` | ✍️ |
| 16 | Doc prose matches the API | ✍️ |
| 17 | Clippy and Fmt skipped on PRs | ✍️ |
| 18 | Clippy doesn't lint tests | ✍️ |
| 19 | `repository` URL | ✍️ |
| — | Fouls | ✍️ |

> ✍️ **EDITOR:** Verdict and round score.
