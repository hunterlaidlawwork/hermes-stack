# Changelog

All notable changes to `hermes-stack` are recorded here.

## 0.1.0 — 2026-12-18

- Initial umbrella repo: live parts as git submodules, each in a visible folder.
- `stack.json` manifest: install order, repo URL, path, role, why, binary/hub
  contract, docs, and mirrored per-part self-descriptions.
- Per-part `stack-part.json` + README `## What this part is` block.
- `HOW-IT-WORKS.md` system map: component links, data flows, port/file/config
  owners, contract table, failure modes and a fact-check ledger.
- `POSITIONING.md` canonical why-better / build paradigm excerpt.
- `stack-sync` Rust binary: `check`, `apply` (generated part README blocks and
  live parts table), `watch [--interval N]`.
- `install.sh`, `scripts/add-part.sh`, `scripts/pull.sh`,
  `docs/CONSOLIDATION.md` new-part checklist.
- `hermes-stack-sync.timer` systemd user timer (5 minutes), CI job `stack-sync check`,
  and `ci.yml` gates (fmt, clippy, test, release build, rustdoc, CLI version, shell syntax).
- Parts added since the first draft: config-ref-rs, license-guard-rs (13 live parts).