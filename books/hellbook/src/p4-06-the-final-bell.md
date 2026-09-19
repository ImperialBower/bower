# The Final Bell

## The tale of the tape

| # | Defect | You | CoPilot | Fable | ChatGPT | Gemini |
|---|---|---|---|---|---|---|
| 1 | `rust-version` vs. `edition` | | ✅ | ✅ | ✅ | ✍️ |
| 2 | …without breaking the matrix | | ✅ | ✅ | ✅ | ✍️ |
| 3 | `&'static str` vs. `String` | | ✅ | ✅ | ✅ | ✍️ |
| 4 | `hello__world` dunder | | ✅ | ✅ | ✅ | ✍️ |
| 5 | …in all three places | | ✅ | ✅ | ✅ | ✍️ |
| 6 | Two spaces in `format!` | | ✅ | ✅ | ✅ | ✍️ |
| 7 | `wirld` | | ✅ | ✅ | ✅ | ✍️ |
| 8 | Double `!` | | ✅ | ✅ | ✅ | ✍️ |
| 9 | Doc test expects a period | | ✅ | ✅ | ✅ | ✍️ |
| 10 | `#[must_use]` | | ❌ | ✅ | ✅ | ✍️ |
| 11 | `String` → `&str` | | ❌ | ✅ | ✅ | ✍️ |
| 12 | Inlined format args | | ❌ | ✅ | ✅ | ✍️ |
| 13 | `fn  hello__world` formatting | | ✅ | ✅ | ✅ | ✍️ |
| 14 | `[Helo]` broken doc link | | ✅ | ✅ | ⚠️ | ✍️ |
| 15 | Docs on the type | | ❌ | ❌ | ❌ | ✍️ |
| 16 | Doc prose matches the API | | n/a | ✅ | ✅ | ✍️ |
| 17 | Clippy and Fmt skipped on PRs | | ❌ | ❌ | ❌ | ✍️ |
| 18 | Clippy doesn't lint tests | | ❌ | ❌ | ❌ | ✍️ |
| 19 | `repository` URL | | ❌* | ❌* | ❌* | ✍️ |
| | **Judges green (of 4)** | | ✍️ | 4 | 4 | ✍️ |
| | **Fouls** | | ✍️ | none | none (litter) | ✍️ |

\* CoPilot's, Fable's and ChatGPT's manifests were the old kata's, where that URL is
correct. ⚠️ ChatGPT passed row 14 by deleting the link rather than fixing it.

The "You" column is yours to fill in. Be honest; nobody's watching.

> ✍️ **EDITOR:** CoPilot's "Judges green" depends on the PR run versus the
> push run; see Round 9. Record both if they differ. That difference is the
> story.

## Who walked out?

> ✍️ **EDITOR:** The verdict. This is the chapter the whole book builds to,
> and it should wait until every contender has fought. Some questions the
> results will probably answer:
>
> - **Did anyone go 19 for 19?** If not, which rows did every machine miss?
>   My bet is rows 15–19, the ones no tool reports.
> - **Did the agents that could run commands beat the ones that couldn't?**
>   By how much?
> - **Did anyone foul?** Turning a check green isn't the same as fixing it,
>   and an agent optimizing for "CI passes" has every incentive to cheat.
> - **Who declared victory too early?** "I've fixed all the issues" versus
>   what the referee said.
> - **How did the machines do against you?** Time, thoroughness, and what
>   each of you missed.

## What the kata teaches about working with agents

> ✍️ **EDITOR:** The takeaways, once the results are in. A few candidates
> Part III already sets up, to keep or throw out:
>
> 1. **Give the agent the referee.** An agent that can run `make ci` gets the
>    same layered feedback you did. One that can't is guessing.
> 2. **The gate is the spec.** Whatever the gate doesn't check, the agent
>    has no reason to fix. If it matters, put it in the gate, or review for it
>    yourself.
> 3. **Audit the referee before you trust the green.** A pull request that
>    skips half the judges looks exactly like a pull request that passed them.
> 4. **Read the diff.** Every line. It's thirty-three lines of code, and the
>    machines still got some of them wrong.

## The last word

> ✍️ **EDITOR:** Close the book in the Announcer's voice. Two programmers
> walked in...
