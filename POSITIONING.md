# Why this stack is better — the build paradigm

<!-- EXCERPT:START -->
Everything is Rust: one binary per job, egui for GUIs, no Python/Node runtimes in the stack logic and shell only glues Rust binaries. Every part stays its own repo and visible folder under one stack repo, bound by a machine-readable manifest; `stack-sync` keeps the paradigm, parts and system map live across all parts. Local models abstain until trained and verified, contracts use fixed argv and token-gated HTTP, and every claim is measured and fact-checked against code or real output — no fake consensus, no invented numbers.
<!-- EXCERPT:END -->

## The five rules behind it

1. **Rust only.** Tools, CLIs, services, plugins and installers are Rust.
   Shell exists only as thin glue around Rust binaries.
2. **One stack, parts separate.** Each part keeps its own repo, history and
   release; submodules keep every part visible and independently usable while
   the stack repo gives one clone and one installer.
3. **Manifest is truth.** Install order, health checks, contracts and
   self-descriptions come from `stack.json`; `stack-sync check` fails on drift
   so docs and pointers cannot silently rot.
4. **Abstain first, verify always.** Local seats answer only from trained,
   verified packs; councils report real disagreement; docs cite the command or
   file that proves each claim.
5. **Every part explains itself.** `stack-part.json`, the README
   `## What this part is` block, the generated stack block and
   `HOW-IT-WORKS.md` describe what a part is, why it exists, its interfaces and
   its health check.
