# The command surface

One global flag, `--book <DIR>` (default `.`), names the book root holding
`bower.toml`. Config is loaded before dispatch, so a bad `bower.toml` fails every
subcommand identically — except `bower follow`, which runs inside a generated
repository and is dispatched first. An unmatched `--repo` prints `bower: no repo matched`
and exits non-zero in every command — empty output plus exit 0 reads as success.

# The loop

* [bower plan](plan.md) - resolve the book, print the plan, write `bower.lock`.
* [bower build](build.md) - replay the plan into a git repository, one commit per step.
* [bower verify](verify.md) - run each step's declared expectation against a real compiler.
* [bower status](status.md) - report drift between book, lock, built repo, and rendered site.
* [bower media](media.md) - which sections have a recording, and which recordings no longer match their text.

# Shipping

* [bower publish](publish.md) - render the book: `--target html | epub | pdf`.
* [bower push](push.md) - publish the repository, its branches and pull requests, its site, and its release. Dry run unless `--execute`.

# After shipping

* [bower branch-report](branch-report.md) - fetch every branch and tag on the published remote and check each against the book's own commands. Read-only.

# For readers

* [bower-follow](follow.md) - walk a generated repository step by step and judge your own tree with the book's checks; `bower follow` execs it.

# Not yet built

`--target ipynb` is specified but unimplemented — see
[the notebook target](/roadmap/notebook-target.md).
