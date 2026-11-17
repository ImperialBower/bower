# Golden vectors: format contract

> **In plain words.**
>
> - A vector is a JSON file of worked examples.
> - Each case holds an input (a chapter's text, a repo's configuration, a
>   transcript) and what the original bower produced from it.
> - They were made by running the real code, never written by hand.
> - A rebuild passes a vector when, given the same input, it produces the
>   same output.
> - Each epic's Domain map says which vector proves which rule. Its Spec
>   decisions say which cases record a quirk a rebuild may improve on.

Every file under `vectors/` was extracted by a machine from the source repo at
the commit pinned in [`../MANIFEST.md`](../MANIFEST.md), by running the original code. Nobody
wrote a value by hand. There are two dumpers, and both import the original as
a consumer would:

| Dumper (in the source repo) | Writes | Runs |
|---|---|---|
| [`bower/examples/decon_repl.rs`](../../../../bower/examples/decon_repl.rs) | everything except [`page-control/client.json`](page-control/client.json) | `cargo run -p bower --example decon_repl` |
| [`bower/examples/decon_repl_client.mjs`](../../../../bower/examples/decon_repl_client.mjs) | [`page-control/client.json`](page-control/client.json) | `node bower/examples/decon_repl_client.mjs` |

The second dumper runs the original in-page script, unmodified, against a
minimal stand-in page and a stub command module (see [DECON-05](../DECON-05_Page_Control.md), Test Plan).
Running both dumpers again at the same commit reproduces every file byte for
byte. This was checked when the pack was generated, and again on the
16 November 2026 refresh at `b96cad9`. That refresh added the case
`checkout-in-caption` to the Rust dumper's page-control job, and the `links`
field to every [`render.json`](page-control/render.json) case.

## Envelope

```json
{ "epic": "DECON-NN", "behavior": "<slug>", "data": … }
```

## Determinism rules

UTF-8, LF line endings, 2-space indent, trailing newline. The Rust dumper
sorts object keys; the Node dumper keeps them in insertion order. No
timestamps and no machine paths: a scratch directory appears as `<work>`.
Arrays are in domain order (document order, step order, call order). No
vector uses randomness. The client's control ids are random in the original,
so the vector records only that the label names its input.

## Consuming

An implementation passes a vector when computing the described behavior gives
data deep-equal to the file's `data` field. Every case carries its own input
(the chapter text, the repo configuration, the transcript), so no vector needs
the source repo. Field names inside `data` describe the domain and are defined
in the owning epic's Domain map. They do not prescribe your API.

Some cases are marked **informative** in their epic: they record the
original's behavior, including a defect, and a rebuild may differ from them.
The epic's Spec decisions section names each one. Every other case is
normative.

## Files

| File | Epic | Behavior |
|---|---|---|
| [`session-seam/sample-transcripts.json`](session-seam/sample-transcripts.json) | [DECON-01](../DECON-01_Session_Seam.md) | The checked transcripts both sample books ship, as exchanges |
| [`transcript-block/input-marking.json`](transcript-block/input-marking.json) | [DECON-02](../DECON-02_Transcript_Block.md) | Which transcript lines count as input, for a given prompt |
| [`transcript-block/exchanges.json`](transcript-block/exchanges.json) | [DECON-02](../DECON-02_Transcript_Block.md) | A transcript body as exchanges, plus the stdin it feeds and the output it expects |
| [`transcript-block/binding.json`](transcript-block/binding.json) | [DECON-02](../DECON-02_Transcript_Block.md) | Which step a transcript block binds to, or the refusals it gets |
| [`transcript-block/lock.json`](transcript-block/lock.json) | [DECON-02](../DECON-02_Transcript_Block.md) | How the reviewable plan records a transcript |
| [`transcript-verification/judging.json`](transcript-verification/judging.json) | [DECON-03](../DECON-03_Transcript_Verification.md) | Verification verdicts: match, drift, elision, not recorded, cannot run, unjudged, timed out |
| [`module-build/build.json`](module-build/build.json) | [DECON-04](../DECON-04_Module_Build.md) | The published module files per bound step, and the build refusals |
| [`page-control/render.json`](page-control/render.json) | [DECON-05](../DECON-05_Page_Control.md) | A chapter rendered for HTML, epub and PDF |
| [`page-control/client.json`](page-control/client.json) | [DECON-05](../DECON-05_Page_Control.md) | The in-page control after load and after reader submissions |
