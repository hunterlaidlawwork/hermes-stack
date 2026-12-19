# Stock vs private — what ships with Hermes and what stays private

Rule: everything generic ships stock; anything that is a persona, a private business, or a
machine-local seat stays private/local.

## Stock — public (ship with Hermes and Hermes-Agent-Rs)

12 stock profiles. Any user can install them; no personal data, no business names, no personas.

| Profile | One-line job |
|---|---|
| `repo-engineer` | Smallest working diff, tests that prove it, clean commit, green CI — Rust repos, code, tests, CI, git flow, releases. |
| `sysadmin` | This Linux box: desktop, services, systemd, filesystem repair, containers, backups, mail triage, privileged ops. |
| `web-builder` | Sites, landing pages and storefronts that ship: frontend, Cloudflare/Vercel deploys, design systems, browser QA. |
| `local-models` | Local inference on this GPU: LittleBit and GGUF serving, VRAM planning, fine-tuning, RAG, model evals. |
| `red-team` | Authorized pentests, threat models, security audits, exploit analysis and evidence-backed security reports. |
| `orchestrator` | Multi-agent councils, delegation, shared lobbies, routing, parallel subagents, planning and hand-offs. |
| `3d-print-lab` | CAD import, parametric Blender parts, printer ops, slicer profiles, mesh reverse engineering and printing. |
| `game-dev` | Godot, Unity and three.js games; gameplay, shaders, multiplayer, builds, test captures, VR/Quest targets. |
| `researcher` | Prior art, literature synthesis, knowledge-base loading, web and paper research, cited grounded reports. |
| `writer` | Long-form prose, humanising drafts, songwriting, copy, UX microcopy and infographics. |
| `career` | Job search, ATS resumes, auto-applications, outreach drafts, interview prep and follow-ups. |
| `arena-storefront` | Shop products, pricing math, previews, listings, launch copy and storefront integrity. |

Every stock SOUL carries: identity, when-to-use triggers, a numbered operating procedure, a
default-load skill shortlist, output format, hand-off to the master brain with the owner map,
guardrails (public-safe, secrets, licence, scope, never delete), anti-slop voice rules and 3–5
example prompts — rendered from `soul` blocks in `assets/team.json` by `build-agents`.

Source of truth: `hermes-powerkit/assets/team.json` (public repo).

## Private — not listed here

Persona, personal and business profiles are private (not listed here). They never enter a public
repo, release, skill, screenshot or doc.

## Local only — not shipped, not listed as stock

Machine-local free-provider seats (`free-*`) are created per machine; they are not shipped and
not listed as stock.

## Skills

- **Stock:** generic skills (engineering, research, creative, productivity, data, devops, security,
  automation, docs) that carry no personal data, no private names, no personal paths.
- **Private:** persona skills, private-account material, and anything naming a specific person,
  their machines or their business.

## Plugins

- **Stock:** every plugin built for the stack (powerkit, lobby, free-council, one-stack, privacy-shield,
  claude-ref, license-guard, …) ships built in — rule "All plugins stock in Rust Hermes".
- **Stock from the market:** generic market plugins (the installed set).
- **Private:** anything persona-based or tied to a private account.

## Repos

- **Public:** stack parts, hermes-stack, Hermes-Agent-Rs, shared tooling, skills packs.
- **Private:** persona/business repos and parts marked `"private": true` in `stack.json` (listed in
  the parts table without links).
