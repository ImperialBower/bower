//! "Did this change?" — a short, stable fingerprint of some text or bytes.

/// FNV-1a, written out rather than pulled in: "did this change" needs no
/// cryptography, and this project has declined a dependency for less. Stable
/// across runs and machines, which is all the site marker (EPIC-08) and a
/// media mark's stamp (EPIC-26) ask of it.
pub struct Digest;

impl Digest {
    /// The digest of `text`: 16 lowercase hex digits.
    #[must_use]
    pub fn of(text: &str) -> String {
        Self::of_bytes(text.as_bytes())
    }

    /// [`Digest::of`] over raw bytes. A figure's SVG is text; its `.wasm` is
    /// not, and the site fingerprint has to hash both.
    #[must_use]
    pub fn of_bytes(bytes: &[u8]) -> String {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for b in bytes {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
        format!("{h:016x}")
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod digest_tests {
    use super::*;

    /// Published FNV-1a 64 vectors: a different function would turn every
    /// site and every stamp stale at once.
    #[test]
    fn digest__is_fnv_1a() {
        assert_eq!(Digest::of(""), "cbf29ce484222325");
        assert_eq!(Digest::of("a"), "af63dc4c8601ec8c");
        assert_eq!(Digest::of("foobar"), "85944171f73967e8");
    }
}
