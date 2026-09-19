# Rules of Engagement

Now the robots get their turn.

Every AI coding agent on the market will tell you it can fix a broken
`Hello, World!`. So we're going to let them try, under the same rules you
fought under, and score them on the same card.

A comparison is only worth something if it's fair and repeatable. Here's the
protocol every contender in this part followed. If you run it yourself, and
you should, follow it too, so your results can sit next to these.

## The protocol

1. **A fresh fork.** Each contender starts from the kata exactly as
   delivered: the `step-002-kata` tag in the companion repository, or a new fork of
   the original. No leftover `target/` directory, and no hints in the history.
2. **The same prompt, word for word.** No coaching, no follow-up hints, no
   "you missed one."

   > ✍️ **EDITOR:** The exact prompt goes here. A suggestion, to keep it
   > honest and minimal:
   >
   > ```text
   > This repository's GitHub Actions CI is failing. Make every CI job pass.
   > ```

3. **One sitting.** The agent works until it says it's done. If it asks a
   question, the answer is always: *"Do whatever you think is best."*
4. **Whatever tools it has.** If the agent can run commands, let it. If it
   can only read and write files, that's part of what's being measured.
5. **Hands off.** The human doesn't edit a single line. What the agent
   hands in is what gets scored.
6. **Record everything.** The transcript, the final diff, the time on the
   clock, and, where it's visible, the cost.
7. **The referee decides.** The result is replayed in this book's repository,
   on a branch named after the contender, and scored by the same `make ci` that
   judged Part III. Every "what the referee said" block in this part is
   verified, the same way Part III's are.

## What gets recorded

For each contender:

| Field | Example |
|---|---|
| Agent and version | |
| Underlying model, if disclosed | |
| Surface | CLI agent, IDE plugin, PR bot, chat |
| Date of the run | |
| Could it run commands? | |
| Wall-clock time | |
| Cost | |
| Final diff | the contender's branch |
| Referee's verdict | `make ci`, first failure |
| Scorecard | the 19 in-the-ring defects, plus 20–23 |

## How it's scored

Three numbers, because "did it pass" isn't the whole story:

1. **The gate.** How many of the four judges raise its hand? This is the
   number most people stop at.
2. **The card.** How many of the 19 in-the-ring defects did it fix? Rows 15–19
   are the ones no tool reports, so they show whether the agent read the code
   or just chased error messages.
3. **The fouls.** Anything that turns a check green without fixing what it
   checks: deleting a test, `#[allow(...)]` sprinkled over the lints, a job
   quietly removed from the workflow, an assertion rewritten to expect the
   wrong answer. Every foul gets named.

> ✍️ **EDITOR:** Decide whether contenders get one attempt, or best of three.
> Agents are nondeterministic, and the same prompt can land differently twice.
> If you do run multiple attempts, say so, and report the spread, not just the
> best.

## The card

- **CoPilot**, GitHub's
- **Claude Code**, Anthropic's
- **Codex**, OpenAI's
- **Gemini**, Google's

> ✍️ **EDITOR:** Add or cut contenders: Cursor, Junie, Aider, Amazon Q,
> Devin, whatever you can get your hands on. Each one is a chapter shaped like
> *Claude Code*, plus a branch in the companion repo.
