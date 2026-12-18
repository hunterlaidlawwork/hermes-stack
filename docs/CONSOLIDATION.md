# Consolidating a stack part

Rule: one stack, parts separate. Every part stays its own repo in a visible
folder; `hermes-stack` binds them with submodules, `stack.json`, per-part
`stack-part.json`, generated README blocks and one installer.

## New-part checklist

1. **Publish the part as its own public repo** under the stack org, default
   branch `main`, with LICENSE, README, `install.sh` and at least one pushed
   commit (a submodule must point at a commit).
2. **Add the self-description** `stack-part.json` with the 14 required fields:
   `name`, `tagline`, `what_it_is`, `why_it_exists`, `who_uses_it`, `inputs`,
   `outputs`, `interfaces` (`cli`, `http`, `plugins`), `health_check`,
   `install`, `depends_on`, `used_by`, `license`, `repo`.
3. **Add the README block** `## What this part is` (What / Why / Interfaces /
   Health / Depends on / Used by) if missing.
4. **Register the part** from the stack repo:
   ```sh
   cd hermes-stack
   ./scripts/add-part.sh <name> <git-url> --role "..." --why "..." --binary <bin>
   ```
   This runs `git submodule add -b main <url> <name>`, writes a manifest stub
   (including the submodule SHA) and sets `install_order` after the last part.
5. **Fill the manifest entry** in `stack.json`: `role`, `why`, `contract`
   (CLI/HTTP/plugin contract), `binary`, `hub` (port/health or `null`),
   `docs`, and the `self` mirror copied from the part's `stack-part.json`.
   Set `tier` (`core`, `addon`, `platform`) and `status` (`live`).
6. **Tell the docs**: update the README intro and install order if the new
   part changes them; add the part to any flow in `HOW-IT-WORKS.md`; cite the
   command or file that proves each new claim.
7. **Keep the tree live**:
   ```sh
   cargo run -- apply        # generates STACK:AUTO blocks in every part README + parts table
   cargo run -- check        # must pass: manifest, SHAs, docs, markers
   ```
   Commit the submodule, `stack.json`, `.gitmodules` and generated README
   changes (in each part repo, stage only the README/stack-part paths).
8. **Push and verify**:
   ```sh
   git ls-remote <part-url> HEAD
   git -C <part> rev-parse HEAD      # same SHA
   cargo run -- check
   ```
   `git clone --recurse-submodules <stack-url> /tmp/check && ./install.sh --list`
   must show the new part in the right order.
9. **Install/units**: add the part's own `install.sh`; if it needs a hub or
   timer, document the port/file/owner in `HOW-IT-WORKS.md`. `install.sh`
   derives order from `stack.json`, never from a hard-coded list.
10. **Pending parts**: register with `"status": "pending"`, no submodule yet;
    `stack-sync` skips pending entries and `install.sh` reports them skipped.
    Flip to `live` and add the submodule when the repo is published.

## Adding a new part to an existing tutorial flow

- If the part changes an existing flow, update that flow in `HOW-IT-WORKS.md`
  and re-run the verification commands listed there.
- Never copy code between parts; call the owning part's CLI or HTTP contract.
- After changing a part's interface: update its `stack-part.json`, README
  `## What this part is`, mirror in `stack.json`, `HOW-IT-WORKS.md` contract
  table, then `stack-sync apply` + `stack-sync check`.

## Updating submodule pointers after a part commit

```sh
cd hermes-stack
git -C <part> fetch origin main && git -C <part> checkout origin/main
NEW=$(git -C <part> rev-parse HEAD)
# update the part's "submodule_sha" in stack.json to $NEW
git add <part> stack.json
stack-sync apply                 # refresh each part README's generated block
stack-sync check                 # SHAs vs pushed HEAD, docs, manifest
git commit -m "stack: bump <part> to $(echo "$NEW" | cut -c1-7)"
git push origin main
```

`./scripts/pull.sh` keeps pinned commits; `./scripts/pull.sh --remote` moves
every submodule to latest `main` (review and commit the pointer bumps).

## Live update loop

- Manual: `stack-sync apply && stack-sync check`; watch: `stack-sync watch --interval 60`.
- Timer: copy `deploy/systemd/user/hermes-stack-sync.{service,timer}` to
  `~/.config/systemd/user/`, set `WorkingDirectory` / `HERMES_STACK_ROOT` to
  your checkout path, `systemctl --user daemon-reload && systemctl --user
  enable --now hermes-stack-sync.timer`. It runs `stack-sync apply --quiet &&
  stack-sync check --quiet` every 5 minutes.
- CI: `.github/workflows/stack-sync.yml` runs `cargo test --locked`,
  `cargo build --release --locked` and `stack-sync check` on every push/PR.

## Rule

A part change updates the stack: bump `stack-part.json` + `hermes-stack`
submodule, run `stack-sync apply` so every part's generated stack block stays
live; never leave drift.
