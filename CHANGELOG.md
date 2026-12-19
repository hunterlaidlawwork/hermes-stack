# Changelog

All notable changes to `hermes-stack` are recorded here.

## Unreleased — docs

- `SETUP-PROMPT.md`: a copy-paste prompt for a fresh Hermes session plus numbered human
  steps — clone the stack at the latest release, port prior AI data with `hermes-port`
  (`scan → plan → apply → rebuild-plan → rebuild`, copies only, keys masked), register a
  Hermes profile as an OpenAI-compatible provider (`providers:` keys), rebuild old projects
  as private Rust repos, install the Android app, verify (`doctor`, `stack-status`,
  `guard` IN SYNC, `stack-sync check`) and roll back.
- `PHONE-WALKTHROUGH.md`: Android setup in full — developer options and USB debugging,
  `adb devices`, wireless debugging (`adb pair` / `adb connect`, `adb tcpip 5555`), release
  APK install, one Hermes per device, gateway URL + token, screencap/logcat, optional
  Quest/Jarvis, troubleshooting.
- README "Start here" and Docs link both files.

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