# KaTeX 0.16.4 stylesheet and fonts, vendored

The stylesheet the HTML book's math needs. It is served from here, not from
jsDelivr, so a chapter loads from one origin (the bowery proof checks this) and
the book works offline. `book.toml` sets `no-css = true` on
`[preprocessor.katex]`, and `theme/head.hbs` links `katex.min.css`.

Copied unchanged from the npm package `katex@0.16.4`, the version
`mdbook-katex` 0.10.0 would otherwise load from jsDelivr:

- `katex.min.css` ← `dist/katex.min.css`
- `fonts/*.woff2` ← `dist/fonts/*.woff2`. Only the woff2 files: the stylesheet
  lists woff2 first, and every current browser takes it, so the `.woff` and
  `.ttf` fallbacks are never fetched.
- `LICENSE` ← the package's MIT licence.

Package tarball SHA-256:
`079333bb5ea5501b3636e40301f7af8b68663d7cd51d1b20eae02442b73c6973`.

When `mdbook-katex` moves to a new KaTeX, replace these files with that
version's and update this note.
