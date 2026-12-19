# Contributing

One stack, parts separate in the `hermes-stack` umbrella repo.

1. **A new capability belongs in an existing part if that part owns the job.**
   Copy no code between parts; each part stays its own repo with its own
   `Cargo.toml`, `install.sh`, LICENSE and `stack-part.json`.
2. **Every part explains itself.** Update `stack-part.json` and the README
   `## What this part is` block whenever the interface, health check or
   dependencies change. The manifest mirrors those fields.
3. **Adding a part** is a checklist: follow `docs/CONSOLIDATION.md` and run
   `./scripts/add-part.sh <name> <git-url>`; it adds the submodule, a manifest
   entry stub and reminds you to update `install_order`.
4. **After committing in a part**, bump the submodule pointer and manifest
   `submodule_sha` in `hermes-stack`, then run `stack-sync apply` so every
   part's generated stack block stays live. `stack-sync check` must pass.
5. **Snippets in docs must run.** Keep claims measured and cite the command or
   file that proves them. Mark anything unverified as `to verify`.
6. **Rust first.** Logic lives in Rust; shell is thin glue around Rust binaries.
7. Commit messages: Conventional Commits (`<type>(<scope>): <imperative summary>`). Run
   `sh -n` on shell scripts and `cargo test --locked` in `hermes-stack`.
8. Branches, CI gates, tags, releases and repo settings are fixed by
   [`GIT-STANDARD.md`](GIT-STANDARD.md). Read it before changing a workflow or cutting a release.

