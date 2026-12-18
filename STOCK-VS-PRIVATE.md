# Stock vs private — what ships with Hermes and what stays Hunter's

Decision (2026-12-18, revised). Rule: everything generic ships stock; anything that is a persona,
Hunter's business, or a machine-local seat stays private/local.

## Stock — public (ship with Hermes and Hermes-Agent-Rs)

18 domain profiles. Any user can install them; no personal data, no business names, no personas.

| Group | Profiles |
|---|---|
| Build & operate | repo-engineer, sysadmin, web-builder, local-models, red-team, orchestrator |
| Knowledge work | 3d-print-lab, game-dev, researcher, writer, career, data-science, finance, legal, growth, creative, productivity, automation |

Source of truth: `hermes-powerkit/assets/team.json` (public repo).

## Private — Hunter only (never in a public repo, release, skill, screenshot or doc)

| Profile | Why |
|---|---|
| eni | companion persona |
| sable-true-jailbreak | adversarial mentor persona |
| arena-storefront | Hunter's storefront business (Arena / Demiurge) |

## Local only — not shipped, not listed as stock

| Profiles | Why |
|---|---|
| free-google-ai-studio, free-openrouter, free-ovhcloud-ai-endpoints | machine-local free provider seats |

## Skills

- **Stock:** generic skills (engineering, research, creative, productivity, data, devops, security,
  automation, docs) that carry no personal data, no private names, no personal paths.
- **Private:** persona skills, jailbreak material, and anything naming Hunter, LO, ENI, Sable,
  his machines, or his business.

## Plugins

- **Stock:** every plugin built for the stack (powerkit, lobby, free-council, one-stack, privacy-shield,
  claude-ref, license-guard, …) ships built in — rule "All plugins stock in Rust Hermes".
- **Stock from the market:** generic market plugins (the installed set).
- **Private:** anything persona-based or tied to Hunter's private accounts.

## Repos

- **Public:** stack parts, hermes-stack, shared tooling, skills packs.
- **Private:** Hermes-Agent-Rs until persona fixtures are scrubbed; persona/business repos.
