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
- `bower-core`: every other free function moved into an impl block, under
  its original name:
  - `branch::*` is now on `BranchSummary`.
  - `capture::*` is now on a new `Recorded` unit struct.
  - `display::*` is now on `BlockDisplay`.
  - `step::*` is now on `Step`.
  - `tree::*` is now on `TreeState`.
  
  The prelude's `drift`, `error_codes`, `normalize`, `rewrite`, `tidy` and
  `show_marker` remain for one release, `#[deprecated]`. The prelude also
  exports `Recorded`.
- `bower-testkit`: these moved into impl blocks, with no deprecated wrappers:
  - `fixtures::*` is now on `Fixture`, so `fixtures::hello_playbook()` is
    `Fixture::hello_playbook()`.
  - `generators::arb_*` is now on a new `Generators` struct, which the
    prelude exports in place of the free `arb_*`.
  - `textures::*` is now on `Textures`.
- `bower`: every module's free functions moved into an impl block, with no
  deprecated wrappers:
  - `branch_report` → `BranchReport`
  - `forge` → `ForgeCli`
  - `materialize` → `Materialize`
  - `mdbook` → `MdBook`
  - `publish` → `Publish`
  - `push` → `PushPlan`
  - `replay` → `Replayer`
  - `schedule` → `Schedule`; `schedule::schedule` is now `Schedule::new`
  - `status` → `StatusReport`
  - `trailers` → `Trailers`
  - `verify` → `Verifier`
  
  `verify`'s private `run` is now `Verifier::run_command`, since `Verifier`
  already had a `run`.

### Fixed

- `make slow` puts `target/debug` on `PATH` for the publish lane, so
  `a_site_render_serves_its_404_page_from_the_site_path` finds `mdbook-bower`
  on CI. mdBook 0.4 only warns when a preprocessor is missing, which is why
  it passed locally; CI's newer mdBook refuses to build.
