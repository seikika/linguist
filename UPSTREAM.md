# Keeping the fork current

This repository is [Seikika](https://github.com/seikika/seikika)'s fork of
[drshade/linguist](https://github.com/drshade/linguist), published as the crate
`seikika-linguist`. It exists only to ship changes Seikika needs before upstream has them.
Every change is offered upstream; the goal is **zero divergent topics**, after which
`seikika-linguist` is deprecated in favour of upstream's `linguist` crate.

This file is about the box (carrying, syncing and releasing the fork), not about detection.
It is written for agents and people alike.

## Summary

| Thing | Rule |
|---|---|
| `main` | upstream `main` + one packaging commit + `--no-ff` merges of topic branches. Published; never rebased or force-pushed. |
| `topic/<name>` | One focused change, based on upstream `main`, written as an upstream pull request. Rebased and force-pushed (`--force-with-lease`) as upstream moves. |
| Definitions | Come from upstream's weekly sync, by merging upstream `main`. Never synced in the fork alone (exception below). |
| Crate | Package `seikika-linguist`, library name `linguist`, own semver line from `0.1.0`. |
| Release | Version bump on `main` → CI → Auto-release tags and dispatches Release, which publishes `seikika-linguist` through crates.io trusted publishing. Automatic only while the `AUTO_RELEASE` variable is `true`; otherwise a person dispatches Auto-release on `main`. Human go-ahead required. |
| Upstream pull requests | Opened by the human, never by an agent. |

## Remotes

| Remote | URL | Use |
|---|---|---|
| `origin` | `https://github.com/seikika/linguist` | The fork: `main` and `topic/*`. Push here. |
| `upstream` | `https://github.com/drshade/linguist` | The crate we follow. Fetch only; pull requests go here. |
| (none) | `https://github.com/github-linguist/linguist` | Source of the vendored data and samples, read by `definitions/pull-new.sh` and `tests/pull-samples.sh` at the commit in `definitions/UPSTREAM_COMMIT`. Never pushed. |

```bash
git remote add upstream https://github.com/drshade/linguist.git
git fetch upstream
git -c push.negotiate=true push origin BRANCH   # push.negotiate helps on shallow clones
```

## Topic branches

| Branch | Change | Public API | Status |
|---|---|---|---|
| `topic/binary` | Binary detection by git's rule (NUL in the first 8000 bytes) | `is_binary(&[u8]) -> bool` | PR open [#31](https://github.com/drshade/linguist/pull/31) |
| `topic/popular` | Vendor `popular.yml` | `is_popular(&str) -> bool`, `popular_languages() -> Vec<DetectedLanguage>` | unproposed |
| `topic/documentation` | Vendor `documentation.yml` | `is_documentation(path) -> Result<bool>` | unproposed |
| `topic/shebang` | Shebang strategy, run between filename and extension in `detect_language` | `detect_language_by_shebang(&str)`, `shebang_interpreter(&str) -> Option<String>` | PR open [#32](https://github.com/drshade/linguist/pull/32) |
| `topic/gitattributes` | `linguist-*` overrides from `.gitattributes` with git's pattern rules | `GitAttributes::{new, parse, add, for_path}`, `LinguistAttributes` | unproposed |
| `topic/generated` | Port of upstream's `generated.rb` | `is_generated(path, Option<&str>) -> Result<bool>` | unproposed |
| `topic/cold-start` | Definitions compiled to static tables; lazy, literal-guarded regexes | none (internal) | PR open [#33](https://github.com/drshade/linguist/pull/33) |
| `topic/extension-case` | Extensions and heuristics match whatever their case, as upstream's `find_by_extension` and `Heuristics#matches?` do | none (behaviour: `file.RS` is Rust) | PR open [#30](https://github.com/drshade/linguist/pull/30) |
| `topic/yaml-norway` | Parse the definitions with `serde_norway`: `serde_yaml_ng`'s `unsafe-libyaml` is unmaintained (RUSTSEC-2024-0449) | none (dependency) | PR open [#29](https://github.com/drshade/linguist/pull/29) |

Status is one of: **unproposed**; **PR open #n** (a pull request on drshade/linguist);
**merged upstream** (in upstream `main`; remove the row once `main` has merged that upstream
commit and the branch is deleted); **rejected: why** (then decide: keep it as a fork-only
topic, or drop it). Update this table in the same commit that changes a topic's state.

### Rules for a topic

- One change per branch, with tests for each detection method it touches
  ([CONTRIBUTING.md](CONTRIBUTING.md)). Start from upstream: `git switch -c topic/NAME upstream/main`.
- Keep it opened-as-is mergeable upstream: upstream crate names (`linguist`, `linguist-types`),
  no version bumps, no fork documentation, MSRV from `rust-version`.
- Run the checks before pushing (after `bash tests/pull-samples.sh` once per checkout):
  `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo clippy --all-targets --features cli -- -D warnings`, `cargo test`,
  `cargo test --features cli`, and `cargo +1.88 check --all-targets --features cli`.
- Never hand-edit vendored files. To vendor another upstream file, add it to
  `definitions/pull-new.sh` and run `bash definitions/pull-new.sh "$(cat definitions/UPSTREAM_COMMIT)"`,
  which fetches it from the pinned commit and leaves the existing files unchanged.
- New code goes in its own module (`src/<topic>.rs`) and is re-exported from `src/lib.rs`, so
  topics touch as few shared lines as possible.

### Keeping topics current

When upstream `main` moves, rebase each open topic and force-push it with a lease (never
`main`):

```bash
git fetch upstream
git switch topic/NAME
git rebase upstream/main
# run the checks
git -c push.negotiate=true push --force-with-lease origin topic/NAME
```

A rebased topic that `main` already merged does not need merging again unless the rebase
changed its content; if it did, merge it again (`git merge --no-ff topic/NAME`) and resolve
any conflict in favour of the topic's new version.

### Merging a topic into main

```bash
git switch main
git merge --no-ff topic/NAME
# resolve conflicts (below), then the checks, then:
git -c push.negotiate=true push origin main
```

Known interactions between topics, resolved in the merge commit:

| Files | What happens | Resolution |
|---|---|---|
| `src/lib.rs` (`mod` and `pub use` lines, the crate doc list), `README.md` (feature list, sections before "Command-line tool") | Every topic adds lines at the same places | Keep both sides. In `README.md` the shared closing ` ``` ` sits outside the conflict: restore it between the two sections. |
| `definitions/pull-new.sh`, `MAINTAINING.md`, `AGENTS.md`, `README.md` acknowledgements | `popular` and `documentation` make the same edit and add one file each | Keep both `curl` lines |
| `topic/cold-start` with `shebang`, `popular`, `gitattributes` | `cold-start` replaces the runtime `HashMap` indexes with static tables; the others were written against the old indexes | Use the static lookups so they don't build `definitions::LANGUAGES`: `popular` uses `definitions::language_index`, `gitattributes` uses `indexed::language_by_alias`, and `shebang`'s interpreter index moves into `build.rs` as `LANGUAGES_BY_INTERPRETER` (`indexed::languages_by_interpreter`, checked in `tests/static_tables.rs`). `main` merges `cold-start` first, so each later merge commit carries its own adaptation. When `cold-start` merges upstream, rebase those topics onto it so the adaptation moves into the topic. |
| `topic/yaml-norway` with `popular`, `documentation`, `cold-start` | Those topics call `serde_yaml_ng` in code `yaml-norway` doesn't have upstream (`src/popular.rs`, `src/documentation.rs`, `tests/documentation.rs`, the fork's `build.rs`) | Keep `main`'s files and rename every `serde_yaml_ng::` to `serde_norway::`; the dependency lines take `serde_norway = "0.9"` |
| `topic/cold-start` with `extension-case` | `extension-case` lowercases the keys where upstream builds its `HashMap` indexes (`src/indexed.rs`); `cold-start` builds them in `build.rs` | Lowercase the extension and heuristic keys in `build.rs`, and compare extensions case-insensitively in `tests/static_tables.rs` |

## Syncing main from upstream

Merge, never rebase: `main` is published, and merges keep every earlier release reproducible.

```bash
git fetch upstream
git switch main
git merge --no-ff upstream/main
```

Then resolve conflicts:

| Conflict | Resolution |
|---|---|
| `definitions/*.yml`, `definitions/UPSTREAM_COMMIT` | Take upstream's (`git checkout --theirs`). Never hand-merge vendored data. |
| `Cargo.toml` `name`, `version`, `description`, `repository`, `[lib]` | Keep ours. Take upstream's dependency changes. Upstream's sync pull requests bump upstream's own version; ignore that bump. |
| `Cargo.lock` | Take either side, then `cargo update --workspace` to rewrite it for `seikika-linguist`. |
| `.github/workflows/sync-upstream.yml` (modify/delete) | Keep it deleted: `upstream-drift.yml` replaces it in the fork. |
| `.github/workflows/*release*.yml`, `ci.yml` | Take upstream's change, then keep the package name `seikika-linguist`. |
| A file a merged topic also changed | If upstream merged that topic, take upstream's version (`--theirs`); otherwise resolve as for a topic merge. |

Afterwards run `bash tests/pull-samples.sh` (upstream may have moved `UPSTREAM_COMMIT`) and
every check, then push `main`. The weekly **Upstream drift** workflow fails while upstream
`main` has commits that `main` hasn't merged.

### Definitions

Definitions reach the fork only through upstream: upstream's sync workflow opens a weekly pull
request on drshade/linguist, and its definitions arrive when we merge upstream `main`. Don't
run `definitions/pull-new.sh` without an argument in the fork; the fork deleted upstream's
sync workflow for that reason.

The exception is upstream stalling (no definitions sync merged upstream for several weeks while
Seikika needs newer data). Then sync on `main` in one commit (`bash definitions/pull-new.sh`,
`bash tests/pull-samples.sh`, the checks), say so in this file, and when upstream resumes take
its definitions in the next merge.

## Releasing seikika-linguist

Only with the human's explicit go-ahead; agents prepare the commit and say it's ready.

1. On `main`, bump `version` in `Cargo.toml`. `seikika-linguist` has its own semver line,
   independent of upstream's: before 1.0, a new public API or behaviour change is a minor bump
   (`0.1.x` → `0.2.0`), a definitions sync or fix a patch bump.
2. Update the "Upstream base" line in [README.md](README.md) to the upstream commit `main` last
   merged and the definitions commit in `definitions/UPSTREAM_COMMIT`.
3. `cargo update --workspace`, run the checks and `cargo publish --dry-run -p seikika-linguist`,
   commit, push `main`.
4. **Auto-release** tags `vX.Y.Z` and dispatches **Release**, which tests and runs
   `cargo publish -p seikika-linguist`. It runs by itself when CI passes on `main` only while
   the repository variable `AUTO_RELEASE` is `true`; otherwise the release decision is a person
   dispatching Auto-release on `main` (Actions tab, or
   `gh workflow run auto-release.yml --repo seikika/linguist --ref main`). Release skips the
   upload when crates.io already has the version, and still creates the GitHub Release.

   Release publishes through crates.io **trusted publishing**: crates.io trusts
   `seikika/linguist`'s `release.yml` (configured on 2026-12-09, no environment), and
   `rust-lang/crates-io-auth-action` trades the job's OIDC token for a publish token that
   expires within the hour. There is no `CARGO_REGISTRY_TOKEN` secret. Renaming `release.yml`
   or moving the repository breaks publishing until the trusted publisher is updated on
   crates.io (the crate's Settings, or `/api/v1/trusted_publishing/github_configs`).

`0.1.0` was published by hand from `ef6d163` on 2026-12-09, with the owner's go-ahead, so that
Seikika could depend on it before the secret existed. Tag `v0.1.0` is on the commit that
recorded this, whose crate sources are the same as `ef6d163`'s, so Release runs the workflow
that skips the upload.

`0.1.1` (extension case, `topic/extension-case`; `serde_norway`, `topic/yaml-norway`): b8a1fe7
bumped the version, and the `yaml-norway` merge joined it before any upload. The token used for
`0.1.0` was refused for a new version (403: it lacks the publish-update scope), so on the
owner's go-ahead the fork moved to trusted publishing and `0.1.1` is released by dispatching
Auto-release on `main`.

The fork depends on the published `linguist-types` crate (`version = "0.1"`); it never
publishes `linguist-types`. If a topic must change `linguist-types`, the packaging commit
renames it to `seikika-linguist-types` first.

## Does the fork still need to exist?

Check after every upstream sync:

```bash
git fetch upstream
git log --oneline --no-merges upstream/main..main   # the packaging commit plus unmerged topic commits
```

- Each topic merged upstream: remove its row from the table, delete the branch
  (`git push origin --delete topic/NAME`), and keep `main`'s history as is.
- When the table is empty and Seikika's needs are all upstream: switch Seikika to `linguist`,
  release a final `seikika-linguist` whose README says to use `linguist` instead, then archive
  this repository.

## Who may do what

| Action | Agent | Human |
|---|---|---|
| Edit, test, commit on topic branches and `main` | when the user asks | yes |
| Push `topic/*`, force-push `topic/*` with `--force-with-lease` | when the user asks | yes |
| Push `main` (merges, packaging, syncs) | when the user asks; never force | yes |
| Open or update pull requests on drshade/linguist | no | yes |
| Bump the version, tag, publish to crates.io | prepare only | yes |
