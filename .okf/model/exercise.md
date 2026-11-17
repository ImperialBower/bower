---
type: Domain Concept
title: Exercise
description: A step can be a place to stop reading and start typing — the next step, or a named one, is the answer, folded away in HTML or never printed.
tags: [model, rendering, pedagogy]
timestamp: '2026-09-09T00:00:00Z'
---

# What it is

An exercise turns a [step](/model/step.md) into a "your turn". The **next step
on its line is the answer**, unless `solution="step-id"` names a later one —
which is why an exercise may sit on any step but the last, and why a step
carries at most one.

# Strict exercises (EPIC-13)

Three keys, only beside `exercise=`:

| Key | Meaning |
|---|---|
| `tests="a,b"` | The libtest names the reader turns green. The step must be `test_fail`. |
| `solution="step-id"` | The answer, when it is not the next step. It must descend from the exercise and be `pass`. |
| `reveal="never"` | The answer is tagged and verified, but no target prints it. Default `fold`. |

An exercise with `tests=` or `solution=` is **strict** (`Exercise::strict`).
The kernel checks textually that each named test is defined (`fn <name>` in a
`.rs` file) at the exercise and still at the answer; `bower verify` checks that
exactly the named tests fail at the exercise and each passes at the answer.
Strict exercises add `Bower-Exercise-Tests` and `Bower-Solution` trailers to
the exercise's commit and `Bower-Solves` to the answer's; plain ones change no
commit message. `PlannedStep::solves` is the inverse of `Exercise::answer`.

# Two forms

`ExerciseForm::Key` — the task rides on a step's own directive:

```markdown
<!-- bower repo="rust4failures" file="src/rank.rs" exercise="Make this compile" -->
```

The box prints after that step's last block and its checkout line.

`ExerciseForm::Block` — the exercise gets its own directive, with a fenced
markdown body that becomes the box's *detail* and never renders as code:

`````markdown
<!-- bower repo="rust4failures" exercise="Make this compile" -->
````markdown
Every `char` needs an answer, not just the card ones.

- Try a lookup table instead of a `match`.
````
`````

# What the box contains

1. `**Your turn: {task}**`, then the detail lines.
2. Only when the repo declares both `clone` and `checkout` templates: a fork or
   clone line, then a `console` block with the clone command, the checkout
   command, and the reader's command to run.
3. When `tests=` names any: `The tests to turn green: ` and the names.
4. A closing line naming the answer.

The reader's command is chosen to match what [`bower verify`](/commands/verify.md)
would run for that step's [expectation](/model/expectation.md) — `links.check`
after a `compile_fail`, `links.verify` otherwise, and none for `none`. That
correspondence is enforced in [config](/config/bower-toml.md), where `check` and
`verify` fall back to the same defaults the verifier uses, **so the box can
never print a command the tool would not run**.

Without a remote configured, the box keeps the task, the detail, and the closing
line, and simply drops every command. It never invents a link.

# The closing line, by expectation

| Expectation | Line |
|---|---|
| `compile_fail`, `test_fail` | `Green means you did it. The answer is the next step.` |
| `pass` | `Keep it green. The next step shows one way.` |
| `none` | `The next step shows one way.` |

HTML links "the next step" to `#step-{answer}`; epub and PDF print it bare,
having no anchor to land on. A named answer that is not the next step is
called "step NNN" instead. A never-revealed one is named by its tag, with a
browse link from the repo's `tree` template, and the console block gains
`git diff <exercise-tag> <solution-tag>`.

# Folding the answer

In HTML only, the **answer step's** blocks are wrapped in
`<details class="step-answer">`, with a summary chosen from the *question's*
expectation:

- `"Show the answer"` after a `compile_fail` or `test_fail`
- `"Show one way"` after a `pass` or `none`

The distinction is pedagogical: a red step has *an* answer; a green step has one
way among several. A `reveal="never"` answer does not fold: its directives and
fences are consumed on every target, and only its `#step-` anchor stays.

Wrapping differs by target: HTML uses `<div class="step-exercise">`; epub and
PDF use a blockquote.

# Placement rules are kernel errors

| Error | Rule |
|---|---|
| `ExerciseDuplicate` | At most one per step; reported at the second. |
| `ExerciseWithoutAnswer` | Not the repo's last step — nothing follows to be the answer. |
| `ExerciseUnbound` | A block-form exercise with no preceding step to attach to. |
| `ExerciseUnknownStep` | Names a step that does not exist. |
| `ExerciseConflictingKeys` | A [play cell](/model/play-cell.md) may not also be an exercise. |
| `ExerciseKeyWithoutExercise` | `tests=`, `solution=` or `reveal=` with no `exercise=`. |
| `ExerciseTestsNeedTestFail` | `tests=` on a step that is not `test_fail`. |
| `ExerciseTestAbsent` | A named test is not defined at the exercise. |
| `SolutionDropsTest` | A named test is no longer defined at the answer. |
| `SolutionUnknownStep` | `solution=` names no step of the repo. |
| `SolutionNotAfterExercise` | `solution=` names a step that does not descend from the exercise. |
| `SolutionNotGreen` | A strict exercise's answer is not `pass`. |
| `SolutionShared` | One step answers two exercises, one of them strict. |

# Citations

[1] `bower/src/render.rs`, `bower-core/src/plan.rs`
[2] `docs/superpowers/specs/2026-09-06-exercises-design.md`
