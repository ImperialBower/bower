# Changelog

## Unreleased

### Breaking

- `bower-core`: `plan(book, catalog)` is now `BookPlan::resolve(book, catalog)`,
  and `lock_text(&plan)` is now `plan.lock_text()`. The free functions remain
  for one release, `#[deprecated]`, and are still in the prelude.
- `bower::render`: the free functions moved into impl blocks, with no
  deprecated wrappers:
  - `render::chapter(…)` is now `Renders::default().chapter(…)`.
  - `body_lines` is now `Fence::body_lines`.
  - `footer`, `checkout_line`, `merge_line`, `output_commands`,
    `output_session`, `error_caption`, `output_caption`, `exercise_box` and
    `escape_link_text` are now on `StepText`.

### Fixed

- `make slow` puts `target/debug` on `PATH` for the publish lane, so
  `a_site_render_serves_its_404_page_from_the_site_path` finds `mdbook-bower`
  on CI. mdBook 0.4 only warns when a preprocessor is missing, which is why
  it passed locally; CI's newer mdBook refuses to build.
