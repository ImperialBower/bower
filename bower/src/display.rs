//! Terminal-safe display of text bower did not write (EPIC-29 Phase 4).
//!
//! A book, a fetched branch or a remote controls many strings that bower
//! prints: file names, lock lines, PR titles, `SUMMARY.md` links, a remote's
//! marker. Printed raw, a control byte in one of them is a command to the
//! operator's terminal: `\r` overwrites the line before it, ESC starts a
//! sequence that can recolour, clear or retitle the screen, and an OSC
//! sequence can write a hyperlink or the clipboard. [`Shown`] prints those
//! bytes as visible escapes instead.

use std::fmt;

/// A book- or remote-controlled string, displayed with control characters as
/// visible escapes: C0 controls (`\n`, `\r`, `\t`, `\x1b`, …), DEL (`\x7f`)
/// and the C1 controls U+0080–U+009F (`\u{9b}`, …), which some terminals
/// read as ESC sequences too.
///
/// Everything else, including a backslash, is printed as it is. That keeps
/// honest text byte for byte the same, so a message's shape does not change,
/// as it would with `{:?}`, which also quotes the string.
#[derive(Clone, Copy, Debug)]
pub struct Shown<'a>(pub &'a str);

impl Shown<'_> {
    /// Whether `c` is printed as an escape.
    #[must_use]
    pub fn is_escaped(c: char) -> bool {
        c.is_control()
    }
}

impl fmt::Display for Shown<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut rest = self.0;
        while let Some(at) = rest.find(Self::is_escaped) {
            f.write_str(&rest[..at])?;
            let c = rest[at..].chars().next().unwrap_or_default();
            match c {
                '\n' => f.write_str("\\n")?,
                '\r' => f.write_str("\\r")?,
                '\t' => f.write_str("\\t")?,
                c if u32::from(c) < 0x80 => write!(f, "\\x{:02x}", u32::from(c))?,
                c => write!(f, "\\u{{{:x}}}", u32::from(c))?,
            }
            rest = &rest[at + c.len_utf8()..];
        }
        f.write_str(rest)
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod display_tests {
    use super::*;

    fn shown(s: &str) -> String {
        Shown(s).to_string()
    }

    #[test]
    fn shown__escapes_controls_and_leaves_text_alone() {
        assert_eq!(shown("a\nb"), "a\\nb");
        assert_eq!(shown("ok\rFAKE"), "ok\\rFAKE");
        assert_eq!(shown("\x1b[2J"), "\\x1b[2J");
        assert_eq!(shown("tab\there"), "tab\\there");
        assert_eq!(shown("nul\0"), "nul\\x00");
        assert_eq!(shown("del\x7f"), "del\\x7f");
    }

    #[test]
    fn shown__escapes_an_osc_sequence_whole() {
        // OSC 8, a terminal hyperlink, ended by BEL and by ST (ESC \).
        assert_eq!(
            shown("\x1b]8;;https://evil.example\x07click\x1b]8;;\x1b\\"),
            "\\x1b]8;;https://evil.example\\x07click\\x1b]8;;\\x1b\\"
        );
    }

    #[test]
    fn shown__escapes_c1_controls() {
        // U+009B is CSI on terminals that read 8-bit controls.
        assert_eq!(shown("\u{9b}31m"), "\\u{9b}31m");
    }

    #[test]
    fn shown__plain_text_is_unchanged() {
        for s in [
            "",
            "src/ch01.md",
            "step-001-cargo-new",
            "Ünïcödé — “quotes” 🃏",
            "a\\nb is a backslash and an n",
        ] {
            assert_eq!(shown(s), s);
        }
    }

    #[test]
    fn shown__keeps_width_and_alignment_flags_out_of_it() {
        // `{:<12}` is applied by the caller to a label, never to `Shown`; a
        // `Shown` inside `format!` prints only the escaped text.
        assert_eq!(format!("[{}]", Shown("x\ny")), "[x\\ny]");
    }
}
