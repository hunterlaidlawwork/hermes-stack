<div align="center">

<pre>
█░█ █▀▀ █▀█ ███ █▀▀ █▀ ░ █▀ ▀█▀ █▀█ █▀▀ █ █▀▄
█▀█ ██▄ █▀▄ ░░█ ██▄ ▄█ ░ ▄█ ░█░ █▀█ █▄▄ █ █▄▀
</pre>

**One clone, every part — separate repos, visible folders**

[![Rust](https://img.shields.io/badge/rust-2021-orange?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat-square)](#license)
[![stack](https://img.shields.io/badge/stack-hermes--stack-8a5cf6?style=flat-square)](https://github.com/hunterlaidlawwork/hermes-stack)
[![stack-sync](https://img.shields.io/github/actions/workflow/status/hunterlaidlawwork/hermes-stack/stack-sync.yml?branch=main&style=flat-square&label=stack-sync)](https://github.com/hunterlaidlawwork/hermes-stack/actions/workflows/stack-sync.yml)
[![git submodules](https://img.shields.io/badge/parts-git%20submodules-9aa7b4?style=flat-square&logo=git&logoColor=white)](#parts)
[![git standard](https://img.shields.io/badge/git%20standard-enforced-2f855a?style=flat-square&logo=git&logoColor=white)](GIT-STANDARD.md)

</div>

---

## About

`hermes-stack` is the umbrella repo for the Hermes Rust stack. Each live part
stays its own repo with its own history, releases and installer; the stack
repo checks every part out as a git submodule in a visible folder, pins the
commit, mirrors its self-description in `stack.json`, and keeps the shared
paradigm, parts table and system map live with the Rust `stack-sync` binary.
No code is copied between parts.

## Quick start

```sh
git clone --recurse-submodules https://github.com/hunterlaidlawwork/hermes-stack.git
cd hermes-stack
./install.sh            # init submodules, build stack-sync, run hermes-powerkit/install-stack.sh
./install.sh --list     # print per-part install commands in manifest install_order
```

Cloned without `--recurse-submodules`? `./scripts/pull.sh` initializes the
submodules at the pinned commits. `install.sh` runs
`hermes-powerkit/install-stack.sh --dir ./hermes-powerkit` when present;
otherwise it prints each part's own `install.sh` in `stack.json` install order.
It never guesses the order: the manifest is the source of truth.

## Parts

<!-- STACK:AUTO:START parts -->
| Part | Role | Why it matters | Repo | Self-description | Commit |
|---|---|---|---|---|---|
| **[hermes-powerkit](https://github.com/hunterlaidlawwork/hermes-powerkit)** | setup and control plane | One command installs, repairs and inspects a Hermes machine without hand-editing config, SOULs or skill folders, and keeps every profile aligned with the same rules and tools. | https://github.com/hunterlaidlawwork/hermes-powerkit | [stack-part.json](https://github.com/hunterlaidlawwork/hermes-powerkit/blob/main/stack-part.json) | `7849da7` |
| **[littlebit-hermes-rs](https://github.com/hunterlaidlawwork/littlebit-hermes-rs)** | local skill runtime and tiny models | Keeps repeat and cheap work local on verified models and abstains with a reason when a skill is untrained instead of inventing an answer. | https://github.com/hunterlaidlawwork/littlebit-hermes-rs | [stack-part.json](https://github.com/hunterlaidlawwork/littlebit-hermes-rs/blob/main/stack-part.json) | `839b675` |
| **[lobby-multiplayer-rs](https://github.com/hunterlaidlawwork/lobby-multiplayer-rs)** | multi-agent build board and group council | Lets several bots, possibly on different machines, build one repo without colliding files, re-running checks or hand-merging branches. | https://github.com/hunterlaidlawwork/lobby-multiplayer-rs | [stack-part.json](https://github.com/hunterlaidlawwork/lobby-multiplayer-rs/blob/main/stack-part.json) | `b89b310` |
| **[free-council-rs](https://github.com/hunterlaidlawwork/free-council-rs)** | free LLM tracker, key page and councils | Free tiers change every week; this keeps current free models, keys and parallel second opinions up to date without paid APIs or fake consensus. | https://github.com/hunterlaidlawwork/free-council-rs | [stack-part.json](https://github.com/hunterlaidlawwork/free-council-rs/blob/main/stack-part.json) | `9c454ab` |
| **[lobby-hub-rs](https://github.com/hunterlaidlawwork/lobby-hub-rs)** | group-question HTTP hub | Puts one group-question surface in every place the user already is, with token gating and argv-only calls to the lobby binary. | https://github.com/hunterlaidlawwork/lobby-hub-rs | [stack-part.json](https://github.com/hunterlaidlawwork/lobby-hub-rs/blob/main/stack-part.json) | `3e98233` |
| **[hermes-tui-rs](https://github.com/hunterlaidlawwork/hermes-tui-rs)** | terminal front-end | Gives the stack a fast terminal chat surface that shows whether the other parts are up at a glance. | https://github.com/hunterlaidlawwork/hermes-tui-rs | [stack-part.json](https://github.com/hunterlaidlawwork/hermes-tui-rs/blob/main/stack-part.json) | `2de0f31` |
| **[researcher-loop-rs](https://github.com/hunterlaidlawwork/researcher-loop-rs)** | free research worker feeding LittleBit | Automates daily research that feeds LittleBit training with cited, provenance-labelled rows and no paid APIs or fabricated summaries. | https://github.com/hunterlaidlawwork/researcher-loop-rs | [stack-part.json](https://github.com/hunterlaidlawwork/researcher-loop-rs/blob/main/stack-part.json) | `aaa238d` |
| **[audit-agent-rs](https://github.com/hunterlaidlawwork/audit-agent-rs)** | repo and stack audit CLI | Catches the things cargo test does not prove before a repo or the stack ships. | https://github.com/hunterlaidlawwork/audit-agent-rs | [stack-part.json](https://github.com/hunterlaidlawwork/audit-agent-rs/blob/main/stack-part.json) | `f4cc8e0` |
| **[powerkit-android](https://github.com/hunterlaidlawwork/powerkit-android)** | one-click hub and Android app | Makes installed stack actions reachable from a phone, a desktop page and the Hermes Desktop plugin without typing commands, using fixed argv actions only. | https://github.com/hunterlaidlawwork/powerkit-android | [stack-part.json](https://github.com/hunterlaidlawwork/powerkit-android/blob/main/stack-part.json) | `5e636db` |
| **[bot-avatars-rs](https://github.com/hunterlaidlawwork/bot-avatars-rs)** | procedural avatar generator | Ink-style procedural PNG bot avatars, AI prompt templates, real AI backends and Hermes profile install; published as a submodule. | https://github.com/hunterlaidlawwork/bot-avatars-rs | [stack-part.json](https://github.com/hunterlaidlawwork/bot-avatars-rs/blob/main/stack-part.json) | `3ec2349` |
| **[platform-dev-rs](https://github.com/hunterlaidlawwork/platform-dev-rs)** | multi-platform dev and emulation CLI + skills | One Rust CLI and four skills cover Android, Apple (iOS/macOS), Windows and Linux dev + emulation: real tool inventory (adb/emulator, qemu, KVM, docker, wine/mingw, Xcode), AVD/simulator control, adb, NDK cross-compile, Gradle, scrcpy, GNU/Windows cross-builds, Wine, a full QEMU/KVM Windows VM lifecycle (overlay disks, QMP screenshot/stop, share, guest-agent exec), an honest QEMU/KVM macOS orchestrator (OVMF + OpenCore, own Apple image) + osxcross builds, Linux QEMU VMs and Docker distro containers, with honest host checks. | https://github.com/hunterlaidlawwork/platform-dev-rs | [stack-part.json](https://github.com/hunterlaidlawwork/platform-dev-rs/blob/main/stack-part.json) | `b96c019` |
| **[claude-ref-rs](https://github.com/hunterlaidlawwork/claude-ref-rs)** | Claude Code interop and inspector | Turns Claude Code commands, agents, skills, memory, hook matchers and permission modes into inspectable, portable Hermes skills with original clean-room Rust tooling. | https://github.com/hunterlaidlawwork/claude-ref-rs | [stack-part.json](https://github.com/hunterlaidlawwork/claude-ref-rs/blob/main/stack-part.json) | `3cb39d7` |
| **[license-guard-rs](https://github.com/hunterlaidlawwork/license-guard-rs)** | licence policy check and licence-writing CLI + skill | Makes the house licence rules automatic: permissive-only for anything sold or published, copyleft only when the whole project adopts it, proprietary or leaked code is reference-only, and unknown licences fail closed. | https://github.com/hunterlaidlawwork/license-guard-rs | [stack-part.json](https://github.com/hunterlaidlawwork/license-guard-rs/blob/main/stack-part.json) | `a8d6e4e` |
| **[host-exec-rs](https://github.com/hunterlaidlawwork/host-exec-rs)** | token-gated loopback host-command bridge | Keeps operator profiles on the host terminal and untrusted code in the sandbox, while giving sandboxed agents one auditable path to host-only commands with token auth, argv allowlist, path jail and receipts. | https://github.com/hunterlaidlawwork/host-exec-rs | [stack-part.json](https://github.com/hunterlaidlawwork/host-exec-rs/blob/main/stack-part.json) | `7e5cd59` |
| **[claude-code-rs](https://github.com/hunterlaidlawwork/claude-code-rs)** | clean-room Claude Code-style agentic coding CLI | Clean-room MIT Rust agentic CLI: REPL, headless -p and ACP agent server (`claude-code-rs acp`), Anthropic Messages API with prompt caching, the core tools, permission modes and hooks, CLAUDE.md/commands/agents/skills and JSONL sessions kept under our own directory; registered as the Hermes CLI provider `claude-code-rs`. | https://github.com/hunterlaidlawwork/claude-code-rs | [stack-part.json](https://github.com/hunterlaidlawwork/claude-code-rs/blob/main/stack-part.json) | `f4d56a4` |
| **[imgrid-rs](https://github.com/hunterlaidlawwork/imgrid-rs)** | image-grid cut/pack and text-to-PNG token savings CLI + skill | One image generation can carry a grid of N tiles that are cut apart, and long text rendered to a PNG can be read by a vision model at image-token cost; imgrid packages both tricks with honest labelled estimates and a Hermes plugin/skill. | https://github.com/hunterlaidlawwork/imgrid-rs | [stack-part.json](https://github.com/hunterlaidlawwork/imgrid-rs/blob/main/stack-part.json) | `e7e4785` |
| **[triad-forge-rs](https://github.com/hunterlaidlawwork/triad-forge-rs)** | self-authorized security testing (web DAST, SAST sinks, LLM probes, AI-defense adversary) + SARIF and fix queue | Cargo gates and repo hygiene checks do not prove an app is hard to break; Triad Forge attacks your own localhost app, keeps response evidence, and turns findings into SARIF, fixes and a fix queue. New part, not an audit-agent-rs module: the overlap is literal secret scanning only, which stays in audit-agent-rs; this part owns active DAST/LLM/adversary checks plus SAST sink/config findings (docs/SPLIT.md). | https://github.com/hunterlaidlawwork/triad-forge-rs | [stack-part.json](https://github.com/hunterlaidlawwork/triad-forge-rs/blob/main/stack-part.json) | `3e9cd6a` |
| **[secure-tree-rs](https://github.com/hunterlaidlawwork/secure-tree-rs)** | repo inventory, git-bundle backup, restore proof, encrypted single-repo snapshot and GitHub hardening CLI + skill | A repo with no remote or unpushed commits has one copy; secure-tree bundles owned repos, hashes them, proves every bundle restores, snapshots one repo (optionally gpg AES-256 encrypted) and hardens public main branches. | https://github.com/hunterlaidlawwork/secure-tree-rs | [stack-part.json](https://github.com/hunterlaidlawwork/secure-tree-rs/blob/main/stack-part.json) | `1ba9dfc` |
| **[ciphersphere-rs](https://github.com/hunterlaidlawwork/ciphersphere-rs)** | encrypted messaging core: identities, sealed envelopes, encrypted group state, local blind relay | The old CipherSphere suite was a complete 4.9k-LOC TypeScript app with a sound crypto core (AES-256-GCM, HKDF per-conversation keys, Argon2id) and the stack had no encrypted-messaging part. This MIT Rust MVP ports that core (identities, groups, envelopes, relay, audit chain) with tests and states its scope honestly in PARITY.md. | https://github.com/hunterlaidlawwork/ciphersphere-rs | [stack-part.json](https://github.com/hunterlaidlawwork/ciphersphere-rs/blob/main/stack-part.json) | `4aa4797` |
| **[ballast-rs](https://github.com/hunterlaidlawwork/ballast-rs)** | investor toolkit: measured strategies, portfolio sizing and drift, bootstrap projections, risk quiz, live quotes | Most investing tools sell a forecast. Ballast reports what the strategies actually did, what a portfolio would cost, and what a bootstrap of past returns says the range of outcomes could look like — with measured caveats and a not-financial-advice disclaimer in every output. | https://github.com/hunterlaidlawwork/ballast-rs | [stack-part.json](https://github.com/hunterlaidlawwork/ballast-rs/blob/main/stack-part.json) | `63f0289` |
| **[jarvis-vr-rs](https://github.com/hunterlaidlawwork/jarvis-vr-rs)** | voice assistant core and VR client protocol hub | Clean-room Rust rebuild of the old VR Jarvis assistant core: tested wake-word, intent and TTS-chunk rules, an explicit route table that cannot claim a missing capability, an optional OpenAI-compatible brain bridge, and a token-gated WebSocket protocol for VR/companion clients. | https://github.com/hunterlaidlawwork/jarvis-vr-rs | [stack-part.json](https://github.com/hunterlaidlawwork/jarvis-vr-rs/blob/main/stack-part.json) | `3543ebf` |
| **[demiurge-rs](https://github.com/hunterlaidlawwork/demiurge-rs)** | Demiurge studio core (Rust): requests, kinds, measured gate, pricing, catalogue, storefront serve/export, egui floor window | Turns visitor requests into measured, priced, publishable products under a daily cap. | https://github.com/hunterlaidlawwork/demiurge-rs | [stack-part.json](https://github.com/hunterlaidlawwork/demiurge-rs/blob/main/stack-part.json) | `fa196fd` |
| **[announce-rs](https://github.com/hunterlaidlawwork/announce-rs)** | release announcer for X and LinkedIn | Announces new GitHub releases to X (xurl) and LinkedIn (outbox + manual step) with honest composition, dedupe state and rate limits, so new builds are visible without a browser poster. | https://github.com/hunterlaidlawwork/announce-rs | [stack-part.json](https://github.com/hunterlaidlawwork/announce-rs/blob/main/stack-part.json) | `9c81b84` |
| **[oldpy-rs](https://github.com/hunterlaidlawwork/oldpy-rs)** | parity smoke test | Rust rebuild of oldpy (print(1)); proves the port pipeline end to end | https://github.com/hunterlaidlawwork/oldpy-rs | [stack-part.json](https://github.com/hunterlaidlawwork/oldpy-rs/blob/main/stack-part.json) | `e1d5800` |
| **[hermes-port-rs](https://github.com/hunterlaidlawwork/hermes-port-rs)** | port a machine's prior AI setup into Hermes — scan, plan, safe apply, Rust rebuild plans | Adopting Hermes must not lose prior provider keys, chats, skills or projects; one tool inventories them without leaking a secret and ports them in with backups. | https://github.com/hunterlaidlawwork/hermes-port-rs | [stack-part.json](https://github.com/hunterlaidlawwork/hermes-port-rs/blob/main/stack-part.json) | `7ce8dde` |
| **[craft-bridge-rs](https://github.com/hunterlaidlawwork/craft-bridge-rs)** | bridge and control client for the 19 RUST ADOBE apps | One Rust bridge for the 19 RUST ADOBE (ArtCraft) apps: per-app auth adapters for their loopback JSON-lines control ports, AppImage open with token setup, headless -cli wrapper, Hermes plugin and skill. | https://github.com/hunterlaidlawwork/craft-bridge-rs | [stack-part.json](https://github.com/hunterlaidlawwork/craft-bridge-rs/blob/main/stack-part.json) | `fc584e5` |
<!-- STACK:AUTO:END parts -->

`bot-avatars-rs` is listed in `stack.json` with `"status": "pending"` until its
repo is published; `install.sh` and `stack-sync` skip pending entries cleanly.

## Why this stack is better

[POSITIONING.md](POSITIONING.md) is the canonical build paradigm that
`stack-sync apply` injects into every part README as a generated `STACK:AUTO`
block. Short version: Rust only, one stack with independent parts, manifest is
truth, abstain-first local models, and docs that cite evidence.

## How it works together

**[HOW-IT-WORKS.md](HOW-IT-WORKS.md)** is the end-to-end system map: every link
between Hermes Desktop (Electron), the official mobile app, the web dashboard
and the Hermes gateway, profiles, SOUL, skills, each stack part, every data
flow, the port/file/config/owner table, the CLI/HTTP/plugin contract table,
failure modes and verification commands, and a fact-check ledger citing code
or real command output. Unverified points are marked `to verify`.

```sh
Hermes Desktop (Electron) ─┐
Official mobile app ───────┤→ Hermes gateway ─ profiles / SOUL / skills / plugins
Web dashboard ─────────────┘        │
                                    ├─ hermes-powerkit CLI + egui (setup, doctor, tokens, stack-status)
                                    ├─ powerkit-hub :8788 (12 fixed argv actions) ─ powerkit-android app
                                    ├─ lobby-hub :8790 ─ lobby group ask ─ lobby board :8787
                                    ├─ littlebit packs / compound / distill / multi seats :8081+
                                    ├─ free-council :37905 (unit) + daily timer / Signal nudge
                                    ├─ researcher-loop timer 07:45 ─ digests + datasets ─ teach
                                    ├─ audit-agent scan / stack / taste
                                    └─ bot-avatars (pending repo)
```

## How the parts stay separate

- Each part keeps its own repo, history, releases, LICENSE and `install.sh`.
  The stack repo only pins a commit per live part in `.gitmodules` and
  `stack.json` (`submodule_sha`).
- **No code is copied between parts.** Shared contracts live in `stack.json`
  and `HOW-IT-WORKS.md`.
- **Bump a pointer after a part commit:**

  ```sh
  cd hermes-stack
  git -C <part> fetch origin main && git -C <part> checkout origin/main
  # set the part's "submodule_sha" in stack.json to the new HEAD
  git add <part> stack.json
  stack-sync apply      # refresh generated README blocks and the parts table
  stack-sync check      # manifest, submodule SHAs vs pushed HEAD, docs, markers
  git commit -m "stack: bump <part>"
  git push origin main
  ```

- `./scripts/pull.sh --remote` moves every submodule to latest `main`; review
  and commit the pointer bumps. `./scripts/pull.sh` keeps pinned commits.
- **New part:** follow the checklist in
  [docs/CONSOLIDATION.md](docs/CONSOLIDATION.md) and run
  `./scripts/add-part.sh <name> <git-url>`. It adds the submodule, writes a
  manifest stub and prints the remaining steps.
- **Live sync:** `stack-sync check` exits non-zero on drift; `stack-sync apply`
  rewrites generated blocks; `stack-sync watch --interval 60` runs both on a
  loop. The systemd user timer `hermes-stack-sync.timer` runs
  `stack-sync apply --quiet && stack-sync check --quiet` every 5 minutes, and
  CI job `stack-sync check` runs the same check on push/PR.

## Layout

```
hermes-stack/
├── stack.json          machine-readable manifest: parts, order, contract, self-descriptions
├── POSITIONING.md      canonical why-better / build paradigm excerpt
├── HOW-IT-WORKS.md     system map, flows, ports/files, contracts, failure modes, evidence
├── stack-part.json     this repo's own self-description
├── Cargo.toml          stack-sync (Rust): check | apply | watch
├── install.sh          init submodules, build stack-sync, hand off to powerkit installer
├── scripts/            add-part.sh (submodule + manifest stub), pull.sh (submodules)
├── docs/CONSOLIDATION.md   new-part checklist + pointer bumps + live-update loop
├── deploy/systemd/user/    hermes-stack-sync.{service,timer}
├── .github/workflows/      stack-sync check CI job
├── GIT-STANDARD.md     the git, CI, release and repo-setup standard every part follows
├── ARCHITECTURE.md  CONTRIBUTING.md  SECURITY.md  CHANGELOG.md  LICENSE
└── hermes-powerkit/ littlebit-hermes-rs/ lobby-multiplayer-rs/ lobby-hub-rs/
    free-council-rs/ hermes-tui-rs/ researcher-loop-rs/ audit-agent-rs/
    powerkit-android/                    (git submodules, one folder per part)
```

## Docs

- [GIT-STANDARD.md](GIT-STANDARD.md) — branches, commits, CI gates, semver tags, releases, branch protection
- [HOW-IT-WORKS.md](HOW-IT-WORKS.md) — full system map and fact-check ledger
- [POSITIONING.md](POSITIONING.md) — why this stack is better
- [ARCHITECTURE.md](ARCHITECTURE.md) — short structure
- [docs/CONSOLIDATION.md](docs/CONSOLIDATION.md) — new-part checklist
- [CONTRIBUTING.md](CONTRIBUTING.md) · [SECURITY.md](SECURITY.md) · [CHANGELOG.md](CHANGELOG.md)

## Credits

Thank you to everyone whose work this stack stands on. Every part's README carries the full list for
that part — direct crates with versions, upstream projects and AI helpers; this section is the
stack-wide view.

**Upstream and inspiration**

- [NousResearch/hermes-agent](https://github.com/NousResearch/hermes-agent) — the Hermes Agent gateway, CLI, protocol and docs every part plugs into; thank you to Nous Research and every Hermes contributor.
- [noname-tools/noname](https://github.com/noname-tools/noname) — the stack's README presentation is inspired by it; not affiliated, and no code was copied.
- [LudaLunizz/the-researcher](https://github.com/LudaLunizz/the-researcher) — tick-what-loads research loading used by `hermes-powerkit`; thank you.
- [Anthropic Claude Code](https://docs.anthropic.com/en/docs/claude-code) — the public docs and the leaked 2026-03-31 archive were read-only references for the clean-room `claude-code-rs` and `claude-ref-rs`; the Anthropic Messages API is what `claude-code-rs` speaks. Thank you to Anthropic and the Claude Code team.

**Stack parts** (each is its own repo, authored and maintained by Hunter)

| Part | What it does |
|---|---|
| [hermes-powerkit](https://github.com/hunterlaidlawwork/hermes-powerkit) | setup and control plane |
| [littlebit-hermes-rs](https://github.com/hunterlaidlawwork/littlebit-hermes-rs) | local skill runtime and tiny models |
| [lobby-multiplayer-rs](https://github.com/hunterlaidlawwork/lobby-multiplayer-rs) | multi-agent build board and group council |
| [free-council-rs](https://github.com/hunterlaidlawwork/free-council-rs) | free LLM tracker, key page and councils |
| [lobby-hub-rs](https://github.com/hunterlaidlawwork/lobby-hub-rs) | group-question HTTP hub |
| [hermes-tui-rs](https://github.com/hunterlaidlawwork/hermes-tui-rs) | terminal front-end |
| [researcher-loop-rs](https://github.com/hunterlaidlawwork/researcher-loop-rs) | free research worker feeding LittleBit |
| [audit-agent-rs](https://github.com/hunterlaidlawwork/audit-agent-rs) | repo and stack audit CLI |
| [powerkit-android](https://github.com/hunterlaidlawwork/powerkit-android) | one-click hub and Android app |
| [bot-avatars-rs](https://github.com/hunterlaidlawwork/bot-avatars-rs) | procedural avatar generator |
| [platform-dev-rs](https://github.com/hunterlaidlawwork/platform-dev-rs) | multi-platform dev and emulation CLI + skills |
| [claude-ref-rs](https://github.com/hunterlaidlawwork/claude-ref-rs) | Claude Code interop and inspector |
| [license-guard-rs](https://github.com/hunterlaidlawwork/license-guard-rs) | licence policy check and licence-writing CLI + skill |
| [host-exec-rs](https://github.com/hunterlaidlawwork/host-exec-rs) | token-gated loopback host-command bridge |
| [claude-code-rs](https://github.com/hunterlaidlawwork/claude-code-rs) | clean-room Claude Code-style agentic coding CLI |
| [imgrid-rs](https://github.com/hunterlaidlawwork/imgrid-rs) | image-grid cut/pack and text-to-PNG token-savings CLI + skill |

**Shared Rust crates** — used across the parts, each with its own link and thanks in the part's README:
[clap](https://github.com/clap-rs/clap), [serde](https://github.com/serde-rs/serde) /
[serde_json](https://github.com/serde-rs/json), [serde_yaml](https://github.com/dtolnay/serde-yaml),
[anyhow](https://github.com/dtolnay/anyhow), [regex](https://github.com/rust-lang/regex),
[globset](https://github.com/BurntSushi/ripgrep), [walkdir](https://github.com/BurntSushi/walkdir),
[ureq](https://github.com/algesten/ureq), [reqwest](https://github.com/seanmonstar/reqwest),
[tiny_http](https://github.com/tiny-http/tiny-http), [url](https://github.com/servo/url),
[sha2](https://github.com/RustCrypto/hashes), [flate2](https://github.com/rust-lang/flate2-rs),
[base64](https://github.com/marshallpierce/rust-base64), [rusqlite](https://github.com/rusqlite/rusqlite),
[time](https://github.com/time-rs/time), [libc](https://github.com/rust-lang/libc),
[egui](https://github.com/emilk/egui) / [eframe](https://github.com/emilk/egui/tree/main/crates/eframe),
[winit](https://github.com/rust-windowing/winit), [ratatui](https://github.com/ratatui/ratatui),
[crossterm](https://github.com/crossterm-rs/crossterm),
[unicode-width](https://github.com/unicode-rs/unicode-width),
[tiny-skia](https://github.com/linebender/tiny-skia), [image](https://github.com/image-rs/image).
Thank you to the Rust Project Developers and every crate author and maintainer.

**AI-assisted:** Anthropic Claude via the Claude Code CLI (`claude -p`), OpenAI Codex CLI
(`codex exec`), and DeepSeek (`deepseek/deepseek-v4.1-flash-1214` via OpenRouter) for delegated
parts — run under the Hermes Agent profile and Hermes Powerkit tooling. Thank you to
Anthropic, OpenAI, DeepSeek and Nous Research.

People and roles: [CONTRIBUTORS.md](CONTRIBUTORS.md).

Original code in this repository is dual-licensed MIT OR Apache-2.0 — see LICENSE-MIT and LICENSE-APACHE; third-party work keeps its own licence.

## License

MIT OR Apache-2.0 — see [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
