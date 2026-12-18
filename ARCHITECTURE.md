# Architecture

`hermes-stack` is an umbrella repository, not a monolith. Every part stays its
own Rust repo with its own release cadence and is checked out here as a git
submodule in a visible folder:

- `hermes-powerkit/` — setup and control plane
- `littlebit-hermes-rs/` — local skill runtime and tiny models
- `lobby-multiplayer-rs/` — multi-agent build board and `lobby group ask`
- `lobby-hub-rs/` — group-question HTTP hub (:8790)
- `free-council-rs/` — free LLM tracker, key page and councils
- `hermes-tui-rs/` — terminal front-end
- `researcher-loop-rs/` — free research worker feeding LittleBit
- `audit-agent-rs/` — repo and stack audit CLI
- `powerkit-android/` — one-click hub (:8788) and native Android app

Three canonical files bind the stack together:

1. `stack.json` — machine-readable manifest (install order, contract, self
   descriptions, recorded submodule commits).
2. `POSITIONING.md` — the why-this-stack-is-better / build-paradigm excerpt
   that `stack-sync` injects into every part README.
3. `HOW-IT-WORKS.md` — end-to-end system map: components, flows, ports, files,
   contracts, failure modes and evidence.

`stack-sync` (Rust, `src/main.rs`) keeps generated blocks (`<!-- STACK:AUTO:START
... -->`) and the README parts table live, checks drift against the manifest and
pushed part HEADs, and runs on a 5-minute systemd user timer.

For the full system map, read **[HOW-IT-WORKS.md](HOW-IT-WORKS.md)**.
