# Stock vs private — what ships with Hermes and what stays private

Rule: everything generic ships stock; anything that is a persona, a private business, or a
machine-local seat stays private/local.

## Stock — public (ship with Hermes and Hermes-Agent-Rs)

18 domain profiles. Any user can install them; no personal data, no business names, no personas.

| Group | Profiles |
|---|---|
| Build & operate | repo-engineer, sysadmin, web-builder, local-models, red-team, orchestrator |
| Knowledge work | 3d-print-lab, game-dev, researcher, writer, career, data-science, finance, legal, growth, creative, productivity, automation |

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
