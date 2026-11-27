//! The command line, parsed by hand: a few verbs and flags do not need `clap`,
//! which would be most of the build.

use std::path::PathBuf;

use crate::error::FollowError;

/// What the reader asked for.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Verb {
    /// `start [<url> [<dir>]] [--from <step>] [--restart]`
    Start {
        url: Option<String>,
        dir: Option<PathBuf>,
        from: Option<String>,
        restart: bool,
    },
    /// `where`
    Where,
    /// `diff [--stat]`
    Diff { stat: bool },
    /// `next [--hands-on] [--force] [--no-check] [--reveal]`
    Next {
        force: bool,
        no_check: bool,
        reveal: bool,
        hands_on: bool,
    },
    /// `check [--at <step>]`
    Check { at: Option<String> },
    /// `help`, `-h`, `--help`, or no verb.
    Help,
    /// `version`, `-V`, `--version`.
    Version,
}

impl Verb {
    /// The usage text `help` prints.
    pub const USAGE: &str = "\
bower-follow — follow a bower-generated repository step by step

usage:
  bower-follow start [<url> [<dir>]] [--from <step>] [--restart]
                      clone if a URL is given; branch `follow` at the step
  bower-follow where  the step you are on, its chapter, and the book's URL
  bower-follow diff [--stat]
                      your working tree against the book's tree for the step
  bower-follow next [--force] [--no-check] [--reveal]
                      show the next step's diff, write its files, run check;
                      refuses to overwrite a file you changed unless --force.
                      On an exercise, a tree that passes check is accepted
                      as your answer instead. --reveal shows an answer the
                      book keeps hidden
  bower-follow next --hands-on
                      write only the next step's given files (its tests and
                      build files); you write the rest
  bower-follow check [--at <step>]
                      the book's own verification, against your tree:
                      exit 0 when the step's claim holds, 1 when it does not.
                      --at judges as if at that step, with no `start` — for
                      a fork's CI

A step is named by its id (test-that-fails), its tag, or its number (11).";

    /// Read the arguments after the program name.
    ///
    /// # Errors
    ///
    /// [`FollowError::Usage`] for an unknown verb or flag, a flag missing its
    /// value, or a stray argument.
    pub fn parse<I>(args: I) -> Result<Verb, FollowError>
    where
        I: IntoIterator<Item = String>,
    {
        let mut args = args.into_iter();
        let Some(verb) = args.next() else {
            return Ok(Verb::Help);
        };
        let rest: Vec<String> = args.collect();
        match verb.as_str() {
            "help" | "-h" | "--help" => Self::none(&verb, &rest, Verb::Help),
            "version" | "-V" | "--version" => Self::none(&verb, &rest, Verb::Version),
            "where" => Self::none(&verb, &rest, Verb::Where),
            "diff" => Self::diff(&rest),
            "check" => Self::check(&rest),
            "next" => Self::next(&rest),
            "start" => Self::start(rest),
            other => Err(FollowError::Usage(format!("unknown command `{other}`"))),
        }
    }

    fn none(verb: &str, rest: &[String], v: Verb) -> Result<Verb, FollowError> {
        match rest.first() {
            None => Ok(v),
            Some(a) => Err(FollowError::Usage(format!(
                "`{verb}` takes no arguments, got `{a}`"
            ))),
        }
    }

    fn diff(rest: &[String]) -> Result<Verb, FollowError> {
        let mut stat = false;
        for a in rest {
            match a.as_str() {
                "--stat" => stat = true,
                other => return Err(Self::unexpected("diff", other)),
            }
        }
        Ok(Verb::Diff { stat })
    }

    fn check(rest: &[String]) -> Result<Verb, FollowError> {
        match rest {
            [] => Ok(Verb::Check { at: None }),
            [flag, step] if flag == "--at" => Ok(Verb::Check {
                at: Some(step.clone()),
            }),
            [flag] if flag.starts_with("--at=") => Ok(Verb::Check {
                at: Some(flag["--at=".len()..].to_string()),
            }),
            [flag] if flag == "--at" => Err(FollowError::Usage("`--at` needs a step".to_string())),
            [other, ..] => Err(Self::unexpected("check", other)),
        }
    }

    fn next(rest: &[String]) -> Result<Verb, FollowError> {
        let (mut force, mut no_check, mut reveal, mut hands_on) = (false, false, false, false);
        for a in rest {
            match a.as_str() {
                "--force" => force = true,
                "--no-check" => no_check = true,
                "--reveal" => reveal = true,
                "--hands-on" => hands_on = true,
                other => return Err(Self::unexpected("next", other)),
            }
        }
        if hands_on && reveal {
            return Err(FollowError::Usage(
                "`--hands-on` writes only the given files, so `--reveal` has nothing to show"
                    .to_string(),
            ));
        }
        Ok(Verb::Next {
            force,
            no_check,
            reveal,
            hands_on,
        })
    }

    fn start(rest: Vec<String>) -> Result<Verb, FollowError> {
        let mut from = None;
        let mut restart = false;
        let mut positional = Vec::new();
        let mut it = rest.into_iter();
        while let Some(a) = it.next() {
            match a.as_str() {
                "--restart" => restart = true,
                "--from" => {
                    from =
                        Some(it.next().ok_or_else(|| {
                            FollowError::Usage("`--from` needs a step".to_string())
                        })?);
                }
                _ if a.starts_with("--from=") => from = Some(a["--from=".len()..].to_string()),
                _ if a.starts_with('-') => return Err(Self::unexpected("start", &a)),
                _ => positional.push(a),
            }
        }
        if positional.len() > 2 {
            return Err(Self::unexpected("start", &positional[2]));
        }
        let mut positional = positional.into_iter();
        Ok(Verb::Start {
            url: positional.next(),
            dir: positional.next().map(PathBuf::from),
            from,
            restart,
        })
    }

    fn unexpected(verb: &str, arg: &str) -> FollowError {
        FollowError::Usage(format!("`{verb}` does not take `{arg}`"))
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod tests {
    use super::*;

    struct Fx;

    impl Fx {
        fn parse(line: &str) -> Result<Verb, FollowError> {
            Verb::parse(line.split_whitespace().map(String::from))
        }
    }

    #[test]
    fn args__no_verb_is_help() {
        assert_eq!(Fx::parse("").unwrap(), Verb::Help);
    }

    #[test]
    fn args__start_takes_url_dir_from_and_restart() {
        assert_eq!(
            Fx::parse("start https://x/y.git here --from 11 --restart").unwrap(),
            Verb::Start {
                url: Some("https://x/y.git".into()),
                dir: Some("here".into()),
                from: Some("11".into()),
                restart: true,
            }
        );
        assert_eq!(
            Fx::parse("start --from=test-that-fails").unwrap(),
            Verb::Start {
                url: None,
                dir: None,
                from: Some("test-that-fails".into()),
                restart: false,
            }
        );
    }

    #[test]
    fn args__refuses_what_it_does_not_know() {
        for bad in [
            "start --from",
            "start a b c",
            "where now",
            "diff --cached",
            "push",
        ] {
            assert!(
                matches!(Fx::parse(bad), Err(FollowError::Usage(_))),
                "{bad}"
            );
        }
    }

    #[test]
    fn args__diff_stat() {
        assert_eq!(Fx::parse("diff --stat").unwrap(), Verb::Diff { stat: true });
        assert_eq!(Fx::parse("diff").unwrap(), Verb::Diff { stat: false });
    }

    #[test]
    fn args__next_and_check() {
        assert_eq!(
            Fx::parse("next --no-check --force").unwrap(),
            Verb::Next {
                force: true,
                no_check: true,
                reveal: false,
                hands_on: false,
            }
        );
        assert_eq!(
            Fx::parse("next --hands-on --force").unwrap(),
            Verb::Next {
                force: true,
                no_check: false,
                reveal: false,
                hands_on: true,
            }
        );
        assert!(matches!(
            Fx::parse("next --hands-on --reveal"),
            Err(FollowError::Usage(_))
        ));
        assert_eq!(Fx::parse("check").unwrap(), Verb::Check { at: None });
        assert_eq!(
            Fx::parse("check --at 11").unwrap(),
            Verb::Check {
                at: Some("11".into())
            }
        );
        assert!(Fx::parse("check now").is_err());
        assert!(Fx::parse("check --at").is_err());
        assert!(Fx::parse("next --hard").is_err());
    }
}
