# Math in a bower book: `mathjax-support` or `mdbook-katex`

1 November 2026 · written on branch `hover` at `a9b244d`. Applied to
`rust4failures` the same day (`books/rust4failures/book.toml`).

## Summary

- **Recommendation:** use `mdbook-katex`, matched to the mdBook
  version (`0.10.x` for mdBook 0.5, which the repo is on now), with `$…$` for
  inline math and `$$…$$` for display math. That syntax goes through all three
  of bower's targets unchanged: pandoc reads the same delimiters for the epub
  and the PDF. mdBook's built-in `mathjax-support` uses `\\(…\\)`, which works
  only in HTML and comes out as stray text in the epub and the PDF.
- **One cost:** with KaTeX, a dollar amount in prose must be written `\$`.
  Otherwise `$100,000, and … $3,846.16` is typeset as math. `\$` gives a plain
  dollar sign in all three targets.
- **One gap:** none of the three routes fails the build on bad math. If bower
  should catch broken formulas, it has to check them itself (see the last
  section).

Everything below was checked on the toolchain this repo uses: mdbook 0.4.52,
pandoc 3.13 and typst 0.15.1. The sample input is in the appendix.

> **Update, 21 November 2026.** The repo is on mdBook 0.5.4 now, and
> `rust4failures` builds with `mdbook-katex` 0.10.0. The install instructions
> below are current. The findings elsewhere in this document were made on
> 0.4.52 and were not re-checked.

---

## Where a formula goes in bower

A chapter reaches the reader by two routes, and math has to survive both:

| Target | Route | Who sees `$…$` |
| --- | --- | --- |
| HTML | `mdbook build`, which runs `mdbook-bower` as a preprocessor (`bower/src/publish.rs:1227-1255`) | mdBook, then any math preprocessor or script |
| epub | bower renders the chapters, then `pandoc --from markdown --to epub` (`publish.rs:1022-1031`) | pandoc |
| PDF | bower renders the chapters, then `pandoc --from markdown --to typst` and `typst compile` (`publish.rs:1355-1380`) | pandoc |

The epub and PDF routes never run mdBook, so `book.toml` cannot affect them.
pandoc's markdown reader reads TeX math between `$…$` and `$$…$$` by default
(the `tex_math_dollars` extension). It writes MathML into the epub and native
Typst math into the PDF. The only real choice is the HTML side, and the right
choice there is the one that uses pandoc's delimiters.

Today no `book.toml` enables either option. The only trace is the stock
`{{#if mathjax_support}}` block in `books/rust4failures/theme/index.hbs:51-54`.

## Option A: mdBook's built-in `mathjax-support`

```toml
[output.html]
mathjax-support = true
```

mdBook adds a `<script>` tag that loads MathJax **2.7.1** from cdnjs. The
browser then typesets the page when it loads. In mdBook 0.4.x the delimiters
are:

| Kind | In the `.md` file | Notes |
| --- | --- | --- |
| Inline | `\\( x^2 \\)` | The backslash must be doubled. A single `\(` is a Markdown escape and becomes `(` |
| Display | `$$ … $$` or `\\[ … \\]` | |

What the test showed:

- **Markdown parses the math first.** `$$a*1 + b*1$$` becomes
  `$$a<em>1 + b</em>1$$` before MathJax sees it. The same happens to `_` and
  `*` in any formula with two of them. The fix is to escape them, which makes
  the source hard to read.
- **It works only in HTML.** The same file through pandoc gives the epub the
  literal text `\( x^2 \)`, and the PDF gets `\\( x^2 \\)` printed on the page.
  `\\[ \sum … \\]` loses the `\sum` entirely. The doubled backslashes that
  mdBook needs are exactly what pandoc does not read as math.
- **It needs the network and a script.** A reader offline, an archived copy of
  the site, or anyone with script blocked sees raw TeX. MathJax 2.7.1 is also
  several major versions old.
- **Costs:** none. It needs no install, and `rust4failures`' custom
  `index.hbs` already has the hook.

Use it only for a book that will only ever be HTML, which no bower book is.

## Option B: `mdbook-katex` (recommended)

A preprocessor that renders the math to HTML at build time. The page holds
finished KaTeX markup and needs only a stylesheet, with no script.

### Install

```sh
cargo install mdbook-katex --version '^0.10' --locked
```

**Match the mdBook version.** `mdbook-katex` 0.10 reads mdBook 0.5's book
format (`items`), and 0.9 reads 0.4's (`sections`). A mismatch stops the build:
0.10 under mdBook 0.4.52 fails with `missing field 'items'`. The repo moved to
mdBook 0.5 (0.5.4) and `mdbook-katex` 0.10.0 on 21 November 2026. On mdBook
0.4, use `--version '^0.9'` instead. 0.9.4 works there, and its warning about
being built against 0.4.48 is harmless.

`make` targets and CI would need the binary on `PATH`, the same way they need
`mdbook-bower` now.

### Configure

```toml
[preprocessor.bower]
command = "mdbook-bower"

[preprocessor.katex]
# Run after bower expands its directives, so the math in bower's output is
# rendered too. Code fences are skipped either way.
after = ["links", "bower"]
# Optional:
# macros = "theme/macros.txt"   # \EV, \Pr and the like, defined once per book
# no-css = true                  # serve katex.min.css from theme/ instead of jsDelivr
```

Tested with `"bower"` in the list on a copy of `rust4failures`, through
`bower publish --target html`: formulas rendered, `\$` amounts and `$` in
inline code were left alone, and no other page picked up KaTeX markup.
`rust4failures` has math turned on with this block.

### Write

| Kind | In the `.md` file |
| --- | --- |
| Inline | `$p = \binom{52}{5}$` |
| Display | `$$P(\text{collision}) \approx 1 - e^{-n^2/2N}$$` |
| A dollar sign | `\$100,000` |

What the test showed:

- **HTML:** both forms rendered. `$$a*1 + b*1 = \sum_{i=1}^n i$$` came
  through intact, because the preprocessor runs before Markdown does. `$` in
  a code fence (`echo $HOME and $x$`) was left alone.
- **epub and PDF:** the same file gave MathML in the epub and Typst math
  that `typst compile` turned into a PDF. Nothing needs to change in
  `publish.rs`.
- **Dollar amounts get typeset.** Without escaping,
  `around $100,000, and two weeks at $3,846.16` and `will be $2. And $7`
  were both typeset as math. pandoc left the same lines alone, because it
  will not end math at a `$` followed by a digit. KaTeX has no such rule.
  pandoc's rule is not a guarantee either: `between $5 and 10$` would still be
  math. Written as
  `\$100,000`, the amount is a plain dollar sign in HTML, the epub and the PDF.
- **Offline:** the page needs `katex.min.css` (by default from
  `cdn.jsdelivr.net`, KaTeX 0.16.4) and its fonts. With `no-css = true` and
  the stylesheet copied into `theme/`, the book needs no network.
  `rust4failures` does this since 21 November 2026: `mdbook-katex` 0.10
  links the jsDelivr stylesheet from *every* chapter, math or not, which broke
  the bowery proof's one-origin check. The stylesheet and its woff2 fonts are
  vendored under `src/katex/` (mdBook copies them into the book) and linked
  from `theme/head.hbs`. See `books/rust4failures/src/katex/README.md`.

### Books that would need edits

Only `rust4failures` has dollar amounts in its prose today:

```
books/rust4failures/src/1stPerspective/ch00b-Signing_Bonus.md:17-18
books/rust4failures/src/prelude/ch00a-introduction.md   (4 lines, e.g. :12, :16)
books/rust4failures/src/old/ch00c-why_rust.md:150
```

Each of those `$` is now `\$`, except in `old/`, which is not in
`SUMMARY.md`. Do the same for any poker book, where amounts like `$5/$10`
are common. The other way round is to enable the preprocessor only in the
books that need math, which for now means `hello-playbook`.

## Bad math does not fail the build

Each route accepts broken TeX and keeps going:

| Route | `$\frac{1$` or `$\nosuch{x}$` |
| --- | --- |
| `mdbook-katex`, default | Builds with exit 0. The page shows a red `katex-error` span |
| `mdbook-katex`, `throw-on-error = true` | Builds with exit 0, logs a `WARN`, and prints the raw TeX on the page |
| pandoc → epub / Typst | Builds, logs `[WARNING] Could not convert TeX math`, and prints the raw TeX |

For a tool built on controlled failing, that is the wrong default. If bower
takes this on, the natural home is `bower verify`. It would parse every
`$…$` outside code fences with the same TeX parser (KaTeX's, or pandoc's
reader) and report the chapter and line. This is a short step from what
EPIC-23 already plans. That spike is about checking the *numbers* a formula
produces. This check is about the formula *parsing* at all, and it can ship
first.

## Relation to EPIC-23 (Sage)

`docs/EPIC-23_SPIKE_Sage.md` lists "LaTeX that the page typesets" as one kind
of Sage result. This note settles how that LaTeX is written: `$…$` and
`$$…$$`, rendered by `mdbook-katex` in HTML and by pandoc for the epub and
the PDF. A ```` ```sage-out ```` fence that holds math should give back those
delimiters and nothing else.

---

## Appendix: the test input

```markdown
Inline $p = \binom{52}{5}$ here.

$$a*1 + b*1 = \sum_{i=1}^n i$$

Salary of around $100,000, and two weeks at $3,846.16 per worker.

That will be $2. And $7 an hour.

MathJax style inline \\( x^2 \\) and display:

\\[ \sum_{i=1}^n i \\]
```

Built three ways: `mdbook build` with `mathjax-support = true`, `mdbook build`
with `[preprocessor.katex]` (0.9.4), and `pandoc --from markdown --to
epub|typst` followed by `typst compile`.
