# How the Hermes stack works together

This is the end-to-end map of the stack: every component and link, the real
data flows, the ports/files/config owners, the contracts, the failure modes,
and the evidence for every claim. Every factual statement below was checked
against code in the part repos or against real command/HTTP output on
2026-12-18. Anything not verified is marked **to verify**.

Parts and pinned commits at writing are in [`stack.json`](stack.json). Paths
below are relative to their part repo unless prefixed with `~`.

> Public-safety note: host-specific names, addresses, tokens and profile names
> are omitted on purpose; `~` and `<profile>` stand in for local values.

<img src="docs/stack.svg" width="1200" alt="How the Hermes Rust stack fits together: clients talk to the Hermes gateway; every part is its own Rust repo, pinned by hermes-stack">

**Git, CI and releases are standardised in [`GIT-STANDARD.md`](GIT-STANDARD.md).**
Every part repo follows it: `main` only, Conventional Commits, CI gates (fmt, clippy
`-D warnings`, `cargo test --locked`, release build), semver tag `vX.Y.Z` equal to
`Cargo.toml` on a green `main`, a `release.yml` that builds per-target artifacts plus
`SHA256SUMS`, GitHub release notes from `CHANGELOG.md`/`RELEASE_NOTES.md`, branch
protection on `main`, and the stack pins each part at a pushed `main` commit. Rule text
is SOUL #79 (releases) and #80 (git standard) in `hermes-powerkit/assets/SOUL.md`.

---

## Universal icons and agent images

Every app icon, PWA icon, favicon and agent image in the stack is derived from the same
reference drawing (`bot-avatars-rs/assets/reference-ink-crown.png`) — never hand-drawn per app:

- **App icons, PWA icons, favicons:** `bot-avatars app-icon [--ref IMG] --out DIR [--sizes N,N] [--favicon]`
  — tight head crop on a dark `#0b0b0f` rounded square with a subtle ring; writes Android mipmaps +
  adaptive foreground, `icon-1024..48.png`, `apple-touch-icon.png`, `hermes.png`, `icon.ico`,
  `icon.icns`, `favicon.ico`/`favicon-32.png`/`favicon.svg`.
- **Agent / profile portraits:** `bot-avatars install` / `sheet` (realistic-anime style by
  default) from the same reference drawing.

Generated this way: Hermes-Agent-Rs (Android, desktop, Windows, macOS PNGs), OG Hermes desktop
(`apps/desktop` icons), Jarvis VR PWA, LittleBit PWA, powerkit hub + Android, the Hermes-cli-rs
profile README, Demiurge. Any new app icon, favicon or agent image must come from that source via
that command.

---

## 1. Component map and every link

```text
Hermes Desktop (Electron) ─┐
Official mobile app ───────┤
Web dashboard / browser ───┘
        │  (chat, profiles, sessions, tools, plugins)
        ▼
Hermes Agent gateway + profiles
  hermes gateway run  (systemd user unit hermes-gateway.service)
  api_server callback  127.0.0.1:8642/p/<profile>/v1
  webapp / dashboard   :9120 (documented default)
  ├─ ~/.hermes/config.yaml, SOUL.md, AGENTS.md, state.db
  ├─ ~/.hermes/profiles/<profile>/{config.yaml,SOUL.md,skills/,state.db,cron/jobs.json}
  ├─ ~/.agents/skills/<category>/<name>/  (skills.external_dirs)
  ├─ ~/.hermes/plugins/<category>/<name>/plugin.yaml  (Hermes plugins)
  └─ ~/.hermes/desktop-plugins/<name>/plugin.js       (Desktop plugins)
        │
        ├── hermes-powerkit (CLI + egui): setup, doctor, new-profile, sync-souls,
        │     consolidate, littlebit-packs, littlebit-wire, verify-models,
        │     tokens off/on, stack-status, usage, knowledge
        ├── powerkit-hub :8788 (powerkit-android/hub, std-only Rust)
        │     └─ 12 fixed-argv actions -> hermes-powerkit / free-council / littlebit
        │     └─ powerkit-android app (native Rust/egui) + Hermes Desktop plugin
        ├── lobby-hub :8790 (lobby-hub-rs)
        │     └─ POST /ask -> installed `lobby group ask --json` (argv, no shell)
        │     └─ Hermes Lobby tab + Android Lobby Group screen
        ├── host-exec :8786 (host-exec-rs, loopback only)
        │     └─ token-gated POST /exec (fixed argv, allowlist, cwd jail, confirm, JSONL receipts)
        │     └─ Hermes plugin /hostexec + dashboard status/exec + Rust Hermes HostExec screen
        ├── jarvis-vr-rs: `jarvis` assistant core + WebSocket hub :7777 (protocol 1)
        │     └─ wake gate -> intent -> route -> reply (local voice action | OpenAI-compatible) -> TTS chunks
        ├── lobby-multiplayer-rs: board on :8787 + `lobby group ask`
        │     └─ parallel `hermes -p <profile> chat` -> ASK peer asks -> chair `default`
        │     └─ receipts ~/.local/share/lobby/group-receipts/
        ├── littlebit-hermes-rs: packs, compound, distill, multi seats, `serve` :11437
        │     └─ OpenAI-compatible seats :8081+ -> model.aliases.littlebit -> :8081/v1
        ├── free-council-rs: refresh, token page /t/<token>, seats sync, council
        │     └─ host unit example :37905 + daily timer -> `hermes send --to signal`
        ├── researcher-loop-rs: `research-worker` run/plan/teach/cron
        │     └─ digests + extractive JSONL -> littlebit distill/teach
        ├── audit-agent-rs: scan / repo / stack / taste
        ├── announce-rs: `announce` — new GitHub releases -> X (xurl) + LinkedIn outbox
        ├── bot-avatars-rs: realistic-anime PNG avatars (AI + procedural) + prompts + profile install
        └── platform-dev-rs: `platform-dev` CLI — doctor/targets, Android AVD+adb+NDK,
              Apple simctl/scaffold, Windows GNU/Wine, Linux QEMU/KVM VMs, 4 skills
```

Key links, with their evidence:

| Link | How it connects | Evidence |
|---|---|---|
| Desktop (Electron) → plugins | Native Desktop reads `~/.hermes/desktop-plugins/<name>/plugin.js` from its own disk (`desktopPluginsRoot` in Electron `fs-ipc.ts`) | `hermes-agent/hermes_cli/web_routers/desktop_plugins.py` docstring |
| Web dashboard → Desktop plugins | Browser tab asks the server bridge `GET /api/desktop-plugins/*`; same loader semantics (root, folders, `plugin.js`, `.hermes-package.json`; 16 MiB cap) | same file; `hermes-agent/tests/hermes_cli/test_webapp_desktop_plugins.py` |
| Desktop/mobile/dashboard → gateway | One host gateway (`gateway.multiplex_profiles: true`); inbound `api_server` callback `127.0.0.1:8642/p/<profile>/v1` | `hermes-gateway.service` unit; `hermes gateway status` output |
| Web dashboard / webapp | Hermes webapp serves on port `9120` unless set | `hermes-agent/hermes_cli/webapp_access.py` (docstring + `9120`) |
| Mobile app | `hermes-mobile-app-connector` plugin (`kind: platform`) provides mobile tools and is enabled in config | `~/.hermes/plugins/.../hermes-mobile-app-connector/plugin.yaml`; config `plugins.enabled` |
| Stack plugins → Hermes | Stack plugins live under `~/.hermes/plugins` (`powerkit/dashboard/manifest.json`, `lobby/dashboard/manifest.json`) and Desktop glue under `~/.hermes/desktop-plugins/{powerkit,lobby}/plugin.js` | install.sh of `lobby-hub-rs`; files present |
| powerkit → profiles/SOUL/skills | `setup`, `new-profile`, `sync-souls`, `consolidate`, `littlebit-packs` write under `~/.hermes` and `~/.agents/skills` | `hermes-powerkit/src/profiles.rs`, `src/setup.rs`, `src/themes.rs` |
| powerkit-hub → CLIs | Fixed argv actions (no request-supplied command text) call `hermes-powerkit`, `free-council`, `littlebit` | `powerkit-android/hub/src/main.rs` `ACTIONS` |
| lobby-hub → lobby | `POST /ask` validates JSON then runs the installed `lobby` binary with an argv list and `--json` | `lobby-hub-rs/README.md`; `lobby-hub --help`; `src/server.rs`, `src/validate.rs` |
| lobby → Hermes profiles | `lobby group ask` discovers `~/.hermes/profiles/*/SOUL.md`, scores, calls `hermes -p <profile> chat`, chairs with `default` | `lobby-multiplayer-rs/crates/lobby-cli/src/group.rs` |
| host-exec → host commands | Loopback bridge on `127.0.0.1:8786`; `POST /exec` with `X-Host-Exec-Token` runs a fixed argv list directly (no shell) after allowlist, path jail, forbidden-pattern and confirm checks; every call recorded as JSONL receipt | `host-exec-rs/src/server.rs`, `src/policy.rs`, `src/exec.rs`, `tests/bridge.rs`; `host-exec policy --json`; `curl :8786/health` |
| token-spend → local usage | `spend scan` reads Hermes `state.db` (all profiles), powerkit, mcomp (hook + run receipts), RTK, one-stack, gateway logs, researcher and optional OpenRouter credits into one idempotent SQLite store; `spend report` adds cost, savings, burn and budget alerts | `token-spend-rs/src/scan.rs`, `src/report.rs`, `src/savings.rs`, `src/store.rs`; `spend report --since 7d`; `spend savings --since 7d`; `spend chart --since 30d --json` |
| littlebit → profile alias | `littlebit-wire` writes `model.aliases.littlebit` (`model: littlebit`, `provider: custom`, `base_url: http://127.0.0.1:8081/v1`, `api_key: local`) + SOUL local-seat section | `hermes-powerkit/src/littlebit_wire.rs` |
| free-council → `~/.hermes/.env` | Key paste writes provider key to `~/.hermes/.env` with mode 0600; lookup checks default `.env` first, then a configured fallback profile | `free-council-rs/src/envfile.rs` (`ENV_MODE = 0o600`), `src/state.rs`, `src/server.rs` |
| free-council → profiles | `seats sync` creates `free-<provider>` Hermes profiles and copies the key into the profile `.env` (0600) | `free-council-rs/src/seats.rs` |
| researcher-loop → littlebit | `teach` rebuilds the researcher pack, stages the dataset and runs `littlebit distill build` | `researcher-loop-rs` `research-worker --help`; README |
| audit-agent → stack | `audit-agent stack` checks binaries, subcommands, hub `/health` (:8788, :8790), free-council page (:37905) and systemd user units | `audit-agent-rs/src/stack.rs` (`AUDIT_POWERKIT_HUB`, `AUDIT_LOBBY_HUB`, `AUDIT_FREE_COUNCIL` env overrides) |
| stack-sync → every part README | Reads `stack.json` + `POSITIONING.md` + `HOW-IT-WORKS.md`, writes `<!-- STACK:AUTO:START stack -->` blocks and the README parts table | `src/main.rs` |

---

## 2. Data flows, step by step

### 2.1 New profile: SOUL rules + focused skills + local pack

1. **Create the profile** — `hermes-powerkit new-profile NAME --purpose "..."`
   calls `profiles::create_profile` (`hermes-powerkit/src/profiles.rs:455`):
   - merges every profile's skills into the shared library
     `~/.agents/skills` and makes sure `skills.external_dirs` includes it
     (`sync_default_skills_at`, `ensure_default_sees_shared`);
   - runs `hermes profile create NAME --clone-from default --no-alias`, which
     copies config, `.env`, SOUL and skills from the default profile;
   - writes `profiles/NAME/SOUL.md` = default SOUL + a role section built from
     the purpose (`build_soul`), archiving any existing SOUL under `attic/`;
   - runs `hermes profile describe NAME --text ...`;
   - calls `littlebit_packs::build_for_profile` to build and verify a
     LittleBit pack for the profile (skipped cleanly when `littlebit` is not
     installed);
   - prints the next command (`hermes -p NAME chat`).
2. **SOUL rules** — the canonical default SOUL is
   `hermes-powerkit/assets/SOUL.md`; `hermes-powerkit setup` writes
   `~/.hermes/SOUL.md` (and `~/AGENTS.md` working rules). `hermes-powerkit
   sync-souls` rebases every profile's `SOUL.md` on the default (fills missing
   / upgrades auto-seeded templates; custom SOULs untouched). Profile roles,
   overlays and the `## Local seat — LittleBit` section are preserved.
3. **Focused skills** — `new-profile` clones the default profile's skills;
   `hermes-powerkit build-agents --apply` builds the role team from
   `assets/team.json` with focused skills per profile (old profiles archived,
   never deleted). `consolidate` merges skill libraries, files skills by
   category and folds `LESSONS.md` into skill bodies (CLI `--help`).
4. **Local pack** — `hermes-powerkit littlebit-packs` runs
   `littlebit packs from-profile <profile>` for the default and every kept
   profile; packs land under `~/.local/share/littlebit/packs/` and are checked
   by `littlebit packs verify` (`verify-models` = that plus per-profile
   status). `hermes-powerkit littlebit-wire --all` adds the alias and the
   local-seat SOUL section. The seat points at the first live seat from
   `littlebit multi status` (base `http://127.0.0.1:8081/v1`).

### 2.2 Group council (auto-select, effort, ASK, chair, receipts; until-done)

Entry points: `lobby group ask --question "..."` directly, or `lobby-hub`
`POST /ask` (mobile page, Hermes Desktop **Lobby** sidebar, web dashboard
**Lobby** tab, Android **Lobby Group** screen).

**Pushed behavior (verified in `lobby-multiplayer-rs` HEAD):**

1. **Inputs** — `lobby group ask --help` accepts `--question`, `--profiles`
   (list or `all`, default auto), `--users N` (default 1), `--max-profiles N`
   (0 = no cap), `--effort auto|low|medium|high`, `--hermes PATH`, `--timeout
   SECS` (default 300), `--dry-run`, `--no-chair`, `--json`, `--until-done`,
   `--done CRITERIA`, `--max-rounds N`, `--budget-tokens N`, `--digest-chars
   N`, `--fast`, `--max-seconds N`.
2. **Discovery and scoring** — reads `~/.hermes/profiles` with no LLM, indexes
   each profile's role and skill keywords (`MAX_SKILL_DEPTH = 6`, SKILL.md
   head 4096 bytes; `crates/lobby-cli/src/group.rs`).
3. **Auto-selection and effort** —
   - scale: `auto_global_effort(users, question)` is `low` for 1 user,
     `medium` for 2-3, `high` for 4+, stepped up one level when the question
     contains a complex word (`COMPLEX_WORDS` in `group.rs`);
   - selection count scales with `users` (`min(total, users + 2)` documented
     at `group.rs:574`) and is capped by `--max-profiles`; `--effort` caps the
     global effort;
   - per-profile effort tiers: top profile `high`, next two `medium`, rest
     `low`, capped by the global effort (`group.rs` doc header + selection
     code).
4. **Parallel calls** — selected profiles run in parallel through
   `hermes -p <profile> chat` with argv only (no shell); `--dry-run` prints the
   plan and makes no calls (verified by `--help`).
5. **Peer asks** — answers may end with `ASK <profile>: <question>`; the
   parser accepts only the last non-empty line; routing is bounded by
   `MAX_PEER_ASKS = 2` per original answer and `MAX_HOPS = 2`
   (`group.rs:26,28`, prompt line 741, parser line 756).
6. **Chair** — the `default` profile is the chair (and is not a responder):
   it synthesizes the selected answers, credits key points, states
   disagreement plainly and is told not to claim consensus or invent facts
   (`build_chair_prompt`, `group.rs`). `--no-chair` skips this step.
7. **Receipt** — every run writes a non-overwriting receipt under
   `~/.local/share/lobby/group-receipts/<ts>-<nonce>.json` (`receipts_dir()`,
   `write_receipt()`); `lobby-hub` shows the plan, answers, verdict and
   receipt path, and lists the last five receipts via `/api/receipts`.
8. **lobby-hub validation** — `POST /ask` body ≤ 16 KiB
   (`src/server.rs:17`), question ≤ 4000 chars (`src/validate.rs:5`), profile
   names restricted to `^[a-z0-9_-]+$`, users 1–64, optional `--token` gate on
   every route except `/health` (`--help`; README). It calls the installed
   `lobby` binary with argv only, never a shell.

**Until-done mode (VERDICT / GAPS / NEXT, digest brief, caps):** implemented in
the pushed `lobby group ask`:

- `--until-done` loops rounds until the chair verdict is `DONE` or a cap is hit;
  `--done "ACCEPTANCE CRITERIA"` supplies criteria and implies `--until-done`.
- Defaults: `--max-rounds 4` (`DEFAULT_MAX_ROUNDS`), `--digest-chars 1200`
  (`DEFAULT_DIGEST_CHARS`), `--max-seconds 600` (`DEFAULT_MAX_SECONDS`),
  `--budget-tokens 0` (no token cap).
- `--fast` caps selected profiles at `FAST_MAX_PROFILES = 3`, caps effort at
  medium and uses one round unless `--until-done` is set.
- The chair sees at most `CHAIR_TOTAL_CAP = 12_000` characters across answers.
- Chair prompt adds `GOAL`, `ACCEPTANCE CRITERIA`, a compact shared brief/digest
  and a strict trailer: `VERDICT: DONE|CONTINUE`, `GAPS:` bullets, `NEXT:`
  bullets (parsed by `parse_verdict`; `DONE` requires `GAPS: none`, `NEXT:
  none`). Gaps feed the next round; `DONE` short-circuits; caps stop the loop.
- Receipts (`--json` output and the receipt file) report rounds, stop reason,
  per-round ms, selected profiles and estimated-token savings
  (`compute_savings`), plus the receipt path.
  Verified in `crates/lobby-cli/src/main.rs` (`GroupAskArgs`), `group.rs`
  constants 30-40, `parse_verdict`, `compute_savings`; see ledger row 12.

### 2.3 Tiny models: build → compound → distill → multi-seat → profile alias

1. **Build packs** — `littlebit packs from-profile <profile>` turns a Hermes
   profile's focused skills into a verified pack (`--name`, `--out`, `--force`
   available); `littlebit packs verify` checks structure, ABSTAIN boundary,
   tool allowlist and untrained abstain. `littlebit packs create` makes a
   custom pack template; `littlebit packs list` shows packs and counts.
2. **Compound** — `littlebit compound build --name NAME --packs A,B` merges
   two or more **verified** packs with dedupe and savings accounting;
   `compound list` lists sources/counts; `compound verify` checks invariants;
   `compound quant-estimate` estimates dataset tokens and GGUF size.
3. **Distill** — `littlebit distill build --out FILE` builds a ChatML JSONL
   training dataset from Hermes `state.db`, packs, teacher files and
   curriculum (`--scope all|parts|focused`, `--no-curriculum`,
   `--max-conversations` default 300); `distill traces` exports scrubbed
   visible turns as calibration traces.
4. **Multi-seat runtime** — `littlebit multi start --seat NAME=MODEL[:PORT]`
   runs several tiny models on auto-picked free ports from `8081` upward,
   recording state in `seats.json` under the LittleBit root
   (`~/.local/share/littlebit/seats.json`; `--state-dir` overrides).
   `multi status [--json]`, `multi plan`, `multi stop` manage them. Each seat
   is an OpenAI-compatible endpoint (`/v1`). `littlebit runtime start|stop`
   handles a single llama-server. `littlebit serve` exposes the
   mission-control hub on `127.0.0.1:11437` (`/api/health`, `/api/status`,
   `/api/hardware`, `/api/reflex/*`, `/api/packs/verify`, `/api/chat_proxy`).
5. **Profile alias** — `hermes-powerkit littlebit-wire --all` sets
   `model.aliases.littlebit` to `{model: littlebit, provider: custom,
   base_url: http://127.0.0.1:8081/v1, api_key: local}` and appends the
   `## Local seat — LittleBit (every task)` SOUL section. `verify-models`
   gates the stack on verified packs.
6. **Abstain-first** — the runtime matches prompts against a competence
   ledger; an untrained skill refuses with `no_matching_skill` or
   `muscle_memory_untrained`. Only a training result makes a skill mastered
   (README: above 5 trained examples and a 0.80 eval pass rate).

### 2.4 Free council: refresh, key paste, phone page, daily Signal

1. **Refresh** — `free-council refresh` fetches OpenRouter `:free` models,
   merges the curated free-tier providers, diffs against state and writes
   `~/.hermes/free-council/state.json` and `today.md` (README; `src/model.rs`,
   `src/state.rs`).
2. **Phone page** — `free-council serve` (default `--port 8787 --bind
   127.0.0.1`; host service example uses `--port 37905 --bind 0.0.0.0
   --token <redacted>`) prints `http://<bind>:<port>/t/<token>` and accepts
   only that token path. Every other route answers 404 (`src/server.rs`
   `matches_token_path` tests). The page shows today's suggestions, sign-up
   links and API-key forms.
3. **Key paste** — `POST /t/<token>/key` writes the pasted key into
   `~/.hermes/.env` with mode `0600` (`ENV_MODE = 0o600`, `src/envfile.rs`),
   replies `saved PROVIDER_API_KEY ending ...abcd` and never logs the value
   (README; `src/server.rs`). Key lookup checks `~/.hermes/.env` first, then a
   configured fallback profile's `.env`.
4. **Seats** — `free-council seats list` shows ready seats (key present or
   keyless endpoint); `seats sync` creates one Hermes profile per ready seat
   named `free-<provider>` via `hermes profile create free-<id> --no-skills
   --no-alias` and copies the key into that profile's `.env` (0600)
   (`src/seats.rs:197-216`).
5. **Council** — `free-council council QUESTION [--context FILE]
   [--max-seats N] [--timeout SECS] [--json] [--until-done] [--done CRITERIA]
   [--max-rounds N] [--budget-tokens N] [--digest-chars N] [--max-seconds N]`
   asks every ready seat in parallel; a 429/404/500/empty falls through to the
   next free model id; every attempt is written to a timestamped receipt under
   `~/.hermes/free-council/receipts/`; fewer than two answers prints
   `SINGLE-MODEL`, otherwise a deterministic synthesis. `--json` prints the
   receipt with metrics; `--until-done` loops rounds on the chair verdict
   (`parse_verdict` in `src/council.rs`) until `VERDICT: DONE` or a cap
   (`--max-rounds` default 4, `--budget-tokens`, `--max-seconds` default 600,
   `--digest-chars` default 1200).
6. **Daily Signal nudge** — `free-council daily` refreshes and prints today's
   new suggestions. The documented delivery is `hermes send --to signal "..."`
   or `hermes cron create '0 9 * * *' "Run free-council daily" --deliver
   signal` (README lines ~199-201; docs/MANUAL.md §5); messages must never
   contain key values. A host deployment example runs a `free-council-daily`
   timer at 09:00 that calls `free-council daily` and then
   `hermes -p default send --to signal:<recipient>` through a shell wrapper.
   Exact delivery of a test message is **to verify** (not sent during this
   check).

### 2.5 Researcher loop: run → notes → dataset → teach → cron

1. **Plan** — `research-worker plan --topic "..."` expands a topic into 3-5
   search queries with a free LLM seat (keyless OVHcloud, OpenRouter free when
   a key exists, then the `free-council` CLI) and falls back to deterministic
   queries on failure; writes `plan.json`.
2. **Run** — `research-worker run --topic "..." --per-source N` queries nine
   free sources (BluePages free-priced skills, arXiv, OpenAlex, Semantic
   Scholar, Crossref, PubMed, Hugging Face, GitHub, Wikipedia), dedupes by
   DOI/URL hash, and writes:
   - `~/.local/share/researcher-loop/library/<date>/digest.md`
   - `~/.local/share/researcher-loop/library/<date>/items/<source>-<id>.md`
   - `~/.local/share/researcher-loop/datasets/researcher-<date>.jsonl`
     (rows carry `instruction`, `context`, `response`, `source_url`,
     `provenance: extractive`, ChatML `messages`).
3. **Teach** — `research-worker teach --profile researcher` rebuilds the
   researcher LittleBit pack, stages the dataset and runs `littlebit distill
   build`.
4. **Schedule** — `research-worker cron install` creates the token-free Hermes
   cron job `researcher-free-loop` in
   `~/.hermes/profiles/researcher/cron/jobs.json` and enables the systemd user
   timer `researcher-loop.timer`. Host timer observed: `07:45` daily →
   `researcher-loop.service` → a wrapper script running `research-worker run`,
   then `research-worker teach`, then printing the digest.

### 2.6 Token switch ON / OFF

- `hermes-powerkit tokens status` shows the switch state and current
  provider/model/base_url; it also notes Hermes has no native token/spend cap
  key (verified output).
- `tokens off [--profile NAME] [--mode local|off] [--local-url URL]
  [--local-model ID]` (`hermes-powerkit tokens off --help`; module doc in
  `src/tokens.rs`):
  - snapshots the profile's `model` section into
    `~/.hermes/attic/model-backup-<ts>.json`;
  - writes a marker at `~/.hermes/token-switch.json`;
  - points the profile at a local endpoint (`model.aliases.local` when it
    exists, otherwise `http://127.0.0.1:8081/v1`, model `local`) or, with
    `--mode off`, at the dead loopback `http://127.0.0.1:9/v1`;
  - clears `fallback_providers` and redirects/clears explicit
    delegation/auxiliary provider pins while OFF.
- `tokens on` restores every backed-up section byte-for-value and removes the
  OFF record.

### 2.7 Theme / plugin load and gateway restart

- **Theme** — `hermes-powerkit themes install [--profile NAME | --all]
  [--dry-run]` (`src/themes.rs`) copies the bundled `hermes-purple` skin and
  dashboard theme to `<profile>/skins/hermes-purple.yaml` and
  `<profile>/dashboard-themes/hermes-purple.yaml`, then sets `display.skin`
  and `dashboard.theme` to `hermes-purple` only when missing, empty or
  `default` (any other value is left alone). Observed config:
  `display.skin: hermes-purple`, `dashboard.theme: hermes-purple`.
- **Plugins** — `hermes-powerkit setup` installs/enables Hermes plugins
  (`agent-checkpoint`, `docs-drift`, etc.) with `hermes plugins install` /
  `enable` (`src/setup.rs`); stack plugins live in `~/.hermes/plugins`:
  - dashboard tabs: `lobby/dashboard/manifest.json` (`/lobby`, after kanban),
    `powerkit/dashboard/manifest.json` (`/powerkit`, after skills);
  - Desktop glue: `~/.hermes/desktop-plugins/{lobby,powerkit}/plugin.js`;
  - config `plugins.enabled` lists them and `plugins.auto_apply: true` opts
    into unattended plugin updates (`hermes-agent/hermes_cli/plugins_cadence.py`).
- **Gateway** — the host runs `hermes gateway run` as
  `hermes-gateway.service`. `hermes gateway restart` restarts the service;
  `hermes gateway status` reports the default-profile multiplexer and the
  inbound callback URL. Desktop plugins are read from disk (Electron) or via
  `/api/desktop-plugins/*` (webapp); the exact cache/hot-reload semantics for
  a plugin edited on disk (whether a gateway restart or UI reload is required)
  is **to verify** — the restart command is verified, the cache layer is not.

### 2.8 YOLO: `approvals.mode: "off"`

- Observed in `~/.hermes/config.yaml`: `approvals: mode: "off"`.
- Hermes config schema lists the choices `manual`, `smart`, `off`
  (`hermes-agent/hermes_cli/web_server_config.py:145`).
- `hermes approvals test -- <command>` dry-runs the real approval guards
  (hardline blocklist, user `approvals.deny` rules, dangerous-pattern
  detection, allowlist, yolo/off bypass) and exits 0 allow / 2 ask / 3 deny
  (`hermes approvals test --help`). `approvals_test.py` comments say the
  yolo/`approvals.mode: off` bypass fires after the hardline and user-deny
  guards; `approvals.deny` is still enforced.
- SOUL rule 63 makes YOLO the policy: act without waiting for approval while
  still obeying security/privacy/scope rules and never touching secrets.

### 2.9 Audit scan

- `audit-agent scan PATH... [--report FILE]` (several repos in parallel),
  `audit-agent repo PATH`, `audit-agent stack [--json]`,
  `audit-agent taste PATH [--llm]` (`audit-agent --help`).
- Per repo it checks build gates (`cargo fmt`, clippy, test, rustdoc, release
  build), non-Rust logic, secrets/privacy, license, git/CI hygiene, docs and
  optional free-LLM taste review; prints a score out of 100, PASS/FAIL per
  category and `file:line` findings with one-line fixes; exit code is non-zero
  when any category fails.
- `audit-agent stack` checks installed binaries, subcommands, hub `/health` on
  `:8788` and `:8790`, the free-council page on `:37905`, and systemd user
  units (`src/stack.rs`; overrides `AUDIT_POWERKIT_HUB`, `AUDIT_LOBBY_HUB`,
  `AUDIT_FREE_COUNCIL`).

### 2.10 Bot avatars (pending part)

- Local crate metadata: `bot-avatars-rs` — "Ink-style bot avatar generator:
  procedural PNG portraits, AI prompt templates and Hermes profile install",
  binary `bot-avatars`, repo URL `Hermes-cli-rs/bot-avatars-rs`.
- At writing `gh repo view Hermes-cli-rs/bot-avatars-rs` returns "Could
  not resolve to a Repository", so it is **not** a submodule; `stack.json`
  lists it with `"status": "pending"`. Its CLI surface and profile-install
  flow are **to verify** once the repo is published.

### 2.11 Cross-part live update (`stack-sync`)

- Canonical sources: `stack.json`, `POSITIONING.md` (excerpt between
  `<!-- EXCERPT:START -->` and `<!-- EXCERPT:END -->`), `HOW-IT-WORKS.md`.
- `stack-sync apply` rewrites `<!-- STACK:AUTO:START stack -->` ...
  `<!-- STACK:AUTO:END stack -->` in every live part README (why-better
  excerpt, live parts table, HOW-IT-WORKS link, stack version, self-description
  line) and the `parts` table in this README; it inserts the block before
  `## About` when missing and preserves the rest of the README.
- `stack-sync check` exits non-zero on drift: `stack-part.json` required
  fields differ from the manifest `self` mirror, gitlink / checked-out HEAD /
  pushed `HEAD` (remote `git ls-remote`) disagree, `stack.json`
  `submodule_sha` disagrees, a docs ref or canonical file is missing, or a
  README lacks the generated markers.
- `stack-sync watch --interval 60` runs apply + check on a loop; the
  `hermes-stack-sync.timer` user timer runs
  `stack-sync apply --quiet && stack-sync check --quiet` every 5 minutes
  (`deploy/systemd/user/`); CI job `stack-sync check` runs on push/PR.

### 2.12 Platform dev + emulation (`platform-dev-rs`)

- `platform-dev doctor [--json]` and `platform-dev targets [--json]` report what is installed on
  this host: Android SDK (adb, emulator, avdmanager, sdkmanager, NDK, build-tools, system images,
  AVDs), Apple Xcode tools (macOS only; `available: false` + reason elsewhere), rustup
  `x86_64-pc-windows-gnu` + mingw gcc/ld + Wine + QEMU, QEMU/KVM + flatpak + appimagetool +
  systemctl (`platform-dev-rs/src/android.rs`, `apple.rs`, `windows.rs`, `linux.rs`, `doctor.rs`).
- Android: `android list-avds|devices|boot|install|logcat|shot|shell|ndk-env|gradle|scrcpy`
  shell out to `emulator`/`adb`/`./gradlew`/`scrcpy` with fixed argv; `boot` waits for
  `adb -s emulator-<port> shell getprop sys.boot_completed` = 1; `shot` uses
  `adb exec-out screencap -p` and checks the PNG signature; `ndk-env` exports NDK clang wrappers
  for `aarch64-linux-android` (and armv7/x86_64/i686).
- Apple: `apple sim list|boot|screenshot|install|launch|shutdown` run `xcrun simctl` only on
  macOS; on Linux they print the reason and exit 3. `apple scaffold ios-swiftui|macos-swiftui|
  swift-cli|c` writes sources on any host.
- Windows: `windows setup-gnu [--install]` checks/adds the rustup target and reports the mingw
  linker gap; `windows cross` runs `cargo build --target x86_64-pc-windows-gnu [--release]`;
  `windows run-wine` runs `wine`.
- Linux: `linux vm list|create|run|check` manages qcow2 disks in `~/.local/share/platform-dev/vms`
  and launches `qemu-system-x86_64` with `-enable-kvm -cpu host` when `/dev/kvm` is writable.
- Skills: `skills/<platform>/SKILL.md` are embedded (`include_str!`); `platform-dev skill print
  android|apple|windows|linux` prints them; `install.sh` installs the binary to
  `~/.local/bin/platform-dev` and copies the four skills to
  `~/.agents/skills/engineering/platform-dev/<platform>/SKILL.md`.
- Exit codes: 0 ok, 1 runtime failure, 2 usage, 3 not supported on this host. `cargo test --locked`
  (30 unit + 19 integration) and CI gates in `platform-dev-rs/.github/workflows/ci.yml`.

### 2.13 Assistant core + VR client protocol (`jarvis-vr-rs`)

- `jarvis classify "what battery is my headset on?"` runs the regex intent classifier and
  route table with no network (`src/intent.rs`, `src/route.rs`); `jarvis routes` prints the six
  routes and the capability each needs (`local`, `provider`, `builder`, `headset`).
- `jarvis chat [--mock] [--hands-free]` applies the hands-free wake gate (wake word, 12 s
  follow-up after speaking, echo guard; `src/wake.rs`), answers local voice commands with an
  `action`, calls an OpenAI-compatible brain when `JARVIS_BRAIN_URL` + `JARVIS_BRAIN_MODEL` are
  set (`src/brain.rs`, `POST {url}/chat/completions`), and returns honest local text for
  `game.build` / `device.headset`, which this MVP does not implement (`PARITY.md`).
- `jarvis serve --port 7777 --token T` speaks protocol 1 over WebSocket at `/ws`: `hello` ->
  `client`, `say` / `utterance` -> `transcript` -> `intent` -> `reply` (`chunks` are TTS units)
  -> `listening idle`; `spoke` opens the follow-up window; wrong or missing token is HTTP 401
  (`src/server.rs`, `src/protocol.rs`, `docs/PROTOCOL.md`). `jarvis probe <url> --say ...` is
  the reference client used by the tests and `examples/demo.sh`.
- Tests: `cargo test --locked` = 56 unit + 15 CLI + 7 loopback WebSocket + 11 scripted-brain
  HTTP + 1 doctest; `sh examples/demo.sh` runs the offline demo end to end.

### 2.14 Announce new builds (`announce-rs`)

- `announce watch --dry-run` lists the owner's repos with `gh repo list`, takes each repo's
  latest non-draft release (`gh api repos/<owner>/<repo>/releases`, version-looking tag
  fallback when there are none) and prints the composed `repo + version + one-liner + link`
  post for every release not in `~/.local/share/announce/state.json`; it writes nothing.
- `announce watch` queues only releases that are new since the last run. With no state file it
  records a **baseline** of all current releases (`queued: false`) and queues nothing;
  `--announce-existing` queues current releases (pair with `--repo NAME`); `--public-only`
  drops private repos.
- `announce compose --repo NAME [--json]` prints the X text (`<= 280` chars, link kept) and the
  LinkedIn text (`<= 3000` chars, first body paragraphs); changelog-style bodies fall back to
  the repo description.
- `announce post --to all` delivers pending releases: X runs
  `xurl -X POST /2/tweets -d '{"text":"..."}'` and records `xurl:<id>` only when the response
  has `data.id`; LinkedIn appends a JSON line to `~/.local/share/announce/outbox.jsonl` and
  prints the manual step (`https://www.linkedin.com/feed/`) — nothing is sent to LinkedIn.
  HTTP 402 credits depleted or missing xurl auth is printed as `not posted: ...` and the
  release stays pending. Limits: `--max-posts` 3 per channel per run, `--min-gap` 30 s.
- `announce list [--json]` shows pending, posted and baseline entries. State writes are atomic;
  a corrupt state file is an error and is never overwritten.
- Tests: `cargo test --locked` = 27 unit + 17 CLI integration tests with fake `gh` and `xurl`
  shims (`tests/cli.rs`).

### 2.15 Community loop: issue or build request → master brain → PR → release (`community-build-rs`)

**Built by community, for community.** Every public part takes the same input path, and the loop
is one Rust CLI (`community-build`) around the default Hermes profile ("master brain").

```mermaid
flowchart LR
    A[issue: bug / feature /<br/>build request] --> C[community-build scan]
    B[errfix reports] --> C
    C --> D[community-build plan]
    D --> E[master brain<br/>:8642/v1 · hermes-agent]
    E --> F[validated plan JSON]
    F --> G[community-build build --apply]
    G --> H[branch feat/… → write →<br/>fmt · clippy · test · doc]
    H --> I[commit -s → push → PR]
    I --> J[ci.yml + audit.yml +<br/>community.yml]
    J --> K[maintainer squash-merge]
    K --> L[community-build release --apply]
    L --> M[chore(release): vX.Y.Z<br/>tag vX.Y.Z]
    M --> N[release.yml artifacts +<br/>GitHub release]
```

- **Signal:** `community-build scan --repo Hermes-cli-rs/<repo> --json` reads open issues with
  `gh issue list -R <repo> --state open --json number,title,body,labels,author,url,createdAt`
  and open local reports from `~/.local/share/errfix/reports.json`; the merged, sorted list is
  written atomically to `~/.local/share/community-build/signals.json`.
- **Plan:** `community-build plan --repo R --from-issues 12,34 [--local] [--note TEXT]` posts the
  selected signals plus a JSON-only system contract to the master brain
  (`COMMUNITY_BUILD_BRAIN_URL`, default `http://127.0.0.1:8642/v1`; key `COMMUNITY_BUILD_BRAIN_KEY`
  or `API_SERVER_KEY` in `~/.hermes/.env`; model `COMMUNITY_BUILD_MODEL`, default `hermes-agent`,
  the id `/v1/models` lists — `default` is rejected with `unknown_execution`). The reply is
  stripped of fences, parsed, validated (`plan::validate`: branch prefix from GIT-STANDARD,
  repo-relative paths only, no `..`/`.git`, content < 400 kB, bump in `none|patch|minor|major`)
  and saved as `~/.local/share/community-build/plans/<id>.json`.
- **Build:** `community-build build --plan <id> --workdir <checkout> --apply` refuses a dirty
  worktree or a branch other than `main`, creates the plan branch, writes only `create|update`
  changes with non-empty content, runs `cargo fmt --all`, `cargo fmt --all -- --check`,
  `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` and
  `cargo doc --locked --no-deps` (`RUSTDOCFLAGS=-D warnings`), commits
  `<type>(community): <title>` with `Refs: #N` and `Plan: <id>`, pushes and runs `gh pr create`.
  A red gate leaves the branch local, exits 2 and pushes nothing. Without `--apply` it prints
  `would_run` and changes nothing.
- **Release:** `community-build release --repo R --bump patch --apply` needs a clean tree on
  `main`, rewrites the first `version =` line in `Cargo.toml`, prepends a `CHANGELOG.md` section,
  commits `chore(release): vX.Y.Z`, pushes `main`, tags `vX.Y.Z` annotated and pushes the tag;
  the repo's `release.yml` checks the tag against `Cargo.toml`, builds the artifact + `SHA256SUMS`
  and publishes the GitHub release. Dry-run lists the steps.
- **State:** `~/.local/share/community-build/{state.json,signals.json,plans/}` (`state.json` keeps
  the last 500 `scan|plan|build|release` records); `community-build status --json` reads it.
- **Community contribution path (all public repos):** `CONTRIBUTING.md` (fork → branch → PR,
  Conventional Commits, DCO `git commit -s`, fmt/clippy/test/doc gates, MIT OR Apache-2.0),
  `CODE_OF_CONDUCT.md` (Contributor Covenant 2.1), `SECURITY.md`, issue forms
  (`bug_report.yml`, `feature_request.yml`, `build_request.yml`, `config.yml`),
  `PULL_REQUEST_TEMPLATE.md`, `docs/LABELS.md`, and `.github/workflows/community.yml`
  (first-time-contributor welcome comment + Conventional Commit PR title check). Repo settings:
  issues on, wiki off, discussions on, `allow_auto_merge`, delete branch on merge, labels
  `build-request` + `community`.
- **Proof (dry run):** `community-build scan --repo Hermes-cli-rs/Hermes-Agent-Rs --json` then
  `community-build plan --repo Hermes-cli-rs/Hermes-Agent-Rs --from-issues <n>` writes a plan and
  changes no repo; `community-build build --plan <id> --dry-run --json` lists the writes.
- **Tests:** `cargo test --locked` = 15 unit + 5 integration (mock master-brain HTTP server,
  `tests/mock_brain.rs`); CI runs fmt, clippy, test, doc, release build, CLI smoke on a scratch
  HOME, `sh -n install.sh`, plugin compile and a DCO sign-off job on PRs.

---

## 3. Ports, files, configs and owners

### Ports

| Port | Owner | Default bind / note | Health / contract |
|---|---|---|---|
| 8788 | `powerkit-hub` (`powerkit-android/hub`) | `--bind` / `--port` args; host unit binds `0.0.0.0` | `GET /health` returns `ok`; `/api/actions`, `/run/<id>`, `/api/run/<id>`, `/api/littlebit?status=1` |
| 8790 | `lobby-hub` (`lobby-hub-rs`) | `--bind` default `0.0.0.0`, `--port` default 8790 | `GET /health` JSON (`ok`, `service`, `version`, `lobby_group_available`, `lobby_binary`, `receipts_dir`, `host`, `port`) |
| 8786 | `host-exec` (`host-exec-rs`) | loopback only (`127.0.0.1` enforced), `--port` default 8786 | `GET /health` public JSON (`ok`, `service`, `version`, `bind`, `port`, `default_deny`, `allow_count`, `receipts_file`); `POST /exec`, `GET /receipts`, `GET /policy` need `X-Host-Exec-Token` |
| 7777 (default; only while `jarvis serve` runs) | `jarvis serve` (`jarvis-vr-rs`) | `--bind` default `127.0.0.1`, `--port` default 7777 | WebSocket protocol 1 at `/ws` (no HTTP health route; `jarvis probe ws://127.0.0.1:7777/ws --say hello` is the smoke test); token via `?token=` or `Authorization: Bearer`, non-loopback bind without a token is refused |
| 8787 | `lobby up` board (`lobby-multiplayer-rs`) | `--port 8787` in docs/quick start | `GET /lobby` page, `GET /api/events` SSE |
| 8787 (default) / 37905 (service example) | `free-council serve` | binary default `--port 8787 --bind 127.0.0.1`; host unit example uses `--port 37905 --bind 0.0.0.0 --token <secret>` | token path `/t/<token>`; every other route 404 |
| 11437 | `littlebit serve` (`littlebit-hermes-rs`) | `127.0.0.1` default host | `/api/health`, `/api/status`, `/api/hardware`, `/api/reflex/*`, `/api/packs/verify`, `/api/chat_proxy` |
| 8081+ | `littlebit multi` seats | first auto-picked free port from 8081; `seats.json` records actual ports | OpenAI-compatible `/v1`; alias default `http://127.0.0.1:8081/v1`. Collision warning: any other local server on 8081 blocks the seat — check `littlebit multi status --json` |
| 9120 | Hermes webapp / dashboard (gateway) | documented default "unless set" | Hermes Desktop workspace in a browser (`hermes webapp`); desktop-plugin bridge `/api/desktop-plugins/*` |
| 8642 | Hermes gateway `api_server` | loopback callback `http://127.0.0.1:8642/p/<profile>/v1` | reported by `hermes gateway status` |
| 8091 | `signal-cli` daemon HTTP (host-level, optional) | `127.0.0.1` | used by Hermes Signal delivery; not a stack part |
| Tailscale | private overlay (optional) | tailnet address; `webapp.public_url` is an HTTPS tailnet URL in config | lets the phone reach the hub pages privately without exposing them publicly |

### Files, configs and owners

| Path | Owner / writer | What it is |
|---|---|---|
| `~/.hermes/config.yaml` (0600) | Hermes; powerkit `tokens`, `themes`, `littlebit-wire` edit keys | profile config: model, aliases, plugins, webapp, dashboard, gateway, approvals |
| `~/.hermes/SOUL.md` | `hermes-powerkit setup` from `assets/SOUL.md` | default profile rules + environment (rules 1–70) |
| `~/AGENTS.md` | `hermes-powerkit setup` | working rules for new projects |
| `~/.hermes/profiles/<name>/` | Hermes + `hermes-powerkit new-profile` / `sync-souls` | `SOUL.md`, `config.yaml`, `skills/`, `state.db`, `cron/jobs.json`, `assets/`; profile dir 700, SOUL/config/.env 600 |
| `~/.hermes/.env` (0600) | user / `free-council` key paste | provider API keys; looked up first by `free-council` |
| `~/.hermes/free-council/{state.json,today.md,seats.json,serve-token,receipts/}` | `free-council` | refresh state, daily digest, seat resolution, page token, council receipts |
| `~/.hermes/token-switch.json` | `hermes-powerkit tokens off/on` | marker: state + per-profile OFF record |
| `~/.hermes/attic/model-backup-<ts>.json` | `hermes-powerkit tokens off` | byte-for-value model config backup |
| `~/.hermes/skins/<theme>.yaml`, `~/.hermes/dashboard-themes/<theme>.yaml` | `hermes-powerkit themes install` | skin and dashboard theme files |
| `~/.hermes/plugins/<category>/<name>/plugin.yaml` | Hermes / part installers | Hermes plugins (agent-checkpoint, docs-drift, hermes-mobile-app-connector, lobby, powerkit) |
| `~/.hermes/desktop-plugins/{lobby,powerkit}/plugin.js` | `lobby-hub-rs` / `powerkit-android` glue | Desktop (Electron) sidebar pages |
| `~/.hermes/plugins/{lobby,powerkit}/dashboard/manifest.json` | part installers | web dashboard tabs (`/lobby`, `/powerkit`) |
| `~/.hermes/state.db` and `~/.hermes/profiles/*/state.db` | Hermes | session token/cost data read by `hermes-powerkit usage` and `littlebit distill build` |
| `~/.agents/skills/<category>/<name>/SKILL.md` | `hermes-powerkit consolidate` / `new-profile` | shared skill library (`skills.external_dirs`) |
| `~/.local/share/littlebit/packs/` | `littlebit packs from-profile`, `hermes-powerkit littlebit-packs` | per-profile verified packs (`<slug>.json` + `<slug>/skills/`) |
| `~/.local/share/littlebit/seats.json` | `littlebit multi start/stop` | multi-seat runtime state (`--state-dir` overrides) |
| `~/.local/share/community-build/{state.json,signals.json,plans/}` | `community-build` | community signals, validated plans and the last 500 scan/plan/build/release records |
| `~/.local/share/lobby/group-receipts/` | `lobby group ask` | one JSON receipt per group run |
| `~/.local/share/researcher-loop/{library,datasets}/` | `research-worker` | dated digests, per-item notes, extractive JSONL datasets |
| `~/.local/bin/<binary>` | part `install.sh` | `hermes-powerkit`, `littlebit`, `lobby`, `lobby-hub`, `free-council`, `hermes-tui`, `research-worker`, `audit-agent`, `powerkit-hub`, `host-exec`, `stack-sync` |
| `~/.local/share/spend-rs/usage.db` + `~/.config/spend-rs/config.json` | `spend scan` / first `spend report` | SQLite store (records, savings, refs, meta, idempotent by source+id) and budget caps (`daily_usd`, `monthly_usd`, `warn_pct`) |
| `~/.config/hermes-hubs/host-exec.{token,allow}` + `host-exec-receipts.jsonl` | `host-exec serve` | 0600 loopback token, default-deny allowlist (7 commands), JSONL receipts for every `/exec` call |
| `~/.config/systemd/user/*.service|.timer` | installers | `powerkit-hub`, `lobby-hub`, `host-exec`, `free-council-serve`, `free-council-daily.timer`, `researcher-loop.timer`, `hermes-gateway`, `hermes-stack-sync.timer` |

---

## 4. Contracts

### CLI binaries and machine-readable flags

| Binary | Owner | Key commands | JSON / exit contract |
|---|---|---|---|
| `hermes-powerkit` | hermes-powerkit | `setup`, `doctor`, `new-profile`, `build-agents`, `sync-souls`, `consolidate`, `littlebit-packs`, `littlebit-wire [--all] [--dry-run] [--json]`, `verify-models`, `themes install`, `tokens off|on|status`, `stack-status [--json]`, `usage`, `knowledge`, `gui` | `stack-status --json`; `littlebit-wire --json`; non-zero on failed steps |
| `littlebit` | littlebit-hermes-rs | `packs verify|from-profile|create|list`, `reflex evaluate`, `ledger`, `compound build|list|verify|quant-estimate`, `distill build|traces`, `multi start|status|stop|plan`, `runtime start|stop|status`, `serve`, `doctor` | `multi status --json`, `compound list --json`, `reflex evaluate` output; abstain reasons |
| `lobby` | lobby-multiplayer-rs | `up`, `work`, `group ask --question ... [--json] [--dry-run]` | `group ask --json`; receipts in `~/.local/share/lobby/group-receipts/` |
| `lobby-hub` | lobby-hub-rs | `--bind`, `--port`, `--token`, `--timeout`, `--lobby-bin`, `--receipts-dir`, `--profiles-dir` | HTTP JSON; argv-only call to `lobby` |
| `host-exec` | host-exec-rs | `serve [--port --token-file --allow-file --receipts-file --bind]`, `call [--cwd --timeout-ms --confirm] -- ARGV...`, `status [--json]`, `policy [--json]`, `receipts [--limit] [--json]` | `/exec` JSON `{ok,exit_code,stdout,stderr,receipt_id}`; policy refusal exit 2; remote exit code preserved; loopback only |
| `spend` | token-spend-rs | `scan [--json] [--offline]`, `report [--since 1d|7d|30d|12h|YYYY-MM-DD] [--by model|provider|profile|session|day|source] [--json]`, `savings [--since] [--json]`, `chart [--since] [--json]`, `prices [--json] [--prices FILE]`, `live`, `gui` | text report + JSON with `totals`, `daily`, `by_*`, `top_sessions`, `savings{sources[], totals}`, `chart{days[], daily/cumulative spend, cumulative savings}`, `subscription`, `burn`, `budget`, `sources_last_scan`; exit 3 on budget breach |
| `jarvis` | jarvis-vr-rs | `chat [--json] [--hands-free] [--mock]`, `classify [--json]`, `speech [--json]`, `routes [--json]`, `brain show|check`, `serve [--bind --port --token]`, `probe URL [--say --hands-free --token --json]` | `chat`/`classify`/`speech` JSON per line; WS protocol 1 frames; exit 0 ok, 1 runtime/auth/config error, 2 usage; offline unless `JARVIS_BRAIN_URL` is set |
| `free-council` | free-council-rs | `refresh`, `daily`, `serve`, `seats list|sync`, `council "Q" [--max-seats N] [--timeout S]` | prints `SINGLE-MODEL` unless 2+ seats answer; receipts |
| `hermes-tui` | hermes-tui-rs | `-p PROFILE`, `--resume latest`, `--hermes PATH`, `--no-stack`, `--theme` | spawns `hermes ... --format stream-json`; stack panel |
| `research-worker` | researcher-loop-rs | `run`, `plan`, `teach`, `cron install` | JSONL datasets with `provenance: extractive`; `source_url` |
| `audit-agent` | audit-agent-rs | `scan PATH... [--report FILE]`, `repo PATH`, `stack [--json]`, `taste [--llm]` | non-zero when any category fails; `stack --json` |
| `platform-dev` | platform-dev-rs | `doctor [--json]`, `targets [--json]`, `android ...`, `apple ...`, `windows ...`, `linux vm ...`, `skill list|print <platform>` | JSON for doctor/targets/list-avds/devices/ndk-env/sim list/setup-gnu/vm list/check/skill list; exit 0 ok, 1 fail, 2 usage, 3 unsupported on host; no HTTP listener |
| `powerkit-hub` | powerkit-android | `--bind`, `--port`, `--list-actions` | `/api/actions` tab-separated; `/health` = `ok` |
| `stack-sync` | hermes-stack | `check`, `apply`, `watch [--interval N]`, `--root DIR`, `--quiet`, `--no-remote` | `check` exits non-zero on drift; `watch` loops |
| `announce` | announce-rs | `watch [--repos-file] [--owner] [--repo]... [--public-only] [--dry-run] [--baseline] [--announce-existing]`, `compose --repo R [--json]`, `post --to x\|linkedin\|all [--dry-run] [--max-posts] [--min-gap]`, `list`; global `--json`, `--state FILE` | state `~/.local/share/announce/state.json` (atomic), outbox `outbox.jsonl` next to it; X success = `data.id` via xurl, failures printed and stay pending; exit 0 ok, 1 failed delivery/error, 2 usage |
| `community-build` | community-build-rs | `scan [--repo OWNER/NAME]... [--local-only] [--json]`, `plan --repo R --from-issues N,N [--local] [--note TEXT] [--json]`, `build --plan ID [--workdir DIR] [--apply] [--dry-run] [--no-pr] [--json]`, `release --repo R [--bump patch\|minor\|major] [--apply] [--json]`, `status [--json]` | dry-run default; `build --apply` needs clean workdir on `main`, gates green or exit 2 before commit, opens a PR; `release --apply` bumps Cargo.toml + CHANGELOG, pushes main and tag `vX.Y.Z`; state `~/.local/share/community-build/`; master brain `http://127.0.0.1:8642/v1` model `hermes-agent`; no HTTP listener |

### HTTP routes

| Service | Route | Purpose |
|---|---|---|
| `powerkit-hub` (:8788) | `GET /`, `GET /health`, `GET /api/actions`, `GET /api/littlebit?status=1`, `POST /run/<id>`, `POST /api/run/<id>` | 12 fixed actions: `knowledge`, `consolidate`, `usage`, `packs`, `verify-models`, `sync-souls`, `organize-skills`, `free-council`, `council-seats`, `doctor`, `tiny-status`, `small-models-report` |
| `lobby-hub` (:8790) | `GET /`, `GET /health`, `POST /ask`, `GET /api/group?question=...&users=N`, `GET /api/receipts` | mobile page + JSON API; token via `X-Lobby-Token` or `?token=` |
| `host-exec` (:8786) | `GET /health` (public), `POST /exec`, `GET /receipts?limit=N`, `GET /policy` | fixed-argv host command bridge; `X-Host-Exec-Token` on everything except `/health`; plugin adds `GET /api/plugins/host-exec/status`, `POST /api/plugins/host-exec/exec` |
| Hermes plugin `spend` (no server) | dashboard `GET /api/plugins/spend/report?since=7d`, `POST /api/plugins/spend/scan`, `GET /api/plugins/spend/summary`, `GET /api/plugins/spend/savings?since=7d`, `GET /api/plugins/spend/chart?since=30d` | proxy to the `spend` binary (503 with install steps when missing); slash `/spend`, `/spend savings`; auto triggers: token cost, spending, usage, how much did i spend, cost analysis, budget |
| `lobby up` (:8787) | `GET /lobby`, `GET /api/events` | board page (worker bootstrap `curl .../lobby`), SSE events |
| `littlebit serve` (:11437) | `GET /api/health`, `/api/status`, `/api/hardware`, `/api/packs/verify`, `/api/chat_proxy`, `/api/reflex/{ledger,packs,hotload_status,evaluate,hotload_sync,install_pack}`, `/api/serve`, `/api/stop` | mission-control hub (loopback) |
| `free-council serve` (8787 default; 37905 service example) | `GET /t/<token>`, `POST /t/<token>/key` | token-gated page + key paste; everything else 404 |
| `littlebit multi` seats (:8081+) | `POST /v1/chat/completions` (OpenAI-compatible) | Hermes `model.aliases.littlebit` target |
| Hermes webapp (:9120) | `GET /api/desktop-plugins/*` | same reads the Electron Desktop loader makes |
| Hermes gateway (:8642) | `/p/<profile>/v1` | inbound `api_server` callback |

### Plugin manifests and config contracts

- **Hermes plugin** — `~/.hermes/plugins/<category>/<name>/plugin.yaml` with
  `name`, `kind` (`platform` for the mobile connector), `version`,
  `manifest_version`, `provides_tools`, `provides_hooks`,
  `requires_hermes`; enabled through `plugins.enabled` in
  `~/.hermes/config.yaml`.
- **Desktop plugin** — `~/.hermes/desktop-plugins/<name>/plugin.js` (one
  self-contained file per plugin; Desktop reads it from disk, webapp via
  `/api/desktop-plugins/*`; 16 MiB cap).
- **Dashboard tab** — `~/.hermes/plugins/<name>/dashboard/manifest.json` with
  `name`, `label`, `description`, `icon`, `version`, `tab {path, position}`,
  `entry`.
- **Stack manifest** — `stack.json` (schema 1): each part has `name`,
  `status`, `tier`, `install_order`, `role`, `why`, `repo`, `path`, `docs`,
  `binary`, `hub`, `contract`, `submodule_sha`, `self_url`, and `self`
  mirroring the part's `stack-part.json`.
- **Part self-description** — `stack-part.json` (schema 1): `name`,
  `tagline`, `what_it_is`, `why_it_exists`, `who_uses_it`, `inputs`,
  `outputs`, `interfaces {cli, http, plugins}`, `health_check`, `install`,
  `depends_on`, `used_by`, `license`, `repo`.

---

## 5. Failure modes and verification commands

| Symptom | Likely cause | Verify / fix | Owner |
|---|---|---|---|
| Whole-stack status looks wrong | stale binaries, service down, hub down, pack not verified | `hermes-powerkit stack-status` (or `--json`); `hermes-powerkit doctor` | hermes-powerkit |
| `:8788` does not answer | `powerkit-hub` not running or wrong bind | `curl -fsS http://127.0.0.1:8788/health`; `systemctl --user status powerkit-hub`; `powerkit-hub --list-actions` | powerkit-android |
| `:8790` does not answer or `/ask` fails | `lobby-hub` down, `lobby` binary missing, token mismatch | `curl -fsS http://127.0.0.1:8790/health`; `lobby --version`; `lobby group ask --dry-run --question ping` | lobby-hub-rs / lobby-multiplayer-rs |
| `:8786` does not answer or `/exec` is refused | `host-exec` unit down, token file missing/mismatch, command not allowlisted, cwd outside jail, `confirm_required` | `host-exec status --json`; `host-exec policy`; `host-exec receipts --limit 5`; `curl -fsS http://127.0.0.1:8786/health` | host-exec-rs |
| `spend` report says binary missing or shows stale zeros | token-spend-rs not installed, or no scan yet / store empty | `spend --version`; `spend scan --json`; `spend report --since 7d --json` | token-spend-rs |
| Group ask picks wrong profiles or seems slow | relevance score/auto effort, low `--users`, timeout | `lobby group ask --dry-run --question "..." --json` shows plan/scores/effort | lobby-multiplayer-rs |
| Local seat 404 / connection refused | no `littlebit multi` seat running, port collision on 8081, alias missing | `littlebit multi status --json`; `littlebit packs verify`; `hermes-powerkit littlebit-wire --status` / `verify-models`; check `model.aliases.littlebit.base_url` | littlebit-hermes-rs / hermes-powerkit |
| Model answers instead of abstaining | skill not trained/verified | `littlebit reflex evaluate --prompt "..."`; `littlebit ledger`; retrain/eval before use | littlebit-hermes-rs |
| Key paste does nothing | wrong/expired token URL, `.env` permissions, read-only FS | `free-council seats list`; open the printed `/t/<token>` URL; check `~/.hermes/.env` mode is 600 | free-council-rs |
| Free council says SINGLE-MODEL | fewer than 2 seats answered | `free-council seats list`; `free-council refresh`; retry `council` | free-council-rs |
| Daily Signal message missing | timer inactive, no Signal platform credentials, default profile mismatch | `systemctl --user list-timers free-council-daily.timer`; `hermes gateway status`; `free-council daily` | free-council-rs + Hermes |
| Research loop produces no new digest | timer/service failed or sources down | `systemctl --user is-active researcher-loop.timer`; `journalctl --user -u researcher-loop.service`; `research-worker run --topic "..."` | researcher-loop-rs |
| Token switch leaves paid calls | OFF mode not applied, marker removed, config edited | `hermes-powerkit tokens status`; inspect `~/.hermes/token-switch.json`; `tokens on` restores backup | hermes-powerkit |
| Token switch restore lost settings | backup marker missing | check `~/.hermes/attic/model-backup-<ts>.json` and `token-switch.json` before editing | hermes-powerkit |
| Theme or plugin not visible in UI | wrong profile home, plugin disabled, app/gateway cache | check `display.skin` / `dashboard.theme`, files under `skins/`, `dashboard-themes/`, `plugins/`, `desktop-plugins/`, `plugins.enabled`; restart gateway `hermes gateway restart`; cache semantics **to verify** | hermes-powerkit + Hermes |
| Gateway/webapp unreachable | gateway service down | `hermes gateway status`; `systemctl --user status hermes-gateway`; check listener on `:9120` | Hermes |
| Commands run without asking unexpectedly | `approvals.mode: "off"` (YOLO) | `hermes approvals test -- <command>`; check `approvals.mode` in `~/.hermes/config.yaml` (deny rules and hardline still apply) | Hermes config |
| `audit-agent stack` fails | missing binary, dead hub, inactive unit | `audit-agent stack --json`; fix the reported endpoint/unit | audit-agent-rs |
| `platform-dev` reports missing tools / Apple unavailable | tool absent, not on PATH, or host lacks macOS/Xcode | `platform-dev doctor --json`; `platform-dev targets`; install hint is printed per line | platform-dev-rs |
| `stack-sync check` fails | part `stack-part.json` differs from manifest, pointer != pushed HEAD, missing doc, missing AUTO block | `stack-sync check` prints each issue; `stack-sync apply`; bump the pointer/`submodule_sha`; push part commit | hermes-stack |

---

## 6. Fact-check ledger

| # | Claim | Evidence | Status |
|---|---|---|---|
| 1 | Powerkit has the CLI commands listed (setup, doctor, new-profile, sync-souls, consolidate, littlebit-packs, littlebit-wire, verify-models, tokens, stack-status, themes, usage, knowledge, gui) | `hermes-powerkit --help`; `tokens off --help`; `src/main.rs` `enum Cmd` | verified |
| 2 | `new-profile` clones default, writes default SOUL + role, builds/verifies a LittleBit pack | `src/profiles.rs:455` `create_profile`; `hermes-powerkit new-profile --help` | verified (code) |
| 3 | `sync-souls` rebases SOULs on default, custom untouched | `hermes-powerkit --help`; existing SOUL structure preserved in this task | verified |
| 4 | `littlebit-wire` writes alias `model.aliases.littlebit` to `http://127.0.0.1:8081/v1` + SOUL section | `src/littlebit_wire.rs` constants + `SECTION_TEXT`; `~/.hermes/config.yaml` alias present | verified |
| 5 | `tokens off` snapshots model config to `~/.hermes/attic/model-backup-<ts>.json`, marker `~/.hermes/token-switch.json`, local 8081 or dead `127.0.0.1:9`, clears fallback; `on` restores | `src/tokens.rs` module doc + constants; `hermes-powerkit tokens status` output | verified (code + status; on/off not flipped on live host) |
| 6 | Themes copy `skins/hermes-purple.yaml` + `dashboard-themes/hermes-purple.yaml` and do not override a chosen theme | `src/themes.rs:1-25,220-222`; config shows `hermes-purple` | verified |
| 7 | `setup` installs plugins with `hermes plugins install` / `enable` | `src/setup.rs:226-252`; config `plugins.enabled` | verified (code) |
| 8 | `powerkit-hub` exposes 12 fixed actions on `:8788`; `/health` = `ok` | `powerkit-android/hub/src/main.rs` `ACTIONS` (12), route lines 698, 807; `curl /health` → `ok`; `powerkit-hub --list-actions` prints 12 | verified |
| 9 | `lobby-hub` routes and limits (16 KiB body, 4000-char question, token gate, argv-only) | `lobby-hub --help`; `src/server.rs:17`; `src/validate.rs:5`; `curl /health` JSON | verified |
| 10 | `lobby-hub` calls `lobby group ask --json` with argv (no shell) | `lobby-hub-rs/README.md`; `lobby-hub` health reports `lobby_group_available: true` | verified (help/health/docs; source path asserted in README) |
| 11 | `lobby group ask` auto-selects, scales effort by users/complexity, routes ASK (2 hops / 2 per answer), chairs with `default`, writes receipts | `lobby group ask --help`; `crates/lobby-cli/src/group.rs` header, constants 26/28, `auto_global_effort`, `MAX_PEER_ASKS` loop, `receipts_dir` | verified (code + help) |
| 12 | Until-done rounds (`VERDICT`/`GAPS`/`NEXT`, digest brief, round/token/time caps, `--fast`) | pushed `lobby-multiplayer-rs` commit `1d25b0a`: `crates/lobby-cli/src/main.rs` `GroupAskArgs`; `group.rs` constants 30-40, `parse_verdict`, `compute_savings`, `CHAIR_TOTAL_CAP` | verified (code + commit); full multi-profile run not executed |
| 13 | `littlebit` commands for packs/compound/distill/multi/runtime/serve | `littlebit --help`; subcommand `--help` outputs; `multi status --json` returned `seats.json` path | verified |
| 14 | LittleBit abstains until trained; mastered >5 examples and 0.80 eval pass | `littlebit-hermes-rs/README.md` abstain-first section; `littlebit reflex evaluate` surface | verified (README/CLI; threshold from README) |
| 15 | `free-council` state paths, 0600 `.env` writes, token routes, seats `free-<provider>`, SINGLE-MODEL rule, council `--json`/`--until-done` loop | `src/state.rs`; `src/envfile.rs:16`; `src/server.rs` token tests; `src/seats.rs:197-216`; `src/main.rs` `Command`; `src/council.rs` `parse_verdict` | verified (code + pushed commit `2f37251`; seats sync not executed) |
| 16 | Free-council daily Signal delivery via `hermes send --to signal` / cron `--deliver signal`; host timer at 09:00 | `README.md` lines ~199-201, 247-250; `docs/MANUAL.md` §5; observed host timer + wrapper script | verified (docs + host unit); actual Signal delivery **to verify** |
| 17 | `research-worker` run/plan/teach/cron; 9 free sources; output paths; `teach` runs `littlebit distill build` | `research-worker --help`; README; host timer/service/wrapper observed | verified (help/docs/units; `run` not re-executed in this task) |
| 18 | `audit-agent` scan/repo/stack/taste; stack checks binaries, hubs 8788/8790, free-council 37905, units | `audit-agent --help`; `audit-agent stack --json`; `src/stack.rs:52-54` | verified |
| 19 | Gateway runs `hermes gateway run`; multiplexer on; callback `127.0.0.1:8642/p/<profile>/v1`; webapp default port 9120 | `hermes gateway status`; `hermes-gateway.service`; `gateway.multiplex_profiles: true` in config; `hermes_cli/webapp_access.py:257` | verified (host status + source) |
| 20 | Electron Desktop reads `~/.hermes/desktop-plugins/<name>/plugin.js`; webapp serves `/api/desktop-plugins/*`; plugin manifests present | `hermes-agent/hermes_cli/web_routers/desktop_plugins.py` docstring; dashboard `manifest.json` files; `plugin.js` files present | verified at source/doc + file level; Electron UI itself **to verify** |
| 21 | Mobile app connects through `hermes-mobile-app-connector` platform plugin | `plugin.yaml` (`kind: platform`, mobile tools); config `plugins.enabled` | partially verified; pairing/connection flow **to verify** |
| 22 | `approvals.mode: "off"` is set; choices manual/smart/off; `hermes approvals test` dry-runs guards with hardline/deny before yolo/off bypass | `~/.hermes/config.yaml`; `hermes-agent/hermes_cli/web_server_config.py:145`; `hermes approvals test --help`; `approvals_test.py` comments | verified |
| 23 | Plugin/theme hot-reload cache semantics need restart or reload? | not tested on Electron/webapp | **to verify** |
| 28 | `host-exec` bridge (:8786): loopback-only bind, 0600 token, default-deny allowlist (7 commands), cwd jail `~/projects` + `~/.hermes`, forbidden patterns, confirm-gated destructive verbs, JSONL receipts; plugin + skill + HostExec screen | `host-exec-rs/tests/bridge.rs` (9 integration tests), 33 unit tests; `host-exec policy --json`; `host-exec status --json`; release `v0.1.0` assets + `SHA256SUMS.txt` | verified (local tests + release workflow; live host service install checked separately) |
| 29 | `token-spend-rs`: `spend scan|report|savings|chart|prices|gui`; SQLite store idempotent by (source,id); savings first-class (RTK daily, mcomp hook snapshot + run receipts daily, powerkit knowledge snapshot, one-stack snapshot; squeeze/imgrid/littlebit/rules = no-ledger markers); recorded Hermes cost wins, list-price estimates labelled; subscription $0 marginal; animated egui charts; plugin routes `/report /scan /summary /savings /chart`; screen `Spend` | `token-spend-rs` 64 tests; real run 2026-12-18: 164 records, $26.38 metered, 4.51M tokens saved (7d 1.56M, 0.11% prompt avoided), Claude Code 3.31B tokens $0 marginal; `cargo test --locked`; `spend savings --json`; `spend chart --json` | verified (local tests + host run) |
| 24 | `bot-avatars-rs` exists locally with binary `bot-avatars` and repo URL, but is not published | local `Cargo.toml`; `gh repo view` failed; `stack.json` status pending | verified (pending); CLI/profile flow **to verify** |
| 25 | `stack-sync check`/`apply`/`watch` behavior, generated markers, systemd timer, CI job | `src/main.rs`; unit tests; `cargo test`; `stack-sync check` run after setup | verified by this repo's tests/run; see CHANGELOG/commit |
| 26 | Rule source of truth: `hermes-powerkit/assets/SOUL.md`, deployed to `~/.hermes/SOUL.md` + all profiles with 600 modes | deployed by this task's verification (19/19 files, rules 1–70); backup in `attic/` | verified |
| 27 | `platform-dev` CLI + 4 skills: doctor/targets, Android AVD/adb/NDK/Gradle/scrcpy, Apple simctl (macOS only, exit 3 elsewhere) + scaffolds, Windows GNU/Wine, Linux QEMU/KVM VM, embedded skills | `cargo test --locked` (30 unit + 19 integration), `platform-dev doctor`, `platform-dev skill print ...`; `platform-dev-rs/src/`, `skills/` | verified |
| 29 | `jarvis-vr-rs`: assistant core (wake gate, regex intent, 6-route table, optional OpenAI-compatible bridge, speakable TTS chunks) + WebSocket protocol 1 hub at `/ws` with token gate; `game.build` and `device.headset` answer honestly (no builder or ADB bridge in this MVP) | `cargo test --locked` (56 unit + 15 CLI + 7 loopback WebSocket + 11 scripted-brain HTTP + 1 doctest); `sh examples/demo.sh`; `jarvis probe`; `stack-part.json`; release `v0.1.0` assets + `SHA256SUMS.txt`; `PARITY.md` | verified (tests + release workflow + one live turn against a local Hermes gateway reported `source=provider`); no VR client app, STT/TTS or persistence yet |
| 30 | `announce-rs`: watch GitHub releases via `gh` (28 releases on 2026-12-18), compose X (<=280) / LinkedIn (<=3000) posts, dedupe + baseline + rate limits in atomic state, X via `xurl -X POST /2/tweets` (success = `data.id`), LinkedIn via outbox + manual step | `cargo test --locked` (27 unit + 17 CLI), real `announce watch --dry-run` (29 releases), `announce compose --repo ballast-rs`, `announce list`; `skills/announce-rs/SKILL.md`; `stack-part.json` | verified (tests + real dry-run); live X post not verified on this machine: xurl has no app/token registered and the known Demiurge X key is credits-depleted (HTTP 402); LinkedIn outbox only |
