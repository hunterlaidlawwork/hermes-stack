# hermes-stack v0.1.0

First tagged release of the Hermes stack umbrella.

## Added

- `stack.json` manifest: install order, repo, path, role, binary/hub contract,
  self-description for every part; `stack-part.json` per part.
- 11 live parts pinned as git submodules in visible folders: hermes-powerkit,
  littlebit-hermes-rs, lobby-multiplayer-rs, free-council-rs, lobby-hub-rs,
  hermes-tui-rs, researcher-loop-rs, audit-agent-rs, powerkit-android,
  bot-avatars-rs, platform-dev-rs.
- `stack-sync` (Rust): `check`, `apply`, `watch`; generated parts table and
  per-part stack blocks; `stack-sync check` CI job.
- `GIT-STANDARD.md`: branches, Conventional Commits, CI gates, semver tags,
  release artifacts + SHA256SUMS, branch protection and repo metadata rules.
- `HOW-IT-WORKS.md` system map, `POSITIONING.md`, `ARCHITECTURE.md`,
  `CONTRIBUTING.md`, `SECURITY.md`, `CHANGELOG.md`.
- `install.sh`, `scripts/add-part.sh`, `scripts/pull.sh`, `docs/CONSOLIDATION.md`,
  systemd user timer `hermes-stack-sync.timer`.
- CI (`stack-sync check`), weekly cargo audit, and tag-triggered release workflow
  shipping the `stack-sync` binary with checksums.

## Artifacts

- `stack-sync-v0.1.0-x86_64-linux.tar.gz`
- `SHA256SUMS.txt`
