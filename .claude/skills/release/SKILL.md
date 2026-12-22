---
name: release
description: "Trigger: lanza nueva version, release, publicar version, bump version. Ship a Finanzas release from the current branch."
license: Apache-2.0
metadata:
  author: "Leoglez10"
  version: "1.0"
---

## Activation Contract

Use when the user asks to release or publish a version of Finanzas.

## Hard Rules

- Release only on the user's request, and respect any condition they attach to it.
- Merging a new `version` to `main` publishes for every user. Never merge with failing checks.
- Never push a `v*` tag, edit `Casks/finanzas.rb` or create the GitHub Release by hand: `release.yml` does it all.
- Never open the real database with an unreleased build. Older versions refuse a newer schema.
- No AI attribution in commits or the PR.

## Decision Gates

| Changes since the last release | Bump |
|---|---|
| Only fixes | patch |
| Any new feature or schema migration | minor |

## Execution Steps

1. `git fetch origin`. Compare with `origin/main`, not local `main`, which is often behind. Merge it into the branch if the branch lacks commits.
2. Run what `rust.yml` runs: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `pnpm check && pnpm test && pnpm build` in `desktop/`.
3. Bump `version` in the root `Cargo.toml` (the only place), run `cargo check --workspace` to refresh `Cargo.lock`, and commit both: `chore(release): bump version to X.Y.Z`.
4. Push the branch. `gh pr create --base main`, title ending in `, release X.Y.Z`.
5. Poll `gh pr checks --json name,bucket` until no bucket is `pending` (`--watch` can end early). `cask` and `publish` show `skipping` on PRs: expected. Fix failures before going on.
6. `gh pr merge --merge --match-head-commit <sha>`.
7. Watch the `Release` run on `main` (about 8 minutes) with `gh run watch <id> --exit-status` in the background.
8. Verify: `gh release view vX.Y.Z --json isDraft,assets` lists `latest.json`, the `.dmg`, `-setup.exe`, `.deb` and `.AppImage`; `origin/main` has `chore(cask): finanzas X.Y.Z`.

If a job fails after the merge, use `gh run rerun <id> --failed`; do not bump again.

## Output Contract

Return the version, release URL, checks observed, anything failed or pending, and that the installed app updates itself from Ajustes › Actualizaciones.

## References

- `.github/workflows/release.yml`, `.github/workflows/rust.yml`
- `README.md`, section Releasing
