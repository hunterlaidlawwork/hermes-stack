# Hermes setup prompt — one prompt, a whole machine

Copy the block below into a fresh Hermes session on a new machine. Hermes reads the stack docs,
clones the stack at the latest version, ports every prior AI artefact with `hermes-port` (copies
only), wires a Hermes profile up as an OpenAI-compatible provider, rebuilds old non-Rust projects
as private Rust repos, and walks the phone through USB or wireless debugging.

Then work the [numbered human steps](#numbered-human-steps): they are the things only you can do
(phone taps, pasting a token, saying yes to a plan).

- Phone commands verbatim: [PHONE-WALKTHROUGH.md](PHONE-WALKTHROUGH.md)
- System map: [HOW-IT-WORKS.md](HOW-IT-WORKS.md) · New-part checklist: [docs/CONSOLIDATION.md](docs/CONSOLIDATION.md)

Placeholders used everywhere in this file:

| Placeholder | Means | Example |
|---|---|---|
| `<STACK_DIR>` | Where the stack is cloned | `~/projects/hermes-stack` |
| `<OLD_HOME>` | Copy of the old machine's home on the new machine | `~/old-home` |
| `<GATEWAY_HOST>` | Gateway URL the phone and providers reach | `https://mybox.tailnet-name.ts.net` |
| `<PROFILE>` | Hermes profile exposed as a provider | `assistant` |
| `<APK>` | Release APK for the phone | `Hermes-Agent-Rs-v0.1.2-android-arm64-v8a.apk` |

---

## The prompt (copy-paste)

```text
Set up this machine with my complete Hermes setup, then verify it. The stack repo's
SETUP-PROMPT.md and PHONE-WALKTHROUGH.md are the source of truth; this message is the short
version. Read them after step 2 and follow them.

Hard rules
- Rust only for logic. New tools, CLIs, services, plugins, installers and skill helpers are
  Rust (cargo). Shell only glues Rust binaries. Desktop GUI in egui. No Python, Node, Go or C#.
- Ask before you place anything. Ask me for the target folder for the stack and for any new
  project, then use exactly that path. Never create a project, script, build or install in a
  folder I did not name.
- Copies only. Nothing I already have may be damaged, moved or deleted. Scan sources
  read-only. Imports are additive. Back up any file before overwriting it; deleted or replaced
  material goes to an archive, never to /dev/null.
- Never print a secret. Keys, tokens and env values stay masked (sk-...abcd) in output and in
  logs. Keys go to the key store on stdin, never as a command-line argument, never in a commit.
- Private by default. Every ported or rebuilt repo is created private. Do not flip a repo
  public without my explicit per-item yes and a passing public-release check. The licence is
  chosen at publish time (default dual MIT OR Apache-2.0).
- Measure before you claim. Quote real command output. If a step fails, show me the error and
  stop; do not invent success and do not blind-retry.
- Stop for my yes before anything that writes outside a temp copy: show the dry-run first.

Steps
1. Prerequisites. Report versions: hermes --version, cargo --version, rustc --version,
   git --version, gh auth status, adb version. Missing Rust: install with rustup. Missing
   Hermes Agent: install from https://hermes-agent.nousresearch.com/install.sh, then stop and
   ask me to finish `hermes setup`.
2. Stack, latest. Ask me for <STACK_DIR> (suggest ~/projects/hermes-stack), then:
     git clone --recurse-submodules https://github.com/Hermes-cli-rs/hermes-stack.git <STACK_DIR>
     cd <STACK_DIR> && git pull --rebase && ./install.sh
     ./scripts/pull.sh --remote     # submodules to latest main; commit pointer bumps only if clean
     hermes update
   Confirm the newest release of the stack and of Hermes-Agent-Rs, hermes-powerkit and
   hermes-port-rs (gh release view -R Hermes-cli-rs/<repo> --json tagName,publishedAt) and
   install the newest release artefacts where they exist. Read SETUP-PROMPT.md and
   PHONE-WALKTHROUGH.md in <STACK_DIR> now.
3. Port agent. Install it from the stack checkout:
     <STACK_DIR>/hermes-port-rs/install.sh
     hermes-port --version
4. Port all prior AI data — providers and keys, chats, skills, commands, agents, memory,
   plugins, profiles, repos, MCP — from a read-only copy of the old home. Ask me where the old
   home is mounted, then:
     rsync -a --exclude=.cache --exclude=target <OLD_HOME>/ ~/old-home/
     hermes-port --root ~/old-home scan
     hermes-port --root ~/old-home plan
     hermes-port --root ~/old-home apply --dry-run
   Show me the plan and the dry-run. Only after I say yes:
     hermes-port --root ~/old-home apply --yes
     hermes-port --root ~/old-home apply --yes --run-auth
     hermes-port --root ~/old-home report
   Then copy the results into the live home (copy, never move):
     rsync -a ~/old-home/.agents/skills/imported-*/ ~/.agents/skills/
     mkdir -p ~/.hermes/port && rsync -a ~/old-home/.hermes/port/ ~/.hermes/port/
     rsync -a ~/old-home/hermes-port/ ~/hermes-port/
   Rules: sessions go to ~/.hermes/port/imported-sessions/ and never into Hermes' state.db;
   keys go to the 0600 vault and to `hermes auth add` via stdin (--run-auth); conflicts are
   reported by plan and only overwritten with --force after a backup.
5. Make a Hermes profile callable as a provider. On the host that runs the gateway, the profile
   needs its own API server key (16+ chars) in ~/.hermes/profiles/<PROFILE>/.env, and the
   gateway needs gateway.multiplex_profiles: true. Then on this machine, add the provider:
     hermes config set providers.<PROFILE>.base_url https://<GATEWAY_HOST>/p/<PROFILE>/v1
     hermes config set providers.<PROFILE>.api_mode chat_completions
     hermes config set providers.<PROFILE>.key_env <PROFILE>_API_SERVER_KEY
     hermes config set providers.<PROFILE>.default_model <PROFILE>
     hermes config set model.provider <PROFILE>
     hermes config set model.default <PROFILE>
   Put <PROFILE>_API_SERVER_KEY=<same key> in ~/.hermes/.env (mode 0600), never in config.yaml.
   Verify with: curl -s -o /dev/null -w '%{http_code}' -H "Authorization: Bearer <key>"
   https://<GATEWAY_HOST>/p/<PROFILE>/v1/models  -> 200. Show me the model id the endpoint
   advertises (GET .../v1/models) and set default_model to it.
6. Rebuild old non-Rust projects under the house rules:
     hermes-port --root "$HOME" --root ~/old-home rebuild-plan
     hermes-port --root "$HOME" --root ~/old-home rebuild --select <name> --dry-run
     hermes-port --root "$HOME" --root ~/old-home rebuild --select <name> --yes
     hermes-port --root "$HOME" rebuild --status
   One project at a time, private repo first (gh repo create <org>/<repo> --private), licence
   chosen at publish, fmt + clippy + test + doc + release gates, CHANGELOG, CI, SHA256SUMS.
   Publish only through the gate: hermes-port publish list, publish check <repo>, then
   publish make-public --repo <repo> --licence dual --yes (one repo at a time, after my yes).
7. Phone. Follow PHONE-WALKTHROUGH.md: phone-side developer options and USB debugging, then
   adb devices, adb install -r <APK>, wireless debugging with adb pair / adb connect, one
   Hermes per device (uninstall the official app first), connect the app to <GATEWAY_HOST> with
   the token from ~/.hermes/webapp/deployment-token, screencap and logcat for proof.
8. Optional: Quest / Jarvis cockpit (jarvis serve --web, Meta Quest browser) — only if I ask.
9. Verify and report:
     hermes doctor ; hermes gateway status
     hermes-powerkit doctor ; hermes-powerkit stack-status ; hermes-powerkit guard   # expect IN SYNC
     hermes-port --root ~/old-home report
     stack-sync check
     curl -s -o /dev/null -w '%{http_code}' https://<GATEWAY_HOST>/api/status          # 200
     curl -s -o /dev/null -w '%{http_code}' https://<GATEWAY_HOST>/api/sessions       # 401 without token, 200 with
   Report what ran, what changed, what is still manual, and every backup path.
10. Safety. Copies only. Tell me where the backups are (~/hermes-port/backups/<stamp>/,
    `hermes backup --quick -l before-port`) and how to roll back: restore the backup, put the
    old binary back, or `hermes import <backup.zip>`.
```

---

## Numbered human steps

Only the human can do these. Everything else is in the prompt above.

1. **Install Hermes Agent on the new machine** (if it is not there yet):
   `curl -fsSL https://hermes-agent.nousresearch.com/install.sh | bash`, then `hermes setup`.
   Check `hermes --version`.
2. **Install Rust** if `cargo --version` fails: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`.
3. **Have the old home reachable**: a copy on a drive, an rsync target, or the old machine
   mounted read-only. Nothing is ever written to the source.
4. **Start Hermes** (`hermes`) in a terminal and **paste the prompt block** above. Answer its
   questions: `<STACK_DIR>`, where the old home is, the gateway host and the profile name.
5. **Read the plan and the dry-run**, then type yes. Confirm that `plan` reports no destructive
   conflicts; anything it calls a conflict is skipped unless `--force` is used, and `--force`
   backs up first.
6. **On the gateway host** (the machine that runs the profile you want as a provider): add
   `API_SERVER_KEY=<key>` to `~/.hermes/profiles/<PROFILE>/.env` (generate with
   `openssl rand -hex 24`, file mode 0600), make sure `gateway.multiplex_profiles: true`. A
   running multiplex gateway reads it on the next request — no restart needed; restart
   (`hermes gateway restart`) only if the route still answers 401. The same key goes into the
   new machine's `~/.hermes/.env` as `<PROFILE>_API_SERVER_KEY`. Never paste the key into chat.
7. **Phone — taps** (full detail in [PHONE-WALKTHROUGH.md](PHONE-WALKTHROUGH.md)):
   - Settings → About phone → Software information → tap **Build number** 7× → enter PIN.
   - Settings → Developer options → **USB debugging** ON.
   - Plug in USB → accept **Allow USB debugging?** → **Always allow from this computer** → Allow.
   - Wireless (Android 11+): Developer options → **Wireless debugging** ON → **Pair device with
     pairing code** → keep that dialog open for the IP:port and 6-digit code.
   - Uninstall the official Hermes app (`ai.nousresearch.hermes.mobile`) — one Hermes per device.
   - Install and open the Rust app, then Settings → Connection: gateway address
     `<GATEWAY_HOST>`, paste the token from `~/.hermes/webapp/deployment-token` on the gateway
     host, tap **Connect** → state **Connected**.
8. **Say yes or no per repo** when `hermes-port publish make-public` asks. Licences are chosen
   there (default `MIT OR Apache-2.0`).
9. **Optional Quest/Jarvis**: only if wanted — `jarvis serve --port 7777 --web`, open the
   cockpit in the Meta Quest browser (see the jarvis-vr-rs README).
10. **Keep the backups**: `~/hermes-port/backups/<stamp>/`, `~/hermes-port/keys/` (0600), and a
    `hermes backup --quick -l before-port` snapshot before the port.

---

## Reference

### Where the stack comes from

| What | URL |
|---|---|
| Umbrella repo (submodules + `install.sh` + `stack.json`) | https://github.com/Hermes-cli-rs/hermes-stack |
| Desktop + Android client | https://github.com/Hermes-cli-rs/Hermes-Agent-Rs |
| Setup and control plane | https://github.com/Hermes-cli-rs/hermes-powerkit |
| Port agent | https://github.com/Hermes-cli-rs/hermes-port-rs |
| Hermes Agent (the gateway, official) | https://github.com/NousResearch/hermes-agent |

Update path: `git pull --rebase && ./scripts/pull.sh --remote` for the stack and submodules,
`hermes update` for the gateway; newest releases carry the built binaries and `SHA256SUMS.txt`.

### What the port tool does and where it writes

`hermes-port` is local only: no network, no model, no API key. Every command takes `--json`;
refusals exit 2. First `--root` is the home root it writes under (default `$HOME`); extra
`--root`s are read-only and add repo discovery only.

| Command | Effect |
|---|---|
| `scan` | Inventory: providers/keys (masked), chats, skills, commands, agents, memory, plugins, profiles, repos, MCP |
| `plan` | Destination per item, conflicts, manual steps |
| `apply --dry-run` | Print what apply would write; writes nothing, not even a directory |
| `apply --yes` | Import skills, sessions, repos, MCP, key vault; `--force` backs up first |
| `apply --yes --run-auth` | Also pipe each key on stdin to `hermes auth add <provider> --type api-key` |
| `report` | scan + plan + last apply + rebuild queue |
| `rebuild-plan` | Old non-Rust git projects with a proposed Rust crate/binary/GUI |
| `rebuild --select <name>` / `--all` | `SPEC.md` work order under `~/hermes-port/rebuild/<id>/`, job queue, spawns the runner with `--yes` |
| `rebuild --status` | Reconciled job queue |
| `publish list` / `publish check <repo|--all>` | Repos with remote, visibility, licence, preflight; public-release gate over tree + full git history |
| `publish make-public --repo <name> --licence dual|mit|apache` | ONE repo, only after the gate passes, dry-run unless `--yes` |

Writes: `~/hermes-port/keys/<id>.key` (0600), `imported-keys.json`, `repos.json`, `mcp.json`,
`backups/<stamp>/`, `rebuild/<id>/SPEC.md`, `rebuild-jobs.json`; skills as `SKILL.md` under
`~/.agents/skills/imported-claude/` or `imported-codex/`; sessions under
`~/.hermes/port/imported-sessions/<provider>/<id>.hermes.jsonl`; **never** Hermes' `state.db`.

Safety rules the tool enforces: dry run by default, no write without `--yes`, masked output,
keys only via stdin, sources read-only, private repos by default, public release only per repo
after the gate. Read the `hermes-port` skill for the full list.

### The gateway as a provider — exact keys

Hermes' modern provider shape is a `providers:` mapping in `config.yaml` (the legacy
`custom_providers:` list is migrated to it). `hermes config set` writes it for you:

```sh
hermes config set providers.<PROFILE>.base_url   https://<GATEWAY_HOST>/p/<PROFILE>/v1
hermes config set providers.<PROFILE>.api_mode   chat_completions
hermes config set providers.<PROFILE>.key_env    <PROFILE>_API_SERVER_KEY
hermes config set providers.<PROFILE>.default_model <PROFILE>
hermes config set model.provider <PROFILE>
hermes config set model.default  <PROFILE>
```

Result in `~/.hermes/config.yaml`:

```yaml
providers:
  assistant:                                  # example profile name
    base_url: https://mybox.tailnet-name.ts.net/p/assistant/v1
    api_mode: chat_completions                # chat_completions | anthropic_messages | codex_responses
    key_env: ASSISTANT_API_SERVER_KEY         # env var read from ~/.hermes/.env
    default_model: assistant
model:
  provider: assistant
  default: assistant
```

- The key is the **profile's own `API_SERVER_KEY`** (`~/.hermes/profiles/<PROFILE>/.env`, 16+
  chars) — not a model provider key and not the app token. The running multiplex gateway picks
  it up on the next request; no restart needed (measured: `/p/<PROFILE>/v1/models` went 401 → 200
  right after appending the key to the profile's `.env`).
- Same machine: the API listener is `http://127.0.0.1:8642` (override with `API_SERVER_PORT`), so
  `base_url: http://127.0.0.1:8642/p/<PROFILE>/v1`. Port `9120` is the **web dashboard**
  (`/` redirects to `/login`, `/api/status` 200) — not the OpenAI-compatible API. If the tailnet
  fronts the dashboard instead, expose the API port separately or proxy `/p/<PROFILE>/v1` to 8642.
- `https://<GATEWAY_HOST>/p/<PROFILE>/v1` needs `gateway.multiplex_profiles: true` and that
  profile's own `API_SERVER_KEY`; without it the prefix answers 401. Default profile, no prefix:
  `http://127.0.0.1:8642/v1`.
- `~/.hermes/webapp/deployment-token` is a **different** token: it is the app/web dashboard
  session token the Android app uses. It authenticates `/api/sessions` but not
  `/p/<PROFILE>/v1`.
- `key_env` keeps the secret out of `config.yaml`; `api_key:` inline also works but is a
  secret in a file that gets backed up and copied.
- The model id is whatever `GET <base_url>/models` returns. On a profile-prefixed route the list
  is the profile itself, e.g. `{"object":"list","data":[{"id":"<PROFILE>","object":"model",
  "owned_by":"hermes","root":"<PROFILE>"}]}`; on the default route it is `hermes-agent`. Set
  `default_model` and `model.default` to that id.
- Check: `curl -s -o /dev/null -w '%{http_code}\n' -H "Authorization: Bearer <key>" https://<GATEWAY_HOST>/p/<PROFILE>/v1/models` → `200`.
  Local: `curl -s -H "Authorization: Bearer <key>" http://127.0.0.1:8642/p/<PROFILE>/v1/models`.
  The root key does **not** authorise `/p/<PROFILE>/...` (401) — only the profile's own key does.
- Hermes also ships a built-in importer (`hermes migrate`, `hermes plugins install agent-importers`)
  with an interactive preview. `hermes-port` is the house tool: dry run first, masked output,
  0600 vault, backups, private-by-default rebuilds.

### Verify checklist

```sh
hermes doctor                                   # config, deps, providers
hermes gateway status                           # gateway alive
hermes-powerkit doctor                          # tools, config keys, LSP, plugins, skills
hermes-powerkit stack-status                    # binaries, services, hubs, profiles, packs
hermes-powerkit guard                           # expect: IN SYNC (rules, skills, plugins)
hermes-port --root ~/old-home report            # scan + plan + last apply + rebuild queue
stack-sync check                                # manifest, submodule SHAs, docs markers
curl -s -o /dev/null -w '%{http_code}\n' https://<GATEWAY_HOST>/api/status                  # 200
curl -s -o /dev/null -w '%{http_code}\n' -H "Authorization: Bearer <app-token>" https://<GATEWAY_HOST>/api/sessions   # 200
```

### Rollback and safety

| Layer | Backup | Roll back |
|---|---|---|
| Files the port overwrote (`--force`) | `~/hermes-port/backups/<stamp>/<relative path>` (0600) | copy the file back |
| Keys | `~/hermes-port/keys/<id>.key` (0600) | `hermes auth remove <provider> <index>` |
| Hermes home | `hermes backup --quick -l before-port` (zip) | `hermes import <backup.zip>` |
| Hermes home (full) | `~/.hermes/backups/` | restore the copied directory |
| Stack and parts | git history, submodule pins in `stack.json` | `git checkout <sha>`, `git submodule update` |
| Phone | nothing on the phone is written except the app | `adb uninstall ai.hermes.mobile` |

Rules: copies only; sources are never edited, moved or deleted; no `rm -rf` of user data; a
conflict in `plan` is skipped unless `--force`, and `--force` backs up first. Do not prune or
VACUUM a live profile's `state.db` while sessions are running.

### Phone

USB, wireless debugging, APK install, gateway token, screencap and logcat are all in
[PHONE-WALKTHROUGH.md](PHONE-WALKTHROUGH.md). Short form:

```sh
adb devices
adb install -r Hermes-Agent-Rs-v<X>-android-arm64-v8a.apk
adb shell monkey -p ai.hermes.mobile -c android.intent.category.LAUNCHER 1
adb pair <ip>:<pair-port> <code>     # Android 11+ Wireless debugging → Pair device with pairing code
adb connect <ip>:<port>              # port from the Wireless debugging screen
```

One Hermes per device: uninstall the official app (`ai.nousresearch.hermes.mobile`) before
installing the Rust app (`ai.hermes.mobile`).
