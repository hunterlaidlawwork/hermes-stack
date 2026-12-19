<div align="center">

<img src="docs/hero.svg" width="1200" alt="hermes-stack — one clone, every part: separate repos, visible folders">

**One clone, every part — separate repos, visible folders**

[![Rust](https://img.shields.io/badge/rust-2021-orange?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat-square)](#license)
[![release](https://img.shields.io/github/v/release/Hermes-cli-rs/hermes-stack?style=flat-square&label=release)](https://github.com/Hermes-cli-rs/hermes-stack/releases)
[![stack](https://img.shields.io/badge/stack-hermes--stack-8a5cf6?style=flat-square)](https://github.com/Hermes-cli-rs/hermes-stack)
[![stack-sync](https://img.shields.io/github/actions/workflow/status/Hermes-cli-rs/hermes-stack/stack-sync.yml?branch=main&style=flat-square&label=stack-sync)](https://github.com/Hermes-cli-rs/hermes-stack/actions/workflows/stack-sync.yml)
[![git submodules](https://img.shields.io/badge/parts-git%20submodules-9aa7b4?style=flat-square&logo=git&logoColor=white)](#parts)
[![git standard](https://img.shields.io/badge/git%20standard-enforced-2f855a?style=flat-square&logo=git&logoColor=white)](GIT-STANDARD.md)

</div>

---

## Start here

> **New here?** Clone the stack and run `./install.sh` (below), then read [HOW-IT-WORKS.md](HOW-IT-WORKS.md)
> for the full system map and the [parts table](#parts) for what each part does.
> Want the app? [Hermes-Agent-Rs](https://github.com/Hermes-cli-rs/Hermes-Agent-Rs) is the desktop + Android
> client; [hermes-powerkit](https://github.com/Hermes-cli-rs/hermes-powerkit) is the setup and control plane.
>
> **Setting up a new machine?** Paste [SETUP-PROMPT.md](SETUP-PROMPT.md) into a fresh Hermes session: one
> prompt clones the stack at the latest version, ports every prior AI artefact with `hermes-port`
> (copies only), wires a Hermes profile up as a provider, rebuilds old projects as private Rust repos
> and walks the phone through the install.
> **Phone only?** [PHONE-WALKTHROUGH.md](PHONE-WALKTHROUGH.md) has every tap and every `adb` command —
> USB, wireless debugging, the release APK, the gateway token, screencap and logcat.

## About

`hermes-stack` is the umbrella repo for the Hermes Rust stack. Each live part
stays its own repo with its own history, releases and installer; the stack
repo checks every part out as a git submodule in a visible folder, pins the
commit, mirrors its self-description in `stack.json`, and keeps the shared
paradigm, parts table and system map live with the Rust `stack-sync` binary.
No code is copied between parts.

<img src="docs/stack.svg" width="1200" alt="How the Hermes Rust stack fits together: clients talk to the Hermes gateway; every part is its own Rust repo, pinned by hermes-stack">

## Quick start

```sh
git clone --recurse-submodules https://github.com/Hermes-cli-rs/hermes-stack.git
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
| **[hermes-powerkit](https://github.com/Hermes-cli-rs/hermes-powerkit)** | setup and control plane | One command installs, repairs and inspects a Hermes machine without hand-editing config, SOULs or skill folders, and keeps every profile aligned with the same rules and tools. | https://github.com/Hermes-cli-rs/hermes-powerkit | [stack-part.json](https://github.com/Hermes-cli-rs/hermes-powerkit/blob/main/stack-part.json) | `7393865` |
| **[littlebit-hermes-rs](https://github.com/Hermes-cli-rs/littlebit-hermes-rs)** | local skill runtime and tiny models | Keeps repeat and cheap work local on verified models and abstains with a reason when a skill is untrained instead of inventing an answer. | https://github.com/Hermes-cli-rs/littlebit-hermes-rs | [stack-part.json](https://github.com/Hermes-cli-rs/littlebit-hermes-rs/blob/main/stack-part.json) | `129e598` |
| **[lobby-multiplayer-rs](https://github.com/Hermes-cli-rs/lobby-multiplayer-rs)** | multi-agent build board and group council | Lets several bots, possibly on different machines, build one repo without colliding files, re-running checks or hand-merging branches. | https://github.com/Hermes-cli-rs/lobby-multiplayer-rs | [stack-part.json](https://github.com/Hermes-cli-rs/lobby-multiplayer-rs/blob/main/stack-part.json) | `8e6381d` |
| **[free-council-rs](https://github.com/Hermes-cli-rs/free-council-rs)** | free LLM tracker, key page and councils | Free tiers change every week; this keeps current free models, keys and parallel second opinions up to date without paid APIs or fake consensus. | https://github.com/Hermes-cli-rs/free-council-rs | [stack-part.json](https://github.com/Hermes-cli-rs/free-council-rs/blob/main/stack-part.json) | `467da5c` |
| **[lobby-hub-rs](https://github.com/Hermes-cli-rs/lobby-hub-rs)** | group-question HTTP hub | Puts one group-question surface in every place the user already is, with token gating and argv-only calls to the lobby binary. | https://github.com/Hermes-cli-rs/lobby-hub-rs | [stack-part.json](https://github.com/Hermes-cli-rs/lobby-hub-rs/blob/main/stack-part.json) | `cf41d7f` |
| **[hermes-tui-rs](https://github.com/Hermes-cli-rs/hermes-tui-rs)** | terminal front-end | Gives the stack a fast terminal chat surface that shows whether the other parts are up at a glance. | https://github.com/Hermes-cli-rs/hermes-tui-rs | [stack-part.json](https://github.com/Hermes-cli-rs/hermes-tui-rs/blob/main/stack-part.json) | `252f91f` |
| **[researcher-loop-rs](https://github.com/Hermes-cli-rs/researcher-loop-rs)** | free research worker feeding LittleBit | Automates daily research that feeds LittleBit training with cited, provenance-labelled rows and no paid APIs or fabricated summaries. | https://github.com/Hermes-cli-rs/researcher-loop-rs | [stack-part.json](https://github.com/Hermes-cli-rs/researcher-loop-rs/blob/main/stack-part.json) | `02a6024` |
| **[audit-agent-rs](https://github.com/Hermes-cli-rs/audit-agent-rs)** | repo and stack audit CLI | Catches the things cargo test does not prove before a repo or the stack ships. | https://github.com/Hermes-cli-rs/audit-agent-rs | [stack-part.json](https://github.com/Hermes-cli-rs/audit-agent-rs/blob/main/stack-part.json) | `340ec52` |
| **[powerkit-android](https://github.com/Hermes-cli-rs/powerkit-android)** | one-click hub and Android app | Makes installed stack actions reachable from a phone, a desktop page and the Hermes Desktop plugin without typing commands, using fixed argv actions only. | https://github.com/Hermes-cli-rs/powerkit-android | [stack-part.json](https://github.com/Hermes-cli-rs/powerkit-android/blob/main/stack-part.json) | `90ea2c1` |
| **[bot-avatars-rs](https://github.com/Hermes-cli-rs/bot-avatars-rs)** | procedural + realistic-anime avatar generator | Realistic-anime key-visual bot avatars from one reference drawing: polished anime illustration AI image-to-image (reference as character anchor), a deterministic shaded procedural renderer, realistic-anime prompt templates, app icon sets, and Hermes profile install; published as a submodule. | https://github.com/Hermes-cli-rs/bot-avatars-rs | [stack-part.json](https://github.com/Hermes-cli-rs/bot-avatars-rs/blob/main/stack-part.json) | `34729b3` |
| **[platform-dev-rs](https://github.com/Hermes-cli-rs/platform-dev-rs)** | multi-platform dev, emulation and phone CLI + skills + plugin | One Rust CLI (platform-dev) and five skills cover Android, Apple (iOS/macOS), Windows and Linux dev + emulation, an all-hardware release playbook (CI matrix, free Apple runners, real-surface tests) and phone mirroring from the desktop: real tool inventory (adb/emulator, qemu, KVM, docker, wine/mingw, Xcode), AVD/simulator control, adb, NDK cross-compile, Gradle, scrcpy, phone devices/launch/mirror/reverse/screenshot/logcat/wireless-pair/install-apk with scrcpy 2+ from ~/.local/opt/scrcpy and gateway reverse tcp:9120, plus the Hermes phone plugin (sidebar /phone, /phone + hermes phone, /api/plugins/phone/*); GNU/Windows cross-builds, Wine, a full QEMU/KVM Windows VM lifecycle (overlay disks, QMP screenshot/stop, share, guest-agent exec), an honest QEMU/KVM macOS orchestrator (OVMF + OpenCore, own Apple image) + osxcross builds, Linux QEMU VMs and Docker distro containers, with honest host checks. | https://github.com/Hermes-cli-rs/platform-dev-rs | [stack-part.json](https://github.com/Hermes-cli-rs/platform-dev-rs/blob/main/stack-part.json) | `51b67ee` |
| **[config-ref-rs](https://github.com/Hermes-cli-rs/config-ref-rs)** | agent CLI (Claude Code) config interop and inspector | Turns Claude Code commands, agents, skills, memory, hook matchers and permission modes into inspectable, portable Hermes skills with original clean-room Rust tooling. | https://github.com/Hermes-cli-rs/config-ref-rs | [stack-part.json](https://github.com/Hermes-cli-rs/config-ref-rs/blob/main/stack-part.json) | `49a52a0` |
| **[license-guard-rs](https://github.com/Hermes-cli-rs/license-guard-rs)** | licence policy check and licence-writing CLI + skill | Makes the house licence rules automatic: permissive-only for anything sold or published, copyleft only when the whole project adopts it, proprietary or leaked code is reference-only, and unknown licences fail closed. | https://github.com/Hermes-cli-rs/license-guard-rs | [stack-part.json](https://github.com/Hermes-cli-rs/license-guard-rs/blob/main/stack-part.json) | `3cc219a` |
| **[host-exec-rs](https://github.com/Hermes-cli-rs/host-exec-rs)** | token-gated loopback host-command bridge | Keeps operator profiles on the host terminal and untrusted code in the sandbox, while giving sandboxed agents one auditable path to host-only commands with token auth, argv allowlist, path jail and receipts. | https://github.com/Hermes-cli-rs/host-exec-rs | [stack-part.json](https://github.com/Hermes-cli-rs/host-exec-rs/blob/main/stack-part.json) | `c6c1beb` |
| **[agent-cli-rs](https://github.com/Hermes-cli-rs/agent-cli-rs)** | clean-room agentic coding CLI | Clean-room MIT Rust agentic CLI: REPL, headless -p and ACP agent server (`claude-code-rs acp`), Anthropic Messages API with prompt caching, the core tools, permission modes and hooks, CLAUDE.md/commands/agents/skills and JSONL sessions kept under our own directory; registered as the Hermes CLI provider `claude-code-rs`. | https://github.com/Hermes-cli-rs/agent-cli-rs | [stack-part.json](https://github.com/Hermes-cli-rs/agent-cli-rs/blob/main/stack-part.json) | `0b58ceb` |
| **[imgrid-rs](https://github.com/Hermes-cli-rs/imgrid-rs)** | image-grid cut/pack and text-to-PNG token savings CLI + skill | One image generation can carry a grid of N tiles that are cut apart, and long text rendered to a PNG can be read by a vision model at image-token cost; imgrid packages both tricks with honest labelled estimates and a Hermes plugin/skill. | https://github.com/Hermes-cli-rs/imgrid-rs | [stack-part.json](https://github.com/Hermes-cli-rs/imgrid-rs/blob/main/stack-part.json) | `6630d05` |
| **triad-forge-rs (private — not linked)** | self-authorized security testing (web DAST, SAST sinks, LLM probes, AI-defense adversary) + SARIF and fix queue | Cargo gates and repo hygiene checks do not prove an app is hard to break; Triad Forge attacks your own localhost app, keeps response evidence, and turns findings into SARIF, fixes and a fix queue. New part, not an audit-agent-rs module: the overlap is literal secret scanning only, which stays in audit-agent-rs; this part owns active DAST/LLM/adversary checks plus SAST sink/config findings (docs/SPLIT.md). | — | — | `—` |
| **secure-tree-rs (private — not linked)** | repo inventory, git-bundle backup, restore proof, encrypted single-repo snapshot and GitHub hardening CLI + skill | A repo with no remote or unpushed commits has one copy; secure-tree bundles owned repos, hashes them, proves every bundle restores, snapshots one repo (optionally gpg AES-256 encrypted) and hardens public main branches. | — | — | `—` |
| **ciphersphere-rs (private — not linked)** | encrypted messaging core: identities, sealed envelopes, encrypted group state, local blind relay | The old CipherSphere suite was a complete 4.9k-LOC TypeScript app with a sound crypto core (AES-256-GCM, HKDF per-conversation keys, Argon2id) and the stack had no encrypted-messaging part. This MIT Rust MVP ports that core (identities, groups, envelopes, relay, audit chain) with tests and states its scope honestly in PARITY.md. | — | — | `—` |
| **ballast-rs (private — not linked)** | investor toolkit: measured strategies, portfolio sizing and drift, bootstrap projections, risk quiz, live quotes | Most investing tools sell a forecast. Ballast reports what the strategies actually did, what a portfolio would cost, and what a bootstrap of past returns says the range of outcomes could look like — with measured caveats and a not-financial-advice disclaimer in every output. | — | — | `—` |
| **jarvis-vr-rs (private — not linked)** | voice assistant core, VR client protocol hub and installable WebXR app for Hermes | Clean-room Rust rebuild of a prior voice-assistant core: tested wake-word, intent and TTS-chunk rules, an explicit route table that cannot claim a missing capability, an optional OpenAI-compatible brain bridge, and a token-gated WebSocket protocol for VR/companion clients. | — | — | `—` |
| **demiurge-rs (private — not linked)** | Demiurge studio core (Rust): requests, kinds, measured gate, pricing, catalogue, storefront serve/export, egui floor window | Turns visitor requests into measured, priced, publishable products under a daily cap. | — | — | `—` |
| **announce-rs (private — not linked)** | release announcer for X and LinkedIn | Announces new GitHub releases to X (xurl) and LinkedIn (outbox + manual step) with honest composition, dedupe state and rate limits, so new builds are visible without a browser poster. | — | — | `—` |
| **oldpy-rs (private — not linked)** | parity smoke test | Rust rebuild of oldpy (print(1)); proves the port pipeline end to end | — | — | `—` |
| **hermes-port-rs (private — not linked)** | port a machine's prior AI setup into Hermes — scan, plan, safe apply, Rust rebuild plans | Adopting Hermes must not lose prior provider keys, chats, skills or projects; one tool inventories them without leaking a secret and ports them in with backups. | — | — | `—` |
| **[artbridge-rs](https://github.com/Hermes-cli-rs/artbridge-rs)** | bridge and control client for 19 installed design apps | One Rust bridge for 19 installed design apps: per-app auth adapters for their loopback JSON-lines control ports, AppImage open with token setup, headless -cli wrapper, Hermes plugin and skill. | https://github.com/Hermes-cli-rs/artbridge-rs | [stack-part.json](https://github.com/Hermes-cli-rs/artbridge-rs/blob/main/stack-part.json) | `890466f` |
| **[token-spend-rs](https://github.com/Hermes-cli-rs/token-spend-rs)** | token cost and spend analysis | Hermes records tokens per session, powerkit/mcomp/RTK each count their own savings, Claude Code sits in a subscription: nobody adds them up. One store, one report, one price table answer what usage costs, what was saved and what this month will cost. | https://github.com/Hermes-cli-rs/token-spend-rs | [stack-part.json](https://github.com/Hermes-cli-rs/token-spend-rs/blob/main/stack-part.json) | `8836590` |
| **[errfix-rs](https://github.com/Hermes-cli-rs/errfix-rs)** | report errors and fix them | Hermes errors are scattered across gateway.log, journald, desktop logs, plugins, config issues and doctor output, repeated hundreds of times; one deduplicated store, exact fast-path fixes with backup+verify, and an agent work order for the rest. | https://github.com/Hermes-cli-rs/errfix-rs | [stack-part.json](https://github.com/Hermes-cli-rs/errfix-rs/blob/main/stack-part.json) | `b6bb09c` |
| **[community-build-rs](https://github.com/Hermes-cli-rs/community-build-rs)** | community release loop: issues and build requests -> master brain plan -> PR -> release | Community bug reports, feature requests and build requests should reach a reviewed PR and a tagged release without hand bookkeeping: one scan (GitHub issues + errfix reports), one planner (the default Hermes profile / master brain), one gate set (fmt, clippy, test, doc), one PR and one release path, dry-run by default and never a push to main from build. | https://github.com/Hermes-cli-rs/community-build-rs | [stack-part.json](https://github.com/Hermes-cli-rs/community-build-rs/blob/main/stack-part.json) | `ec2e157` |
| **[lane-router-rs](https://github.com/Hermes-cli-rs/lane-router-rs)** | lane router: work category -> model chain, reasoning effort, fallback and picker | A unit of work should get the model and effort its kind of thinking needs; a rejected model falls to the next rung in that lane instead of stalling or silently downgrading, and one chain table keeps delegate_task, subagents and the picker in agreement. | https://github.com/Hermes-cli-rs/lane-router-rs | [stack-part.json](https://github.com/Hermes-cli-rs/lane-router-rs/blob/main/stack-part.json) | `4655f5f` |
| **[dag-run-rs](https://github.com/Hermes-cli-rs/dag-run-rs)** | DAG node runs: goal -> graph of nodes, parallel ready nodes, write-scope isolation, repair and verify | A big multi-part job should run end to end without the person driving it: the graph is validated (edges, cycle, one terminal verify node, disjoint write scopes per layer), ready nodes run in parallel, failures are repaired before reporting and the goal is checked by a separate node. | https://github.com/Hermes-cli-rs/dag-run-rs | [stack-part.json](https://github.com/Hermes-cli-rs/dag-run-rs/blob/main/stack-part.json) | `df674fe` |
| **[skill-router-rs](https://github.com/Hermes-cli-rs/skill-router-rs)** | skill router: index the shared skill library and route a task to the expert skills that fit | The shared library is too large to remember by name; the right expert skill should be found from the task text and loaded with skill_view, not guessed or skipped, and a pre_llm_call hint keeps it in front of the model. | https://github.com/Hermes-cli-rs/skill-router-rs | [stack-part.json](https://github.com/Hermes-cli-rs/skill-router-rs/blob/main/stack-part.json) | `f8b7023` |
| **[hermes-parity-rs](https://github.com/Hermes-cli-rs/hermes-parity-rs)** | parity agent group: capability snapshot, parity matrix across every Hermes version, per-version builder agents, check/build/release, timer | Every Hermes version (official Hermes desktop/CLI/mobile, Rust Hermes desktop/Android, hermes-tui-rs) is supposed to be equal, but capability gaps drift silently across six codebases. A standing group with one builder agent per surface, one evidence-based matrix and one timer turns parity into a measured, repeatable loop instead of a manual audit. | https://github.com/Hermes-cli-rs/hermes-parity-rs | [stack-part.json](https://github.com/Hermes-cli-rs/hermes-parity-rs/blob/main/stack-part.json) | `893b0d4` |
| **[hermes-backup-rs](https://github.com/Hermes-cli-rs/hermes-backup-rs)** | profile backup, verify and restore | Profiles are a live SQLite database plus scattered config and skills; hand copies tear WAL, leak .env/auth.json keys, and go unverified. One allowlisted backup with a secret fence, hash verification and an integrity-checked restore closes that. | https://github.com/Hermes-cli-rs/hermes-backup-rs | [stack-part.json](https://github.com/Hermes-cli-rs/hermes-backup-rs/blob/main/stack-part.json) | `ff7f8a5` |
| **[skill-review-rs](https://github.com/Hermes-cli-rs/skill-review-rs)** | skill revision review, approve, rollback, protect | Skills shape every later agent turn; silent changes alter behaviour without a visible diff. Exact-revision approval, deterministic diffs, a rollback that preserves replaced files and protection for pinned skills make skill changes reviewable and reversible. | https://github.com/Hermes-cli-rs/skill-review-rs | [stack-part.json](https://github.com/Hermes-cli-rs/skill-review-rs/blob/main/stack-part.json) | `a2b7a6b` |
| **[gateway-trust-rs](https://github.com/Hermes-cli-rs/gateway-trust-rs)** | gateway TLS pinning and credential hygiene audit | Remote gateways are reached over TLS with a deployment token; trusting any certificate hides substitution and a world-readable gateway.token or provider store hands the gateway to every local account. | https://github.com/Hermes-cli-rs/gateway-trust-rs | [stack-part.json](https://github.com/Hermes-cli-rs/gateway-trust-rs/blob/main/stack-part.json) | `aed12e8` |
| **[context-meter-rs](https://github.com/Hermes-cli-rs/context-meter-rs)** | chat context usage estimate and compaction planner | Chats fill the context window through a few giant tool results; a breakdown by kind plus ranked tool results says what to archive or truncate before the model starts failing. | https://github.com/Hermes-cli-rs/context-meter-rs | [stack-part.json](https://github.com/Hermes-cli-rs/context-meter-rs/blob/main/stack-part.json) | `276c6b7` |
| **[nedo-strix-rs](https://github.com/Hermes-cli-rs/nedo-strix-rs)** | GPU cloth and soft-body solver (NeDO) checks on the local Vulkan GPU | A solver is only useful if a user can see that it runs on their GPU and matches the reference; info, parity, profile and bench print the real adapter, tier, verdict and timings. | https://github.com/Hermes-cli-rs/nedo-strix-rs | [stack-part.json](https://github.com/Hermes-cli-rs/nedo-strix-rs/blob/main/stack-part.json) | `50d0067` |
| **[verified-core-rs](https://github.com/Hermes-cli-rs/verified-core-rs)** | argv decision core of the host-exec bridge, built in Rust and in Rattle | A command gate decides what runs; two builds of one small core, a fail-loud wire format and shared conformance vectors make any disagreement visible (the Rattle build is unproved, no theorem claimed). | https://github.com/Hermes-cli-rs/verified-core-rs | [stack-part.json](https://github.com/Hermes-cli-rs/verified-core-rs/blob/main/stack-part.json) | `aa82037` |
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
                                    ├─ community-build: issues + build requests → master brain → PR → release
                                    └─ bot-avatars (pending repo)
```

## Built by community, for community

Every part is open and every part takes contributions the same way — **fork → branch → pull
request**, CI gates, maintainer merge, automatic tagged release:

```sh
# fork on GitHub, then:
git clone git@github.com:<you>/<repo>.git && cd <repo>
git remote add upstream https://github.com/Hermes-cli-rs/<repo>.git
git switch -c feat/my-change
git commit -s -m "feat(scope): imperative summary"     # Conventional Commits + DCO sign-off
git push -u origin feat/my-change
gh pr create --repo Hermes-cli-rs/<repo> --base main --fill
```

- **Contributing:** [CONTRIBUTING.md](CONTRIBUTING.md) — branch names, Conventional Commits, DCO
  (`git commit -s`, no CLA form), the fmt/clippy/test/doc gates, licence MIT OR Apache-2.0, and
  how to run CI locally.
- **Templates:** every public part carries issue forms (bug report, feature request,
  **build request**), a PR template, [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) (Contributor
  Covenant 2.1), `SECURITY.md` and `docs/LABELS.md` (labels + `good first issue`).
- **CI on PRs:** `ci.yml` (fmt, clippy `-D warnings`, tests, doc, release build, CLI smoke),
  `audit.yml` (cargo audit) and `community.yml` (first-time-contributor welcome + Conventional
  Commit PR title check). Auto-merge, delete-branch-on-merge, issues and discussions are on.
- **Labels that route work:** `good first issue` for scoped starters, `help wanted` for open
  design, `build-request` for the community loop.

### The community release loop

Issues, feature requests and build requests are the input; a reviewed PR and the next version are
the output. The updater is [`community-build-rs`](https://github.com/Hermes-cli-rs/community-build-rs)
(`community-build` CLI, part 28 of the stack), driven by the default Hermes profile as the
**master brain** (`http://127.0.0.1:8642/v1`, model `hermes-agent`):

```mermaid
flowchart LR
    A[issue: bug / feature /<br/>build request] --> C[community-build scan]
    B[errfix reports] --> C
    C --> D[community-build plan]
    D --> E[master brain]
    E --> F[validated plan JSON]
    F --> G[community-build build --apply]
    G --> H[branch → write →<br/>fmt · clippy · test · doc]
    H --> I[commit -s → push → PR]
    I --> J[CI + review + squash merge]
    J --> K[community-build release --apply]
    K --> L[tag vX.Y.Z → release.yml<br/>artifacts + GitHub release]
```

```sh
community-build scan --repo Hermes-cli-rs/Hermes-Agent-Rs --json
community-build plan --repo Hermes-cli-rs/Hermes-Agent-Rs --from-issues 12,34
community-build build --plan <id> --dry-run --json     # then --apply
community-build release --repo Hermes-cli-rs/Hermes-Agent-Rs --bump patch   # then --apply
community-build status --json
```

Dry-run is the default; `build --apply` needs a clean checkout on `main`, runs the gates and
opens a PR (a red gate exits 2 before any commit); `release --apply` only bumps `Cargo.toml` +
`CHANGELOG.md`, pushes `main` and the annotated tag, and `release.yml` publishes. Full flow and
contracts: [HOW-IT-WORKS.md §2.15](HOW-IT-WORKS.md).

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

- [SETUP-PROMPT.md](SETUP-PROMPT.md) — the copy-paste prompt + numbered human steps for a new machine
- [PHONE-WALKTHROUGH.md](PHONE-WALKTHROUGH.md) — Android: developer options, USB + wireless debugging, APK, gateway, logs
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
- [Anthropic Claude Code](https://docs.anthropic.com/en/docs/claude-code) — the public docs and the leaked 2026-03-31 archive were read-only references for the clean-room `agent-cli-rs` and `config-ref-rs`; the Anthropic Messages API is what `agent-cli-rs` speaks. Thank you to Anthropic and the Claude Code team.

**Stack parts** (each is its own repo under the `Hermes-cli-rs` org)

| Part | What it does |
|---|---|
| [hermes-powerkit](https://github.com/Hermes-cli-rs/hermes-powerkit) | setup and control plane |
| [littlebit-hermes-rs](https://github.com/Hermes-cli-rs/littlebit-hermes-rs) | local skill runtime and tiny models |
| [lobby-multiplayer-rs](https://github.com/Hermes-cli-rs/lobby-multiplayer-rs) | multi-agent build board and group council |
| [free-council-rs](https://github.com/Hermes-cli-rs/free-council-rs) | free LLM tracker, key page and councils |
| [lobby-hub-rs](https://github.com/Hermes-cli-rs/lobby-hub-rs) | group-question HTTP hub |
| [hermes-tui-rs](https://github.com/Hermes-cli-rs/hermes-tui-rs) | terminal front-end |
| [researcher-loop-rs](https://github.com/Hermes-cli-rs/researcher-loop-rs) | free research worker feeding LittleBit |
| [audit-agent-rs](https://github.com/Hermes-cli-rs/audit-agent-rs) | repo and stack audit CLI |
| [powerkit-android](https://github.com/Hermes-cli-rs/powerkit-android) | one-click hub and Android app |
| [bot-avatars-rs](https://github.com/Hermes-cli-rs/bot-avatars-rs) | procedural + realistic-anime avatar generator |
| [platform-dev-rs](https://github.com/Hermes-cli-rs/platform-dev-rs) | multi-platform dev and emulation CLI + skills |
| [config-ref-rs](https://github.com/Hermes-cli-rs/config-ref-rs) | agent CLI (Claude Code) config interop and inspector |
| [license-guard-rs](https://github.com/Hermes-cli-rs/license-guard-rs) | licence policy check and licence-writing CLI + skill |
| [host-exec-rs](https://github.com/Hermes-cli-rs/host-exec-rs) | token-gated loopback host-command bridge |
| [agent-cli-rs](https://github.com/Hermes-cli-rs/agent-cli-rs) | clean-room agentic coding CLI |
| [imgrid-rs](https://github.com/Hermes-cli-rs/imgrid-rs) | image-grid cut/pack and text-to-PNG token-savings CLI + skill |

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
