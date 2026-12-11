# Release Finanzas 0.10.0
Target: `Leoglez10/finanzas` · GitHub Releases via `main` and existing release workflow.
Scope: version bump and validation, without changing release infrastructure or the local app.

## Specs
- S1 — “lanza nueva version”

## Tasks
- T1 — S1 · inline + independent risk review · verified · Bump the workspace to 0.10.0 and validate local checks.
- T2 — S1 · inline · in progress · Push the reviewed version bump to main through the authorized GitHub CLI session and follow the Release run.
- T3 — S1 · inline · pending · Verify the published release and updater manifest for macOS Apple Silicon.

## Log
- L1 — “lanza nueva version”
- L2 — Preflight: local and GitHub main point to `c70ebb1`; `v0.9.1` is the latest published release and `v0.10.0` has no tag. The installed original is arm64 and the Mac supports arm64. Release workflow publishes a new workspace version and creates the signed updater metadata. No local signing key will be read or installation data accessed.
- L3 — Frontend job-46 passed 63 tests, type checking, and production build. Independent review verified workspace/lockfile resolution at 0.10.0 and release wiring. The workflow may succeed with only a non-macOS signature; verify the `darwin-aarch64` update manifest entry, archive, and signature explicitly after publication.
- L4 — Job-45 Rust tests passed before Clippy rejected `Posted` because its movement variant was 232 bytes versus the external variant's 8 bytes. Box only the `EntryRow` within the private variant; unbox for the existing public return path, preserving serialized output and transactional behavior. Reran the same checks after this correction: job-47 passed all 181 Rust tests, all-target Clippy with `-D warnings`, and `git diff --check`. Independent recheck confirmed the correction preserves public results and transaction ordering.
