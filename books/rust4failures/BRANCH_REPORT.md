## abstecker/rust4failures

_branch report as of 2026-10-25T15:39:32.44274Z_

| ref | kind | sha | check | verify |
| --- | --- | --- | --- | --- |
| gh-pages | branch | 318d2e90a28f0f69535155e353a8779ba59f4201 | SKIP (site branch) | SKIP (site branch) |
| main | branch | f648f6c612059a38d933cad27f21227fb4c8a1a2 | PASS | PASS |
| ch01-local_development-end | tag | f8fe89bd9bdf717d2fdee68cd6a9f40da4f6619d | PASS | PASS |
| ch01-rank-end | tag | db6778aeda2038ea195697224b16407fc394ea90 | PASS | PASS |
| ch01-worlds_simplest_kata-end | tag | 229946a096b919ebb4f1b0998cec190bdfdbde16 | FAIL | - |
| ch02-cicd-end | tag | f648f6c612059a38d933cad27f21227fb4c8a1a2 | PASS | PASS |
| ch02-init-end | tag | 528c1d06d28139057f6daf147d397329885135ea | PASS | PASS |
| ch03-rank-end | tag | e9c771fe3dea019229b09899f10f69b8759a46d3 | PASS | PASS |
| step-001-cargo-init | tag | 2a0d14ba99dea8228ab5a63c8dfa1d99a490a6c5 | PASS | PASS |
| step-001-cargo-new | tag | 528c1d06d28139057f6daf147d397329885135ea | PASS | PASS |
| step-001-crate | tag | af577c56fff7be415b47941e34a03789c445b312 | PASS | PASS |
| step-001-kata | tag | f71bfbb6ea444033f4b6b2831169a3d237f5d4a3 | FAIL | - |
| step-002-clippy-pendantic | tag | f8fe89bd9bdf717d2fdee68cd6a9f40da4f6619d | PASS | PASS |
| step-002-kata-compiles | tag | e93892fc6f75833dd59e824fbde10a24ca3aa829 | PASS | FAIL |
| step-002-rank-enum | tag | 5e007e1b8c3af8dcd34ba6940b14166c2e1ea7fb | PASS | PASS |
| step-003-clear-the-kata | tag | 10f4454d564ac90b3269716e00f4b6212ff374cf | PASS | PASS |
| step-003-from-char-broken | tag | 1c264525c21270119d92ad297a25f128687f5bc8 | FAIL | - |
| step-003-kata | tag | fdb598297f3ab246d4b63890413ac6e013a4963d | PASS | PASS |
| step-004-clear-the-kata | tag | ea2d9730b7bd5b7244ae0a691003097a16e12971 | PASS | PASS |
| step-004-from-char | tag | ccf92badf6e12ce44f34ffcf2897d5e3c9b67c08 | PASS | PASS |
| step-004-rank-enum | tag | 83b3ff648a1d2a64bad126c5e5569d433671e82c | PASS | PASS |
| step-005-from-char-broken | tag | 8a6ca205b18a1c8abc98c4433166ec3d1e77abe7 | FAIL | - |
| step-005-from-char-tested | tag | 4f88564e54362c8b9818185002178e20b6d872a3 | PASS | PASS |
| step-005-rank-enum | tag | b24d500c33d36053a27b5249f331ea9b3f1686a5 | PASS | PASS |
| step-006-from-char | tag | 33063d5bfb52e242a6860edd2f61af27fe276872 | PASS | PASS |
| step-006-from-char-broken | tag | e0fb2e55709e5baa67482e63a6a994ea3ad57916 | FAIL | - |
| step-007-from-char | tag | 9e4b4c7a7d5e74640a0c2bb0c5ea8f71e36d9305 | PASS | PASS |
| step-007-from-char-tested | tag | e9c771fe3dea019229b09899f10f69b8759a46d3 | PASS | PASS |
| step-008-from-char-tested | tag | 489f2b942a82f751a72845fa2921451274f6acad | PASS | PASS |
| step-008-kata | tag | f648f6c612059a38d933cad27f21227fb4c8a1a2 | PASS | PASS |
| v0.1.0 | tag | aa4d1981386b1af296f788be34aa5d3223962560 | PASS | PASS |
| v0.1.1 | tag | ddbef2abea486d3f0577a27d2cd5f1058e6a0f96 | PASS | PASS |
| v0.1.2 | tag | ce0d0ca48cc230dc1da1c8cd34662c5773f89114 | PASS | PASS |
| v0.1.3 | tag | 489f2b942a82f751a72845fa2921451274f6acad | PASS | PASS |
| v0.1.4 | tag | acc5a4b5f72d648e63da92ebf09bef8fe5d45096 | PASS | PASS |

### tag ch01-worlds_simplest_kata-end — failure output

```text
error: failed to parse manifest at `/private/var/folders/yc/zz4hyvrx0rzc5tdpkjgrkmy00000gn/T/18e1cff3b4ef47d8-57292-0/rust4failures/tree-004/Cargo.toml`

Caused by:
  rust-version 1.72.1 is incompatible with the version (1.85.0) required by the specified edition (2024)
```

### tag step-001-kata — failure output

```text
21 |         &Hello::hello("wirld!".to_string())
   |         +

For more information about this error, try `rustc --explain E0308`.
error: could not compile `rust4failures` (lib) due to 1 previous error
… and 11 more line(s)
```

### tag step-002-kata-compiles — failure output

```text
    tests::hello_world

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--lib`
… and 29 more line(s)
```

### tag step-003-from-char-broken — failure output

```text
41 ~             _ => todo!(),
   |

For more information about this error, try `rustc --explain E0004`.
error: could not compile `rust4failures` (lib) due to 1 previous error
… and 11 more line(s)
```

### tag step-005-from-char-broken — failure output

```text
41 ~             _ => todo!(),
   |

For more information about this error, try `rustc --explain E0004`.
error: could not compile `rust4failures` (lib) due to 1 previous error
… and 11 more line(s)
```

### tag step-006-from-char-broken — failure output

```text
41 ~             _ => todo!(),
   |

For more information about this error, try `rustc --explain E0004`.
error: could not compile `rust4failures` (lib) due to 1 previous error
… and 11 more line(s)
```
