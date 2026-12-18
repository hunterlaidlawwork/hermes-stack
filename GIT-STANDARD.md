# Git standard — every Hermes repo

**Scope:** every repo under `github.com/hunterlaidlawwork` that is not an upstream fork.
**Rule:** SOUL #80 — *Git professional standard: Conventional Commit subjects, main always
green (fmt, clippy, test, release gates), semver tags vX.Y.Z matching Cargo.toml with
CHANGELOG + GitHub release notes and artifacts, branch protection on main, repo
description/topics/license set, one repo per stack part.*
**Rule:** SOUL #79 — *Releases everywhere: every repo the maintainer owns ships a release workflow
(tag v\* must match Cargo.toml, build per-target artifacts + SHA256SUMS, notes from
CHANGELOG/RELEASE_NOTES) and a tagged GitHub release with the built artifacts.*

This file is the long form of those two rules. If a repo disagrees with this file, the
repo is wrong.

---

## 1. Repo layout

- **One repo per part.** A part is a deliverable: its own `Cargo.toml` (or `pyproject.toml`),
  `LICENSE`, `CHANGELOG.md`, `RELEASE_NOTES.md`, `README.md`, install script and history.
  No code is copied between parts. A shared library goes in its own repo or in the part
  that owns the job.
- **`hermes-stack` is the umbrella only.** It pins each part as a git submodule in a
  visible folder, mirrors the description in `stack.json` / `stack-part.json`, and runs
  `stack-sync`. It never vendors part code.
- **Default branch is `main`.** `master` is retired; rename it (`git branch -m master main`)
  and push `main` before anything else.
- **Repo name:** lower-kebab matching the crate/binary name where possible.
- **Required files at root:** `README.md`, `LICENSE`, `CHANGELOG.md`,
  `RELEASE_NOTES.md` (or generated notes from `CHANGELOG.md`), `.gitignore`,
  `.github/workflows/ci.yml`, `.github/workflows/audit.yml`,
  `.github/workflows/release.yml`. Stack parts also carry `stack-part.json`.
- **`.gitignore`:** `target/`, build directories, local env/key files, `*.bak`, scratch
  output. Never ignore source, lockfiles or workflow files.

## 2. Branches and commits

- **`main` is the only long-lived branch.** Everything else is short-lived:
  `feat/<slug>`, `fix/<slug>`, `docs/<slug>`, `chore/<slug>`, `refactor/<slug>`,
  `test/<slug>`, `perf/<slug>`. Delete the branch after merge.
- **Conventional Commits, enforced by review:**

  ```text
  <type>(<scope>): <imperative summary, <= 72 chars>

  <optional body: what changed and why, not how>

  <optional footer: BREAKING CHANGE: ... / Refs: #12>
  ```

  Types: `feat`, `fix`, `docs`, `chore`, `refactor`, `test`, `perf`, `build`, `ci`,
  `revert`. `!` after the type/scope (`feat(cli)!:`) or a `BREAKING CHANGE:` footer for
  breaking changes. One logical change per commit; no `wip`, no `fix stuff`, no mixed
  scopes.
- **No direct-to-`main` for risky work.** Features, dependency bumps, refactors, workflow
  changes and anything touching install/security go on a branch and through a PR with CI
  green. Trivial docs and rule bumps may go direct **only** while `main` stays green.
- **Never rewrite published history.** No force-push to `main`, no rebasing or amending
  commits already on a shared branch, no deleting or re-tagging published tags or
  releases. Undo with `git revert`.
- **Never commit secrets.** No keys, tokens, cookies, private profile/persona data,
  personal paths or machine names in tracked files, release notes, tags or workflow logs.
  Secrets live in the OS keychain, the environment, or GitHub Actions secrets.
- **Measure before you claim.** A commit message or doc that says a number or a behaviour
  cites the command/file that produced it.

## 3. CI gates (every push and PR to `main`)

`ci.yml` must run, in order, and fail on any non-zero exit:

1. `cargo fmt --all -- --check`
2. `cargo clippy --locked --all-targets -- -D warnings`
3. `cargo test --locked`
4. `cargo build --release --locked`
5. `cargo doc --locked --no-deps` with `RUSTDOCFLAGS=-D warnings` (where the crate builds docs)
6. `sh -n` on shipped shell scripts; CLI `--version` equals the manifest version

`audit.yml` runs `cargo audit` (or `cargo deny check`) on `main`, every PR touching deps
and weekly on a schedule. Vulnerabilities fail; advisory notices warn.

`main` is **always green**. Required checks are fixed before merge, not after. If `main`
breaks, fixing it is the next commit.

## 4. Versioning and releases

- **SemVer:** `MAJOR.MINOR.PATCH`. `0.y.z` means public API not frozen. Breaking → MAJOR
  (or MINOR while `0.x`), feature → MINOR, fix → PATCH.
- **One source of truth:** the version in `Cargo.toml` / `pyproject.toml`. Never duplicate
  it into a doc or badge.
- **Tag = `vX.Y.Z`**, on a commit that is on `main` and CI-green, **equal** to the manifest
  version. The release workflow checks this first and fails on mismatch.
- **Annotated tags, never moved:** `git tag -a vX.Y.Z -m "vX.Y.Z"`, then
  `git push origin vX.Y.Z`. A published tag is immutable.
- **Release notes are written, not empty.** `RELEASE_NOTES.md` (or the matching
  `CHANGELOG.md` section) lists Added / Changed / Fixed / Removed, with breaking changes
  called out. The GitHub release body is that file or generated grouped notes — never
  "See commits".
- **Artifacts:** every release carries built binaries for the supported targets, packaged
  as `name-vX.Y.Z-target.(tar.gz|zip)`, plus `SHA256SUMS`. No source-only releases.
- **Workflow:** `release.yml` triggers on `push` of `tags: ["v*"]`, builds, tests, checks
  the tag, creates the GitHub release with notes, uploads artifacts, marks `--latest`.
  It publishes. A draft left unpublished is an incomplete release.
- **Never edit a published release's assets in place.** Cut the next patch.
- **Bump first, then tag:** version bump + changelog commit (`chore(release): vX.Y.Z`)
  lands on `main`; the tag points at that commit, not at an older one.

## 5. Repo metadata

- **Description:** one sentence — what it is and why it exists. No emoji, no shouting.
- **Topics:** 5–10 lowercase kebab topics: language (`rust`), ecosystem (`hermes`,
  `ai-agent`), and 3–5 domain words. No filler.
- **Licence:** dual MIT OR Apache-2.0 (new repos default to it): `LICENSE` (dual statement
  pointing at `LICENSE-MIT` and `LICENSE-APACHE`), both licence texts at root,
  `license = "MIT OR Apache-2.0"` in the manifest, licence badge in the README. No repo ships
  without a licence.
- **README:** heading, one-line what, badges (licence, Rust, CI status for `ci.yml`,
  release), quick start with a real command, layout, links to `CHANGELOG.md`,
  `RELEASE_NOTES.md` and, for parts, `stack-part.json`. Credits where upstream work is
  used; public-safe only (no personal paths, names, hosts or profile data).
- **Settings:** default branch `main`, delete branch on merge, issues on, wiki off (docs
  live in the repo), projects off unless used. Squash-merge PRs.
- **Homepage:** only when there is a live site.

## 6. Branch protection on `main`

Every public repo (and every private repo on a plan that allows it):

- Require a pull request before merging (solo repos may self-approve; at least one
  approval when someone else shares the repo).
- Require the `ci.yml` and `audit.yml` checks (and `stack-sync` in `hermes-stack`) to pass.
- Block force-pushes and branch deletion.
- `enforce_admins: false` for solo-maintained repos so the maintainer can hot-fix — but the
  no-force-push rule still applies everywhere, by discipline if not by the API.
- Protect release tags (`v*`) from deletion/force-push when the plan allows it.
- GitHub Free cannot protect branches on private repos. Those repos are covered by rule,
  not by API; moving a part public turns protection on.

## 7. Submodules in `hermes-stack`

- A part submodule points at a commit that is **pushed to that part's `main`** —
  never a local-only or detached commit.
- Bump the pointer in the same change as the part commit; update `stack.json`
  `submodule_sha`; run `stack-sync apply` and `stack-sync check` until clean.
- Clone with `--recurse-submodules`; `./scripts/pull.sh` restores pinned commits.
- No vendored copies of part code in the umbrella; no nested submodules deeper than one
  level except where a repo's build requires it (document it in the README).

## 8. Release checklist (copy per repo)

```sh
# 1. main green
gh run list -R hunterlaidlawwork/<repo> -L 3
# 2. bump version in Cargo.toml + CHANGELOG.md/RELEASE_NOTES.md, commit
git switch main && git pull --ff-only
git commit -am "chore(release): vX.Y.Z" && git push
# 3. wait for CI on that commit, then tag it
git tag -a vX.Y.Z -m "vX.Y.Z" && git push origin vX.Y.Z
# 4. watch release.yml
gh run watch -R hunterlaidlawwork/<repo> $(gh run list -R hunterlaidlawwork/<repo> -L 1 --json databaseId --jq '.[0].databaseId')
# 5. verify release: published, notes, artifacts, checksums
gh release view vX.Y.Z -R hunterlaidlawwork/<repo>
# 6. in hermes-stack: bump submodule + stack.json, stack-sync apply, stack-sync check, commit
```

## 9. Off-limits

- Rewriting published history, force-pushing `main`, moving/deleting tags or releases.
- Committing secrets, private profile/persona data or personal machine details.
- Publishing a release whose workflow failed, has no artifacts, or has empty notes.
- Tagging without merging through CI or with a tag that does not match the manifest.
- Direct pushes to protected `main` or silent overwrites of a concurrent editor's work.

---

*Adopted 2026-12-18. Changes to this file go through a PR like any other rule change.*
