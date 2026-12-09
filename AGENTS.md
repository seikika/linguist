# Agent notes for linguist

Rust library (+ optional CLI) for programming language detection, vendoring
definitions from upstream [github-linguist](https://github.com/github-linguist/linguist).
Process docs (syncing, releasing) live in [MAINTAINING.md](MAINTAINING.md).

**This is Seikika's fork** (`seikika-linguist`) of
[drshade/linguist](https://github.com/drshade/linguist). Read [UPSTREAM.md](UPSTREAM.md)
before any change: every change is a `topic/<name>` branch based on upstream `main` and
written as an upstream pull request; `main` only merges upstream, the packaging commit and
those topics. UPSTREAM.md overrides MAINTAINING.md where they differ (syncing, releasing,
branch protection).

**Contributing a change?** Read [CONTRIBUTING.md](CONTRIBUTING.md) first —
it determines whether your change even belongs in this repo.

## Building and testing

```bash
bash tests/pull-samples.sh   # REQUIRED once per clone, before cargo test
cargo test                   # library
cargo test --features cli    # library + binary
```

- **The samples suite silently self-skips if `tests/samples/` is missing**
  (it's gitignored). A green `cargo test` on a fresh clone proves nothing
  until you have run `tests/pull-samples.sh` — it fetches the fixtures
  matching the commit pinned in `definitions/UPSTREAM_COMMIT`.
- The binary is feature-gated: `cargo run --features cli -- <files>`.
  Plain `cargo build`/`cargo run` covers the library only.
- CI enforces `cargo fmt --check` and `cargo clippy -D warnings` in both
  feature configurations, plus a build on the MSRV declared as
  `rust-version` in Cargo.toml. Don't use syntax newer than that toolchain.

## Vendored files — do not hand-edit

`definitions/*.yml` (`languages.yml`, `heuristics.yml`, `vendor.yml` and the
other data files) and `UPSTREAM_COMMIT` are verbatim snapshots of a single upstream commit,
refreshed by `definitions/pull-new.sh` (run weekly by the sync workflow).
Hand edits will be silently overwritten by the next sync.

- A heuristic regex `fancy-regex` can't compile is fixed upstream, never
  patched locally (see MAINTAINING.md).
- Definitions and samples must come from the same upstream commit — always
  re-run `tests/pull-samples.sh` after `pull-new.sh`.

## Mutation responsibility (in this fork)

Agents are welcome to write and maintain code here: edit files, run tests,
refactor, prepare everything. In this fork, when the user asks, agents may
also:

- commit, create topic branches, and push `topic/*` branches (force-pushing
  a topic branch only with `--force-with-lease`, after a rebase);
- merge topic branches and upstream `main` into `main` and push `main`
  (never force-push or rebase `main`).

Still the human's, and only with their explicit go-ahead:

- opening, updating or merging pull requests on upstream
  (drshade/linguist) or anywhere else;
- version bumps meant as releases, tags, and publishing (`cargo publish`);
- deleting branches other than topic branches that merged upstream.

Report what you pushed (branches and commit SHAs) and what is ready for the
human to propose or release. See [UPSTREAM.md](UPSTREAM.md#who-may-do-what).

## Workspace and releases

In this fork the root package is `seikika-linguist` (library name `linguist`)
with its own version line; releasing it is described in
[UPSTREAM.md](UPSTREAM.md#releasing-seikika-linguist), and the fork never
publishes `linguist-types`. Upstream's process, for reference:

Two independently versioned crates: `linguist` (root) and `linguist-types/`.
Merging a version bump to main *is* a release: once CI passes, the
Auto-release workflow tags `vX.Y.Z` and the Release workflow publishes to
crates.io and creates the GitHub Release. The weekly sync PR already
includes the patch version bump. Never bump versions or tag on your own
initiative — the maintainer decides releases. `main` rejects direct pushes:
every change, the maintainer's included, lands through a PR. See
MAINTAINING.md.
