# PLAN — restx

Audit run on 2027-01-02 against the repository at that date.

## State

| Check | Result |
|---|---|
| Version | 0.1.0 |
| Licence | MIT |
| CI (cargo check + cargo test) | passing |
| Unit tests | 4 |
| Source | 7 files, 768 lines |
| README card, badges, support block | yes |

## Fixes

- Drop the local `file:///G:/...` provenance links in the docs (2 of them). They point at a folder that only exists on the build machine.
- 2 `.unwrap()` calls in the source, 2 of them in `src/core/curl.rs`. Replace with handled errors so a bad file or a missing API cannot panic the app.
- No CHANGELOG.md yet.

## Improvements

- Add a real window screenshot beside the drawn README card.
- Publish a release binary from CI as a workflow artifact.
- Keep `SPEC.md` and the README in step when a feature changes.

## Release

- Tag `v0.1.0` with the notes from this audit.
