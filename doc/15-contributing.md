# Contributing

## Rule one: no comments in the code

Everything under `src/` is comment-free. Not because comments are evil, but because comments inside code go stale fast and turn into claims nobody checks.

| Need | Correct place |
|---|---|
| Explain a module | `doc/01-architecture.md` |
| Explain a formula or limit | a type name, a field name, or the docs |
| Record a design decision | the commit message and the docs |
| Mark unfinished work | do not commit; finish it first |
| `TODO` | not allowed on `main` |

Code should be readable from its names. If a section needs a paragraph to explain, that is a sign the name, the types, or the decomposition are not right yet.

Practically:

```rust
let doubled_time = t * 2.0;
```

is preferred to a multiplication followed by a comment restating it.

## Code style

- Run `cargo fmt` before committing; do not argue formatting in review.
- `cargo clippy --release` for signal, not law. Any unfixed warning needs a reason in the commit.
- Function names state behaviour: `fill_missing_parts`, not `fix_parts`.
- Variable names state content: `placement_index`, not `i2`.
- One function, one job. If it needs "and" to describe it, split it.
- New concept, new type — not a bare `f32` passed around.
- No `unwrap()` on user input or I/O. Return `Result` with a message naming what failed.

## Commit structure

One commit, one purpose. Message format:

```text
<area>: <change in the active voice>

<why, when the diff does not make it obvious>
```

Example:

```text
keyframe: store bone angles per key and override the skeleton sampler

Recorded poses only stored pose channels, so captured bone angles never
reached the frame.
```

Areas in use: `core`, `ui`, `ai`, `dub`, `export`, `rig`, `keyframe`, `avatar`, `prop`, `doc`, `test`, `build`.

Never mix formatting with behaviour in one commit — that makes review impossible.

## Before opening a pull request

```bash
cargo fmt
cargo clippy --release
cargo test --release
cargo build --release --bin CA --bin CAH
```

| Check | Passes when |
|---|---|
| Format | `cargo fmt --check` is clean |
| Clippy | no errors; new warnings are explained |
| Tests | every suite passes |
| Build | `CA` and `CAH` are produced |
| Comments | `grep -rn '//' src/` finds no code comments |
| Docs | new behaviour is written down in `doc/` |

Comment check:

```bash
grep -rn '//' src/ || echo "clean"
```

If the output is not "clean" (excluding URL strings inside literals), the PR is not ready.

## Adding a module

1. Create the file under `src/core/` or `src/ui/`.
2. Register it in `src/lib.rs` with `#[path = "core/name.rs"] pub mod name;`.
3. Add a test under `tests/` that touches its public behaviour.
4. Record it in the module table of `doc/01-architecture.md`.

A module missing from the architecture table is considered unfinished.

## Adding an AI tool

1. Add a variant to `enum Action` (`src/core/ai_actions.rs`).
2. Handle it in `apply`, validating before mutating.
3. Register it in `capabilities()` so the model knows it exists.
4. Add a test that drives the tool through the parser, not by calling `apply` directly.
5. Document it in `doc/08-ai-assistant.md`.

A tool missing from the catalogue will never be called by the model, so step 3 is not optional.

## Adding a preset

New presets go into `src/core/preset.rs` (`seed_defaults`) and must have a round-trip test: save, load, compare. A preset that fails round-trip silently rots the moment it is reused.

## Reporting a bug

See the end of [14-troubleshooting.md](14-troubleshooting.md). Four items are mandatory: commit, OS, reproduction steps, raw error text.

## Review

Reviewers check in this order:

1. Does the change do what the commit claims?
2. Is there a test that fails if the change is reverted?
3. Did any comment enter `src/`?
4. Is the single render path still single?
5. Do the docs mention the new behaviour?

If question 2 cannot be answered, the change is not ready — untested behaviour breaks again within months.

## Licensing of contributions

By submitting a pull request you agree that your contribution is licensed MIT, the same as this project. Do not include third-party code without naming its license and placing the text under `licenses/`.
