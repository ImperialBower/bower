//! The verification matrix (spec § 6): what a step's `expect` claims, and
//! whether what happened upholds it.
//!
//! One definition for every judge (EPIC-14 Decision 4): `bower verify`, the
//! exercise box's "run this", and `bower-follow check` all come here. The
//! kernel runs nothing — [`Verdict::judge`] takes the runner as a closure, so
//! processes stay with the caller.

use std::collections::BTreeMap;

use crate::directive::Expect;
use crate::plan::RepoPlan;

/// The result of running one command in one tree.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Outcome {
    pub command: String,
    pub success: bool,
    /// The command ran past its deadline and was killed. `success` is then
    /// false, and no claim can be upheld by it.
    pub timed_out: bool,
    /// Both streams, interleaved in the order they were written: what a
    /// reader's terminal shows. The failure report prints its tail, and a
    /// recorded output is judged against it (EPIC-11 Decision 2).
    pub output: String,
}

/// A step's claim, measured against what actually happened.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Verdict {
    /// The step behaved as declared.
    Upheld,
    /// It did not. Carries enough to go and fix the book: what happened, the
    /// command that showed it, and what that command printed.
    Broken {
        happened: String,
        command: String,
        output: String,
    },
    /// `expect="none"`.
    Skipped,
}

/// One of a repo's two commands.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Which {
    /// Must compile the tree.
    Check,
    /// Must test it.
    Verify,
}

impl Which {
    /// Which command a reader runs after a step with this claim: `check` after
    /// a `compile_fail`, `verify` after anything with tests to run, nothing
    /// after a step the verifier skips. The exercise box names it, and
    /// `bower-follow check` runs it.
    #[must_use]
    pub fn for_reader(expect: Expect) -> Option<Which> {
        match expect {
            Expect::CompileFail => Some(Self::Check),
            Expect::TestFail | Expect::Pass => Some(Self::Verify),
            Expect::Skip => None,
        }
    }

    /// Whether the claim needs the verify command at all. A `compile_fail`
    /// claim is settled by `check` alone; `none` runs nothing.
    #[must_use]
    pub fn needs_verify(expect: Expect) -> bool {
        matches!(expect, Expect::Pass | Expect::TestFail)
    }
}

/// What one libtest line said about one test.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum TestResult {
    Ignored,
    Ok,
    Failed,
}

impl TestResult {
    /// Every `test <name> ... ok|FAILED|ignored` line of libtest's human output,
    /// wherever it sits among the rest. Doc tests (`src/lib.rs - f (line 3)`)
    /// are names like any other. A name two test binaries share keeps its worst
    /// result.
    #[must_use]
    pub fn parse_libtest(output: &str) -> BTreeMap<String, TestResult> {
        let mut out = BTreeMap::new();
        for line in output.lines() {
            let Some(rest) = line.trim_end().strip_prefix("test ") else {
                continue;
            };
            let Some((name, said)) = rest.rsplit_once(" ... ") else {
                continue;
            };
            let result = match said {
                "ok" => Self::Ok,
                "FAILED" => Self::Failed,
                s if s == "ignored" || s.starts_with("ignored, ") => Self::Ignored,
                _ => continue,
            };
            out.entry(name.trim().to_string())
                .and_modify(|r: &mut TestResult| *r = (*r).max(result))
                .or_insert(result);
        }
        out
    }

    /// Does the libtest path `path` name the test the author called `name`?
    /// The whole path, or any `::`-suffix of it (EPIC-13 Decision 2).
    #[must_use]
    pub fn names(path: &str, name: &str) -> bool {
        path == name || path.strip_suffix(name).is_some_and(|p| p.ends_with("::"))
    }
}

/// The part a step plays in a strict exercise (EPIC-13): the exercise whose
/// named tests must be the ones that fail, or the solution where they pass.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Role {
    Exercise(Vec<String>),
    Solution(Vec<String>),
}

impl Role {
    /// Every step of `plan` with a role, by step id. A step never has both:
    /// an exercise with tests is `test_fail`, its solution `pass`.
    #[must_use]
    pub fn of(plan: &RepoPlan) -> BTreeMap<String, Role> {
        let mut roles = BTreeMap::new();
        for s in &plan.steps {
            if let Some(x) = s.exercise.as_ref().filter(|x| !x.tests.is_empty()) {
                roles.insert(s.id.0.clone(), Self::Exercise(x.tests.clone()));
                roles.insert(x.answer.0.clone(), Self::Solution(x.tests.clone()));
            }
        }
        roles
    }
}

impl Verdict {
    /// The matrix from spec § 6, as one pure function.
    ///
    /// `verify` is `None` whenever the verify command was not run — either the
    /// check failed, or the step declared `compile_fail` and the check is the
    /// whole claim.
    #[must_use]
    pub fn of(expect: Expect, check: &Outcome, verify: Option<&Outcome>) -> Verdict {
        let broken = |happened: &str, o: &Outcome| Verdict::Broken {
            happened: happened.to_string(),
            command: o.command.clone(),
            output: o.output.clone(),
        };

        if expect == Expect::Skip {
            return Verdict::Skipped;
        }
        // A killed command exits non-zero, which `compile_fail` and `test_fail`
        // would otherwise read as the failure they promised.
        if let Some(late) = std::iter::once(check).chain(verify).find(|o| o.timed_out) {
            return broken("it did not finish in time", late);
        }

        match expect {
            Expect::Skip => Verdict::Skipped,

            Expect::CompileFail => {
                if check.success {
                    broken("it compiled", check)
                } else {
                    Verdict::Upheld
                }
            }

            Expect::Pass => {
                if !check.success {
                    return broken("it did not compile", check);
                }
                match verify {
                    Some(v) if v.success => Verdict::Upheld,
                    Some(v) => broken("its tests failed", v),
                    None => broken("the verify command did not run", check),
                }
            }

            Expect::TestFail => {
                if !check.success {
                    return broken("it did not compile, so its tests never ran", check);
                }
                match verify {
                    Some(v) if v.success => broken("its tests passed", v),
                    Some(_) => Verdict::Upheld,
                    None => broken("the verify command did not run", check),
                }
            }
        }
    }

    /// EPIC-13 rule 7, as one pure function, called only once [`Verdict::of`]
    /// upheld the step. At an exercise the failed tests are exactly the named
    /// ones, and each ran; at its solution each named test ran and passed.
    /// Output Bower cannot read is `Broken`, never guessed at.
    #[must_use]
    pub fn named_tests(role: &Role, verify: &Outcome) -> Verdict {
        let broken = |happened: String| Verdict::Broken {
            happened,
            command: verify.command.clone(),
            output: verify.output.clone(),
        };
        let results = TestResult::parse_libtest(&verify.output);
        if results.is_empty() {
            return broken(
                "its verify command printed no test results Bower can read (libtest's `test … ok` lines)"
                    .to_string(),
            );
        }
        let (names, at_exercise) = match role {
            Role::Exercise(n) => (n, true),
            Role::Solution(n) => (n, false),
        };
        for name in names {
            let hits: Vec<TestResult> = results
                .iter()
                .filter(|(path, _)| TestResult::names(path, name))
                .map(|(_, r)| *r)
                .collect();
            if hits.is_empty() || hits.iter().all(|r| *r == TestResult::Ignored) {
                return broken(format!(
                    "test `{name}` never ran (cargo test stops at the first failing test binary; `cargo test --no-fail-fast` runs them all)"
                ));
            }
            if at_exercise && hits.contains(&TestResult::Ok) {
                return broken(format!(
                    "test `{name}` passed, so there is nothing for the reader to do"
                ));
            }
            if !at_exercise && hits.contains(&TestResult::Failed) {
                return broken(format!("test `{name}` failed at the solution"));
            }
        }
        if at_exercise
            && let Some((path, _)) = results.iter().find(|(path, r)| {
                **r == TestResult::Failed && !names.iter().any(|n| TestResult::names(path, n))
            })
        {
            return broken(format!(
                "test `{path}` failed too, and the exercise does not name it"
            ));
        }
        Verdict::Upheld
    }

    /// The whole matrix with the runner supplied: `run` is called for
    /// [`Which::Check`], then for [`Which::Verify`] only when the claim needs
    /// it and the check passed. Nothing runs for `expect="none"`. A strict
    /// exercise's `role` then has its named tests read. No I/O here.
    ///
    /// # Errors
    ///
    /// Whatever `run` returns: a command that could not be started at all is
    /// the caller's failure, not a verdict.
    pub fn judge<E>(
        expect: Expect,
        role: Option<&Role>,
        mut run: impl FnMut(Which) -> Result<Outcome, E>,
    ) -> Result<Verdict, E> {
        if expect == Expect::Skip {
            return Ok(Verdict::Skipped);
        }
        let check = run(Which::Check)?;
        let verify = if check.success && Which::needs_verify(expect) {
            Some(run(Which::Verify)?)
        } else {
            None
        };
        let verdict = Self::of(expect, &check, verify.as_ref());
        Ok(match (verdict, role, verify.as_ref()) {
            (Verdict::Upheld, Some(role), Some(v)) => Self::named_tests(role, v),
            (verdict, _, _) => verdict,
        })
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod verdict_tests {
    use super::*;

    struct Fx;

    impl Fx {
        fn outcome(cmd: &str, success: bool, timed_out: bool, output: &str) -> Outcome {
            Outcome {
                command: cmd.to_string(),
                success,
                timed_out,
                output: output.to_string(),
            }
        }

        fn ok(cmd: &str) -> Outcome {
            Self::outcome(cmd, true, false, "")
        }

        fn bad(cmd: &str) -> Outcome {
            Self::outcome(cmd, false, false, "error[E0308]: mismatched types\n")
        }

        fn late(cmd: &str) -> Outcome {
            Self::outcome(cmd, false, true, "")
        }

        /// A failing `cargo test` that printed `text`.
        fn tested(text: &str) -> Outcome {
            Self::outcome("cargo test", false, false, text)
        }

        fn named(role: &str, names: &[&str]) -> Role {
            let names = names.iter().map(ToString::to_string).collect();
            if role == "exercise" {
                Role::Exercise(names)
            } else {
                Role::Solution(names)
            }
        }

        fn happened(v: &Verdict) -> &str {
            match v {
                Verdict::Broken { happened, .. } => happened,
                _ => "",
            }
        }
    }

    #[test]
    fn matrix__pass_requires_both_to_succeed() {
        assert_eq!(
            Verdict::of(Expect::Pass, &Fx::ok("check"), Some(&Fx::ok("test"))),
            Verdict::Upheld
        );
        assert!(matches!(
            Verdict::of(Expect::Pass, &Fx::bad("check"), None),
            Verdict::Broken { .. }
        ));
        assert!(matches!(
            Verdict::of(Expect::Pass, &Fx::ok("check"), Some(&Fx::bad("test"))),
            Verdict::Broken { .. }
        ));
    }

    #[test]
    fn matrix__compile_fail_requires_check_to_fail() {
        assert_eq!(
            Verdict::of(Expect::CompileFail, &Fx::bad("check"), None),
            Verdict::Upheld
        );
        let broke = Verdict::of(Expect::CompileFail, &Fx::ok("check"), None);
        assert_eq!(Fx::happened(&broke), "it compiled");
    }

    #[test]
    fn matrix__test_fail_requires_check_to_pass_and_verify_to_fail() {
        assert_eq!(
            Verdict::of(Expect::TestFail, &Fx::ok("check"), Some(&Fx::bad("test"))),
            Verdict::Upheld
        );
        // Passing tests are the interesting failure: the book claimed a bug
        // that is no longer there.
        let v = Verdict::of(Expect::TestFail, &Fx::ok("check"), Some(&Fx::ok("test")));
        assert_eq!(Fx::happened(&v), "its tests passed");
        // A compile failure is not a test failure, and must not be accepted as
        // one — that would let a typo masquerade as a teaching point.
        assert!(matches!(
            Verdict::of(Expect::TestFail, &Fx::bad("check"), None),
            Verdict::Broken { .. }
        ));
    }

    #[test]
    fn matrix__none_is_skipped() {
        assert_eq!(
            Verdict::of(Expect::Skip, &Fx::bad("check"), None),
            Verdict::Skipped
        );
    }

    #[test]
    fn matrix__broken_carries_the_output() {
        match Verdict::of(Expect::Pass, &Fx::bad("check"), None) {
            Verdict::Broken {
                output, command, ..
            } => {
                assert!(output.contains("E0308"));
                assert_eq!(command, "check", "the report must name the command");
            }
            other => panic!("expected Broken, got {other:?}"),
        }
    }

    #[test]
    fn matrix__a_timeout_upholds_nothing() {
        // A killed command exits non-zero, which is exactly what
        // `compile_fail` and `test_fail` ask for. A step that hangs has not
        // failed the way the book says it does.
        let cases = [
            (Expect::CompileFail, Fx::late("check"), None),
            (Expect::TestFail, Fx::ok("check"), Some(Fx::late("test"))),
            (Expect::Pass, Fx::ok("check"), Some(Fx::late("test"))),
            (Expect::Pass, Fx::late("check"), None),
        ];
        for (expect, check, verify) in cases {
            let v = Verdict::of(expect, &check, verify.as_ref());
            assert!(
                Fx::happened(&v).contains("did not finish"),
                "{expect:?}: {v:?}"
            );
        }
    }

    #[test]
    fn judge__skips_verify_after_a_compile_fail_claim() {
        let mut ran = Vec::new();
        let v = Verdict::judge::<()>(Expect::CompileFail, None, |w| {
            ran.push(w);
            Ok(Fx::bad("check"))
        })
        .unwrap();
        assert_eq!(v, Verdict::Upheld);
        assert_eq!(ran, vec![Which::Check]);
    }

    #[test]
    fn judge__skips_verify_when_check_fails() {
        let mut ran = Vec::new();
        let v = Verdict::judge::<()>(Expect::Pass, None, |w| {
            ran.push(w);
            Ok(Fx::bad("check"))
        })
        .unwrap();
        assert_eq!(Fx::happened(&v), "it did not compile");
        assert_eq!(ran, vec![Which::Check]);
    }

    #[test]
    fn judge__never_runs_anything_for_none() {
        let v = Verdict::judge::<()>(Expect::Skip, None, |w| panic!("ran {w:?}")).unwrap();
        assert_eq!(v, Verdict::Skipped);
    }

    #[test]
    fn judge__runs_both_and_reads_named_tests() {
        let role = Fx::named("solution", &["adds"]);
        let v = Verdict::judge::<()>(Expect::Pass, Some(&role), |w| {
            Ok(match w {
                Which::Check => Fx::ok("cargo check"),
                Which::Verify => Fx::outcome("cargo test", true, false, "test adds ... ok\n"),
            })
        })
        .unwrap();
        assert_eq!(v, Verdict::Upheld);
        let missing = Verdict::judge::<()>(Expect::Pass, Some(&role), |w| {
            Ok(match w {
                Which::Check => Fx::ok("cargo check"),
                Which::Verify => Fx::outcome("cargo test", true, false, "test other ... ok\n"),
            })
        })
        .unwrap();
        assert!(Fx::happened(&missing).starts_with("test `adds` never ran"));
    }

    #[test]
    fn judge__passes_a_runner_error_through() {
        let r = Verdict::judge(Expect::Pass, None, |_| Err("no cargo"));
        assert_eq!(r, Err("no cargo"));
    }

    #[test]
    fn which__the_reader_runs_check_after_compile_fail_else_verify() {
        assert_eq!(Which::for_reader(Expect::CompileFail), Some(Which::Check));
        assert_eq!(Which::for_reader(Expect::TestFail), Some(Which::Verify));
        assert_eq!(Which::for_reader(Expect::Pass), Some(Which::Verify));
        assert_eq!(Which::for_reader(Expect::Skip), None);
    }

    #[test]
    fn libtest__every_result_line_is_read_and_the_worst_wins() {
        let out = concat!(
            "running 4 tests\n",
            "test tests::adds ... ok\n",
            "error: something on stderr\n",
            "test tests::subtracts ... FAILED\n",
            "test tests::slow ... ignored, takes a minute\n",
            "test tests::later ... ignored\n",
            "test result: FAILED. 1 passed; 1 failed; 2 ignored\n",
            "test src/lib.rs - add (line 3) ... ok\n",
            "   Running tests/two.rs\n",
            "test adds ... ok\n",
            "test tests::adds ... FAILED\n",
        );
        let r = TestResult::parse_libtest(out);
        assert_eq!(r.get("tests::subtracts"), Some(&TestResult::Failed));
        assert_eq!(r.get("tests::slow"), Some(&TestResult::Ignored));
        assert_eq!(r.get("tests::later"), Some(&TestResult::Ignored));
        assert_eq!(r.get("src/lib.rs - add (line 3)"), Some(&TestResult::Ok));
        assert_eq!(r.get("adds"), Some(&TestResult::Ok));
        // Two binaries, one name: the worst result stands.
        assert_eq!(r.get("tests::adds"), Some(&TestResult::Failed));
        assert_eq!(r.len(), 6, "{r:?}");
        assert!(TestResult::names("tests::adds", "adds"));
        assert!(TestResult::names("adds", "adds"));
        assert!(!TestResult::names("tests::readds", "adds"));
    }

    #[test]
    fn named__exercise_upheld_when_exactly_the_named_tests_fail() {
        let out = Fx::tested("test tests::doubles_two ... FAILED\ntest tests::other ... ok\n");
        let v = Verdict::named_tests(&Fx::named("exercise", &["doubles_two"]), &out);
        assert_eq!(v, Verdict::Upheld);
    }

    #[test]
    fn named__an_unnamed_failure_breaks_the_exercise() {
        let out = Fx::tested("test tests::doubles_two ... FAILED\ntest tests::other ... FAILED\n");
        let v = Verdict::named_tests(&Fx::named("exercise", &["doubles_two"]), &out);
        assert_eq!(
            Fx::happened(&v),
            "test `tests::other` failed too, and the exercise does not name it"
        );
    }

    #[test]
    fn named__a_passing_named_test_breaks_the_exercise() {
        let out = Fx::tested("test tests::doubles_two ... ok\ntest tests::other ... FAILED\n");
        let v = Verdict::named_tests(&Fx::named("exercise", &["doubles_two"]), &out);
        assert_eq!(
            Fx::happened(&v),
            "test `doubles_two` passed, so there is nothing for the reader to do"
        );
    }

    #[test]
    fn named__a_test_that_never_ran_is_broken_with_the_no_fail_fast_hint() {
        let out = Fx::tested("test tests::other ... FAILED\n");
        let v = Verdict::named_tests(&Fx::named("exercise", &["doubles_two"]), &out);
        assert!(
            Fx::happened(&v).starts_with("test `doubles_two` never ran"),
            "{v:?}"
        );
        assert!(Fx::happened(&v).contains("--no-fail-fast"), "{v:?}");
    }

    #[test]
    fn named__unreadable_output_is_broken_not_guessed() {
        let out = Fx::tested("    FAIL [   0.004s] failers tests::doubles_two\n");
        let v = Verdict::named_tests(&Fx::named("exercise", &["doubles_two"]), &out);
        assert!(
            Fx::happened(&v)
                .starts_with("its verify command printed no test results Bower can read"),
            "{v:?}"
        );
    }

    #[test]
    fn named__solution_must_report_every_named_test_ok() {
        let role = Fx::named("solution", &["doubles_two", "halves"]);
        let ok = Fx::tested("test tests::doubles_two ... ok\ntest halves ... ok\n");
        assert_eq!(Verdict::named_tests(&role, &ok), Verdict::Upheld);
        let missing = Fx::tested("test tests::doubles_two ... ok\n");
        assert!(
            Fx::happened(&Verdict::named_tests(&role, &missing))
                .starts_with("test `halves` never ran")
        );
        let failed = Fx::tested("test tests::doubles_two ... ok\ntest halves ... FAILED\n");
        assert_eq!(
            Fx::happened(&Verdict::named_tests(&role, &failed)),
            "test `halves` failed at the solution"
        );
    }

    #[test]
    fn role__exercise_and_its_answer_are_assigned() {
        use crate::prelude::{BookPlan, BookSource, Chapter, RepoCatalog};
        let text = concat!(
            "<!-- bower repo=\"r\" file=\"src/lib.rs\" step=\"ex\" expect=\"test_fail\" exercise=\"Fix\" tests=\"t\" -->\n",
            "```rust\n#[test]\nfn t() {}\n```\n",
            "<!-- bower repo=\"r\" file=\"src/lib.rs\" op=\"replace\" step=\"fix\" -->\n",
            "```rust\n#[test]\nfn t() {}\n```\n",
        );
        let book = BookSource::from_chapters(vec![Chapter::new("ch.md", text)]);
        let plan = BookPlan::resolve(&book, &RepoCatalog::from_names(&["r"])).unwrap();
        let roles = Role::of(plan.repo("r").unwrap());
        assert_eq!(
            roles.get("ex"),
            Some(&Role::Exercise(vec!["t".to_string()]))
        );
        assert_eq!(
            roles.get("fix"),
            Some(&Role::Solution(vec!["t".to_string()]))
        );
    }
}
