# EPIC-27: Media hosting — the files leave the site (HOST)

## Summary

- **Builds:** a `MediaHost` beside `Forge`, a generated `media.lock`, and a
  `[media]` table in `bower.toml`. `bower push` uploads a book's recordings to
  a store. `bower status` reports a recording that changed, is missing, or was
  never pushed.
- **Why:** hours of audio do not belong in a git branch, and a site cannot be
  gated later if its media is baked in.
- **Shape:** files are stored under content-addressed keys and never
  overwritten. The page names a file by key, and one `base` turns the key into
  a URL. That indirection is the seam for access control.
- **Proves it:** `hello-playbook`'s narration plays from a store, `gh-pages`
  carries no audio, and a second push uploads nothing. All of it is tested
  against a directory store with no network.
- **Status:** Planned, filed 10 November 2026. Nothing built.

Second of three, after [EPIC-26](EPIC-26_Section_Media.md) and before
[EPIC-28](EPIC-28_Book_Home.md).

---

## Actions

*Checked 17 November 2026 at `b6d9c2b`.*

Sixth in the build order ([`BACKLOG.md`](../BACKLOG.md) § Order and seams).
**Blocked on EPIC-26** (item 0a).

1. **Wait for EPIC-26 to merge.**
2. **Decide open question 1, the network CLI.** Item 0b needs it. The lean is
   one tool that speaks to many object stores.
3. **Spike open question 2 before Phase 2.** Does a forge release stream and
   seek well enough to be a media host?
4. **Phases 1–4.** Keys and `media.lock`; the hosts; push and render; the
   sample book and docs.

Access control is deferred (§ Deferred: gating). Open questions 3–6 are
undecided and block nothing.

---

## Context

### Where a book's bytes go today

| Bytes | Where | Published by |
|---|---|---|
| The generated repo | a forge repository | `bower push` (`bower/src/push.rs:185`) |
| The rendered site | `site_branch` of that repository | `plan_site` (`bower/src/push.rs:739`) |
| The epub and the PDF | a release on that repository | `plan_release` (`bower/src/push.rs:606`) |
| Recordings (EPIC-26) | inside the site, as assets | the site push |

The last row is the problem. `push_tree` (`bower/src/forge.rs:140`) publishes
the site as one orphan commit, so the branch keeps no history, but that
commit holds every recording: the whole audiobook is part of every site
push, a Pages site has size and bandwidth limits that narration will reach,
and media baked into the site can never be gated.

### The pieces that already exist

- **A trait for the outside world.** `Forge` (`bower/src/forge.rs:85`), with
  `FakeForge` (`bower/src/forge.rs:286`) for tests and `GitHubForge`
  (`bower/src/forge.rs:574`) shelling out to `gh` and `git`.
- **A pure plan the dry run prints.** `PushPlan` (`bower/src/push.rs:93`),
  with `SitePush` and `ReleasePush` as parts of it, and `execute`
  (`bower/src/push.rs:394`) behind `--execute`.
- **Drift as a value.** `SiteDrift` and `site_drift`
  (`bower/src/status.rs:273`, `:292`), reported by `StatusReport`
  (`bower/src/status.rs:336`).
- **A generated lock under review.** `bower.lock`.
- **git's object hashing.** `gix` is already linked; a blob id is a
  collision-resistant name for a file's bytes at no new dependency.

### The lesson to carry

`GitHubForge` is untested, and that has cost two real defects (BACKLOG
§ Known gaps). The forge design answers it with Forgejo, later. A media host
can answer it on day one: a store that is a directory is real, local, and
exercises every line.

### What this EPIC does not do

- It does **not** generate, transcode or inspect media.
- It does **not** move the site. With media off it, `gh-pages` is fine.
  Where a site lives is EPIC-28's question.
- It does **not** gate anything. It builds the seam and leaves it open.
- It does **not** delete from a store.

---

## Status

| Component | Status |
|---|---|
| `MediaHost` trait, `FakeMediaHost`, `DirHost` | **Planned** |
| Keys: `<book>/<blob-id>.<ext>`, via gix | **Planned** |
| `media.lock`: writer, parser, drift | **Planned** |
| `[media]` config: `host`, `remote`, `base` | **Planned** |
| Render: `base` + key in the page; files stop travelling | **Planned** |
| `PushPlan` gains `MediaPush`; uploads first, in the dry run | **Planned** |
| `status`: `MediaDrift` | **Planned** |
| A network store behind the same trait | **Planned** |
| External marks (`url=`) | **Planned** |
| Access control | **Deferred** (§ Deferred: gating) |

---

## Goals

- **Recordings live in a store**, not in git and not in the site.
- **A clone without the recordings still builds the book.** CI renders the
  site from `media.lock` alone.
- **A push is idempotent and never destructive**: an existing key is
  skipped, a changed file gets a new key, nothing is overwritten.
- **Drift is named** between the sheet, the local files, and the lock.
- **Gating later costs no book change.**
- **The whole path is tested** without a network.

## Scope

1. **Key.** `<book>/<id>.<ext>`: the book's name, the file's git blob id,
   its extension. Immutable, so a store may cache it forever.
2. **`media.lock`.** At the book root, generated, committed. One line per
   bound file: kind, name, id, bytes, key.
3. **`[media]`** in `bower.toml`, a book-level table:
   `host = "dir"` with `path`, or a network host with `remote`; and `base`,
   the public URL prefix the page prepends to a key.
4. **`bower media --lock`** hashes the local files and rewrites the lock.
   `bower push` runs it first.
5. **Render.** With `[media] base` set, a mark renders as `base/key` and the
   file is not a render asset. Without it, EPIC-26's behaviour stands.
6. **Push.** `MediaPush` lists files to upload and files already there.
   Media goes first; the repo, the site and the release follow.
7. **Status.** A file bound but absent everywhere; a local file that differs
   from the lock; a lock line no mark names.
8. **External marks.** `url="https://…"` in place of `file=`: nothing to
   hash or upload, shown in the report as external and unchecked.
9. **Small files stay with the site.** A mark's `poster` and `captions` are
   render assets, always.

---

## Decisions

1. **Content-addressed, by git blob id.** FNV (`bower/src/publish.rs:1073`)
   is a change detector and is 64 bits wide; it must not name a public
   object. gix already computes the id git would give the file. No new
   dependency, and an author can check a key with `git hash-object`.
2. **Never overwrite, never delete.** A re-record is a new key. The old one
   stays, so an older edition's page still plays what it shipped with
   (EPIC-16). Pushed tags are already never pruned; the debt doc records the
   cost. `bower media prune` is a later, explicit command.
3. **The lock is committed.** It is what lets CI, and a contributor without
   the audio, render a site that plays. It is also what makes "this file
   changed since it was pushed" a local question.
4. **`base` is the only place a URL is formed.** The page never holds a
   store's address. Changing stores, adding a CDN, or putting a signing
   endpoint in front is one key in `bower.toml`.
5. **Media first.** A site that points at a recording that is not there yet
   is worse than a recording nobody links to. The release goes last for the
   same reason (README § Releases).
6. **`status` stays local.** It compares sheet, files and lock. Whether the
   store has a key is a network question, and the push dry run answers it.
7. **A directory is the first real host.** `DirHost` writes under a path. It
   is the test double that is not a double, and it is also how a book ships
   to a server by `rsync` or a mounted bucket.
8. **The network host shells out, like the forge.** One CLI that speaks to
   object stores, checked by name in `bin/check-dependencies`, with its
   argument lists built by pure, tested functions (the path
   `push_ref_args` took). No HTTP client joins the dependency tree.
9. **Posters and captions are not media-host objects.** A caption track from
   another origin needs cross-origin headers the store may not send. They
   are small and belong with the page.
10. **Book-level, not repo-level.** A recording belongs to the book, not to
    one of the repositories it generates.

---

## Domain map

| Domain concept | Code construct | Status |
|---|---|---|
| The outside world, for git | `Forge` `forge.rs:85` | ✅ pattern to follow |
| The outside world, for files | `MediaHost` | 🔴 new |
| A store that is a directory | `DirHost` | 🔴 new |
| A store in tests | `FakeMediaHost` (after `FakeForge` `forge.rs:286`) | 🔴 new |
| A file's name in a store | `MediaKey` | 🔴 new |
| What the book has pushed | `media.lock`, `MediaLock` | 🔴 new |
| Where and how to publish | `MediaConfig` in `BookConfig` `config.rs:33` | 🔴 new |
| What a push will do | `PushPlan` `push.rs:93` | 🟡 gains `MediaPush` |
| What is out of date | `StatusReport` `status.rs:336` | 🟡 gains `MediaDrift` |
| Key to URL | `MediaConfig::url(&MediaKey)` | 🔴 new |

---

## Design

### The lock

```text
# media.lock — generated; review, don't edit
format 1
audio ch01.m4a        id=5b1f0c… bytes=1841203 key=hello-playbook/5b1f0c….m4a
video cargo-init.mp4  id=a93e77… bytes=9120044 key=hello-playbook/a93e77….mp4
```

### The trait

```rust
pub trait MediaHost {
    /// Is this key already stored?
    fn has(&self, key: &MediaKey) -> Result<bool, HostError>;
    /// Store these bytes under this key. Never called for a key `has` found.
    fn put(&self, key: &MediaKey, from: &Path, content_type: &str)
        -> Result<(), HostError>;
}
```

Two methods. Listing and deleting are left out on purpose (Decision 2).

### Config

```toml
[media]
host = "dir"
path = "/srv/media"                    # host = "dir"
# remote = "r2:imprint-media"          # a network host
base = "https://media.example.org"     # the page plays base/key
```

`base` without `host` is legal: someone else uploads. `host` without `base`
is an error, named.

### Push

`plan_push` reads the lock and asks the host about each key. The dry run
prints, before anything else:

```text
media   hello-playbook → dir:/srv/media
        upload  ch01.m4a        1.8 MB  hello-playbook/5b1f0c….m4a
        there   cargo-init.mp4
```

A mark whose file is neither local nor in the lock refuses the push, by
name. A file in the lock but not local and not on the host refuses it too:
the page would point at nothing.

### Status

```text
media   2 files, 1 changed since locked
        ~ ch01.m4a   (re-recorded; run `bower push` to publish)
        ? intro.m4a  (in media.lock; no mark names it)
```

### Deferred: gating

Wanted later, not now. What it needs, and why none of it is built here:

- **What exists after this EPIC:** every media URL is `base/key`, formed in
  one function, and no media is inside the site.
- **What gating adds:** `base` points at an endpoint that checks who is
  asking and redirects to a short-lived signed URL. The store stops being
  public. The page gains a sign-in.
- **What bower would own:** at most `[media] access = "signed"` and the
  markup for a locked section. Not the endpoint, not accounts, not payment.
  Spec § 13 (`bower-spec.md:606`) rules out storefronts and payment, and
  that stands.
- **What stays open for good:** the text. Only media sits behind `base`.
- **Trigger:** a book that will charge for narration or video.

---

## Work Items

### Phase 0 — Prerequisites

- [ ] **0a.** EPIC-26 merged; `make` green.
- [ ] **0b.** The network CLI chosen (open question 1) and added to
  `bin/check-dependencies`.

### Phase 1 — Keys and the lock

- [ ] **1.** `MediaKey` and the blob id, pinned against `git hash-object`.
- [ ] **2.** `MediaLock` parse / text, round-trip; `bower media --lock`.
- [ ] **3.** `MediaDrift`; the `status` lines.

### Phase 2 — Hosts

- [ ] **4.** `MediaHost`, `FakeMediaHost`, `DirHost`.
- [ ] **5.** `MediaConfig`, its two refusals.
- [ ] **6.** The network host: argument builders tested, the call itself the
  acknowledged last inch.

### Phase 3 — Push and render

- [ ] **7.** `MediaPush` in `PushPlan`; the dry-run lines; media first.
- [ ] **8.** Render through `MediaConfig::url`; files leave the asset list
  and the site fingerprint (the lock replaces them there).
- [ ] **9.** External marks.

### Phase 4 — The sample book and docs

- [ ] **10.** `hello-playbook` served from a store; `gh-pages` checked to
  carry no audio.
- [ ] **11.** `make ship-hello` prints the media plan; `-execute` uploads.
- [ ] **12.** README § Media hosting; spec § 18; `.okf/commands/push.md`.

---

## Test Plan

- `key__is_the_git_blob_id` (against `git hash-object` on a fixture).
- `lock__round_trips`; `lock__a_changed_file_is_drift`;
  `lock__an_unnamed_line_is_reported`.
- `config__host_without_base_is_refused_by_name`.
- `push_plan__an_existing_key_is_not_uploaded`.
- `push_plan__media_precedes_repo_site_and_release`.
- `push_plan__a_mark_with_no_file_anywhere_refuses`.
- `execute__second_push_uploads_nothing` (against `DirHost`, on disk).
- `execute__a_rerecord_adds_a_key_and_keeps_the_old_one`.
- `render__base_and_key_form_the_url`;
  `render__no_media_file_is_a_site_asset_once_base_is_set`.
- `render__a_clone_with_only_the_lock_renders_playing_pages`.
- `render__posters_and_captions_stay_with_the_site`.

## Key Files

| File | Role |
|---|---|
| `bower/src/media_host.rs` | the trait, `DirHost`, `FakeMediaHost`, the network host (new) |
| `bower/src/media.rs` | keys, the lock, `--lock` |
| `bower/src/config.rs` | `[media]` |
| `bower/src/push.rs` | `MediaPush`, ordering |
| `bower/src/status.rs` | `MediaDrift` |
| `bower/src/publish.rs` | media out of the asset list and the fingerprint |
| `books/hello-playbook/media.lock` | the proof |

## Reuse (do NOT recreate)

- `Forge` / `FakeForge` as the shape of a host and its fake
  (`bower/src/forge.rs:85`, `:286`).
- `PushPlan`, the dry run and `--execute` (`bower/src/push.rs:93`, `:394`).
- `push_ref_args`: argument lists as pure functions.
- `SiteDrift` as the shape of a drift value (`bower/src/status.rs:273`).
- gix's object hashing.

## Compatibility

- **Preserves:** a book with no `[media]` table behaves exactly as after
  EPIC-26, including recordings travelling with the site.
- **Adds:** `media.lock`, `[media]`, `MediaPush`, `MediaDrift`,
  `bower media --lock`.
- **Changes:** once `base` is set, every site reports stale once, and the
  site branch drops its recordings on the next push. The site is a single
  orphan commit (`bower/src/forge.rs:133`), so nothing of them remains.

## Dependencies

- **Blocks:** gating; EPIC-28's shared media config for an imprint.
- **Built on:** EPIC-26; EPIC-05 (push); EPIC-04 (status); EPIC-08 (site).
- **Related:** `DESIGN_Forges.md`: a self-hosted forge and a self-hosted
  store are the same wish. EPIC-16 (editions): keys that never move are
  what a frozen edition needs.

## Risks and open questions

| # | Question |
|---|---|
| 1 | **Which network CLI?** One tool that speaks to many object stores keeps bower to a single code path; a store's own CLI is one fewer thing to install for an author already using it. The lean is the first. |
| 2 | **Is a forge release a media host?** `publish_release` (`bower/src/forge.rs:254`) already uploads files, and it would cost no new account. Whether release downloads stream and seek well enough is unmeasured. A spike, before Phase 2. |
| 3 | **The book's name is the key prefix.** The push gate already identifies a book by directory basename, and the debt doc calls that its weak joint. Two books with one name would share a prefix. Harmless while keys are content-addressed; still worth a `[book] name`. |
| 4 | **What does a store cost to leave?** Keys are stable, so moving is a copy and one `base` edit. Old editions' pages hold the old `base`; do they redirect? |
| 5 | **Large files.** A feature-length video is gigabytes. Is a resumable upload this EPIC's, or does `url=` (an external host that also transcodes) cover it? |
| 6 | **Does `bower push` hash on every run?** Hashing an audiobook takes seconds; hashing video takes longer. Skip a file whose size and mtime match the lock, as git does? |

## Verification

```bash
make
cargo run -p bower -- --book books/hello-playbook media --lock
git diff --stat books/hello-playbook/media.lock
make ship-hello            # dry run: media first, then the 30-step repo
make ship-hello-execute    # twice; the second uploads nothing
```

Exit criteria:

1. The published `hello-playbook` plays chapter 1 from a store, and its site
   branch contains no audio file.
2. A second push uploads nothing. A re-record uploads one file under a new
   key and leaves the old key in place.
3. A fresh clone with no `media/files/` renders a site whose buttons play.
4. `bower status` names a file re-recorded since it was locked.
5. Every claim above is covered by a test that runs with no network.

---

*Grounded against `ImperialBower/bower` @ `e9c744d`, 10 November 2026.
Drafted from a conversation of the same day; see EPIC-26's footer for what
was decided there.*
