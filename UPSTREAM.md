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
| `topic/popular-codegen` | Vendor `popular.yml`; `linguist-codegen` emits it as `POPULAR` (language IDs) | `is_popular(&str) -> bool`, `popular_languages() -> Vec<DetectedLanguage>` | Merged upstream ([#41](https://github.com/drshade/linguist/pull/41), `756805b`); `main` merged it on 2026-12-15. Delete the branch. |
| `topic/documentation-codegen` | Vendor `documentation.yml`; `linguist-codegen` emits it as `DOCUMENTATION` | `is_documentation(path) -> Result<bool>`, `definitions::DOCUMENTATION` | PR open [#42](https://github.com/drshade/linguist/pull/42) |
| `topic/gitattributes-codegen` | `linguist-*` overrides from `.gitattributes`, matched by `gix-attributes` and checked against `git check-attr` | `GitAttributes::{new, parse, add, for_path}`, `LinguistAttributes` | PR open [#44](https://github.com/drshade/linguist/pull/44) |
| `topic/generated-codegen` | Port of upstream's `generated.rb`, in `src/generated_code.rs` (`src/generated.rs` is codegen output) | `is_generated(path, Option<&str>) -> Result<bool>` | PR open [#43](https://github.com/drshade/linguist/pull/43) |

The four `-codegen` branches are the topics ported onto upstream's generated tables (`popular`
and `documentation` also add their file to `merge-sync`'s allowlist in `ci.yml`). They replace
`topic/popular`, `topic/documentation`, `topic/gitattributes` and `topic/generated`, which still
hold the pre-port versions and are to be deleted: the session proxy refused the force-push and
the deletions, so new names were used instead. Delete `topic/gitattributes` first: it still
carries the `wildmatch.c` translation (see the provenance rule below).

Superseded upstream, pull requests closed, to be deleted: `topic/cold-start` (#33, replaced by
`linguist-codegen` and `src/generated.rs`) and `topic/yaml-norway` (#29, replaced by
`serde-saphyr` at build time only).

Merged upstream, to be deleted: `topic/binary` ([#31](https://github.com/drshade/linguist/pull/31)),
`topic/extension-case` ([#30](https://github.com/drshade/linguist/pull/30)) and `topic/shebang`
(offered as [#32](https://github.com/drshade/linguist/pull/32); its commits are in upstream
`main`, with UTF-8 handling added upstream in #34). `main` took them in the upstream merge of
2026-12-15.

Status is one of: **unproposed**; **PR open #n** (a pull request on drshade/linguist);
**merged upstream** (in upstream `main`; remove the row once `main` has merged that upstream
commit and the branch is deleted); **superseded upstream: how** (upstream solved it another
way; its code leaves `main` in the upstream merge, and the branch is deleted once the human has
closed its pull request); **rejected: why** (then decide: keep it as a fork-only topic, or drop
it). Update this table in the same commit that changes a topic's state.

### Rules for a topic

- One change per branch, with tests for each detection method it touches
  ([CONTRIBUTING.md](CONTRIBUTING.md)). Start from upstream: `git switch -c topic/NAME upstream/main`.
- Keep it opened-as-is mergeable upstream: upstream crate names (`linguist`, `linguist-cli`,
  `linguist-codegen`), no version bumps, no fork documentation, MSRV from `rust-version`.
- Run CI's checks before pushing (after `bash tests/pull-samples.sh` once per checkout):
  `cargo fmt --all --check`; `cargo run --locked -p linguist-codegen` then
  `git diff --exit-code -- src/generated.rs`; `cargo clippy --locked --workspace --all-targets -- -D warnings`;
  `cargo test --workspace --locked`; and `cargo +1.89 check --workspace --all-targets --locked`.
- The library reads no YAML at run time. A vendored data file reaches the library as a table
  that `linguist-codegen` writes into `src/generated.rs` (as `POPULAR` and `DOCUMENTATION` do);
  commit the regenerated file with the change.
- Never hand-edit vendored files. To vendor another upstream file, add it to
  `definitions/pull-new.sh` and run `bash definitions/pull-new.sh "$(cat definitions/UPSTREAM_COMMIT)"`,
  which fetches it from the pinned commit and leaves the existing files unchanged.
- New code goes in its own module (`src/<topic>.rs`) and is re-exported from `src/lib.rs`, so
  topics touch as few shared lines as possible.
- Port behaviour only from sources whose licence allows it under MIT, such as github-linguist's
  Ruby code (MIT). Never translate code from, or copy tests out of, git or any other GPL
  project. Use a permissively licensed crate instead, or write tests against the real tool's
  behaviour, as `tests/gitattributes_git.rs` does with `git check-attr`. Say where ported code
  came from in its doc comment. 0.1.0 and 0.1.1 were yanked because `GitAttributes` translated
  git's `wildmatch.c` and carried cases from `t/t3070-wildmatch.sh`.

### Keeping topics current

When upstream `main` moves, rebase each open topic and force-push it with a lease (never
`main`). Where force-pushes are refused (as from agent sessions), merge upstream `main` into
the topic instead and push normally; the pull request updates the same way:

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
| `src/lib.rs` (`mod` and `pub use` lines, the crate doc list), `README.md` (feature list, sections before "Command-line tool") | Every topic adds lines at the same places | Keep both sides, then `cargo fmt --all` sorts the `mod` and `pub use` lines. In `README.md` the shared closing ` ``` ` sits outside the conflict: restore it between the two sections. |
| `linguist-codegen/src/main.rs`, `src/generated.rs`, `src/definitions.rs`, `definitions/pull-new.sh`, `MAINTAINING.md`, `AGENTS.md` | `popular` and `documentation` each read one more YAML file, emit one more table and add one `curl` line | Keep both sides of `main.rs`, `definitions.rs` and `pull-new.sh`; take either `src/generated.rs` and rerun `cargo run --locked -p linguist-codegen` (never hand-merge it). |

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
| `src/generated.rs` | Rerun `cargo run --locked -p linguist-codegen` once the other conflicts are resolved; never hand-merge it. |
| `Cargo.toml` | Keep ours in `[package]`: `name`, `version` (the fork's own line, not `version.workspace`), `description`, `repository`, `readme`, and `[lib]`. Take upstream's workspace and dependency changes, and ignore upstream's version bumps. |
| `linguist-cli/Cargo.toml` | Keep `publish = false` and the dependency `linguist = { path = "..", package = "seikika-linguist" }`: the fork publishes only `seikika-linguist`. |
| `Cargo.lock` | Take either side, then `cargo update --workspace` to rewrite it for `seikika-linguist`. |
| `.github/workflows/sync-upstream.yml` (modify/delete) | Keep it deleted: `upstream-drift.yml` replaces it in the fork. |
| `.github/workflows/ci.yml` | Take upstream's `test` and `msrv` jobs, with the MSRV read from `seikika-linguist`. Leave out the untagged-version step and the `release`, `dependabot`, `merge-dependabot` and `merge-sync` jobs: the fork releases only through Auto-release, and takes its dependencies from upstream. |
| `.github/workflows/release.yml`, `auto-release.yml` | Keep ours. crates.io trusts `release.yml` by name for trusted publishing; upstream calls its release from `ci.yml` with a token secret instead. Take upstream's test commands where they changed (`cargo test --workspace --locked`). |
| A file a merged topic also changed | If upstream merged that topic, take upstream's version (`--theirs`); otherwise resolve as for a topic merge. |
| A topic's own files, when upstream changed what the topic is built on | Port the topic onto upstream `main` first (rebase it and adapt it), merge upstream with the topic's files removed, then merge the ported topic, so every commit builds. The 2026-12-15 sync did this when upstream moved to generated tables. |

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

Upstream retired `linguist-types` in 0.2.0, so the fork no longer depends on it. That release
also changed the public API (`definitions::LANGUAGES` is a slice of `Language` with `&'static str`
fields, and the CLI moved to `linguist-cli`), so the next `seikika-linguist` built on it is a
minor bump, `0.2.0`, and Seikika's adapter needs updating to use it.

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
