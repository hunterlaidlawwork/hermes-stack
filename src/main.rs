//! stack-sync — keep the hermes-stack umbrella and its part repos in sync.
//!
//! Canonical sources live in this repo: `stack.json` (manifest), `POSITIONING.md`
//! (why this stack is better / build paradigm excerpt) and `HOW-IT-WORKS.md`.
//!
//! Commands:
//!   check                 exit non-zero on drift: stack-part.json vs manifest,
//!                         submodule SHAs vs pushed part HEADs, missing docs or blocks
//!   apply                 write/update generated STACK:AUTO blocks in every live part
//!                         README and the live parts table in this repo's README
//!   watch [--interval N]  apply + check every N seconds (default 60)
//!
//! Global options: `--root DIR` (default: current directory), `--quiet`,
//! `--no-remote` (skip `git ls-remote` HEAD checks in `check`).

use serde_json::Value;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::thread;
use std::time::Duration;

const ORG: &str = "Hermes-cli-rs";
const STACK_REPO: &str = "hermes-stack";
const LIVE: &str = "live";
const PENDING: &str = "pending";
const PART_BLOCK: &str = "stack";
const PARTS_BLOCK: &str = "parts";
const START: &str = "STACK:AUTO:START";
const END: &str = "STACK:AUTO:END";
const EXCERPT_START: &str = "<!-- EXCERPT:START -->";
const EXCERPT_END: &str = "<!-- EXCERPT:END -->";
const REQUIRED_SELF_FIELDS: &[&str] = &[
    "name",
    "tagline",
    "what_it_is",
    "why_it_exists",
    "who_uses_it",
    "inputs",
    "outputs",
    "interfaces",
    "health_check",
    "install",
    "depends_on",
    "used_by",
    "license",
    "repo",
];

struct Opts {
    root: PathBuf,
    quiet: bool,
    no_remote: bool,
    interval: u64,
}

fn start_marker(name: &str) -> String {
    format!("<!-- {START} {name} -->")
}

fn end_marker(name: &str) -> String {
    format!("<!-- {END} {name} -->")
}

fn read_text(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))
}

fn git_out(cwd: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .current_dir(cwd)
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env(
            "GIT_SSH_COMMAND",
            "ssh -o BatchMode=yes -o ConnectTimeout=15",
        )
        .output()
        .map_err(|e| format!("run git {}: {e}", args.join(" ")))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!(
            "git {} failed in {}: {}",
            args.join(" "),
            cwd.display(),
            err.trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn load_manifest(root: &Path) -> Result<Value, String> {
    let text = read_text(&root.join("stack.json"))?;
    let v: Value = serde_json::from_str(&text).map_err(|e| format!("stack.json: {e}"))?;
    if !v.get("parts").map(|p| p.is_array()).unwrap_or(false) {
        return Err("stack.json: parts[] missing".into());
    }
    Ok(v)
}

fn parts<'a>(manifest: &'a Value, status: &str) -> Vec<&'a Value> {
    let mut out: Vec<&Value> = manifest["parts"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter(|p| {
                    let st = p.get("status").and_then(|s| s.as_str()).unwrap_or(LIVE);
                    if status == "all" {
                        true
                    } else {
                        st == status
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    out.sort_by_key(|p| {
        p.get("install_order")
            .and_then(|n| n.as_u64())
            .unwrap_or(u64::MAX)
    });
    out
}

fn is_private(p: &Value) -> bool {
    p.get("private").and_then(|v| v.as_bool()).unwrap_or(false)
}

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(|x| x.as_str()).unwrap_or("")
}

fn excerpt(root: &Path) -> Result<String, String> {
    let text = read_text(&root.join("POSITIONING.md"))?;
    let a = text
        .find(EXCERPT_START)
        .ok_or("POSITIONING.md: missing EXCERPT:START marker")?;
    let b = text[a..]
        .find(EXCERPT_END)
        .ok_or("POSITIONING.md: missing EXCERPT:END marker")?
        + a;
    let body = text[a + EXCERPT_START.len()..b].trim();
    if body.is_empty() {
        return Err("POSITIONING.md: excerpt is empty".into());
    }
    Ok(body.to_string())
}

fn replace_block(doc: &str, name: &str, inner: &str) -> Result<String, String> {
    let sm = start_marker(name);
    let em = end_marker(name);
    let replacement = format!("{sm}\n{}\n{em}", inner.trim());
    if let Some(a) = doc.find(&sm) {
        let rest = &doc[a..];
        let rel_end = rest
            .find(&em)
            .ok_or_else(|| format!("missing end marker for {name}"))?;
        let end_abs = a + rel_end + em.len();
        let mut out = String::with_capacity(doc.len() + replacement.len());
        out.push_str(&doc[..a]);
        out.push_str(&replacement);
        out.push_str(&doc[end_abs..]);
        return Ok(out);
    }
    if let Some(idx) = doc.find("\n## About\n") {
        let mut out = String::with_capacity(doc.len() + replacement.len() + 4);
        out.push_str(&doc[..idx]);
        out.push_str("\n\n");
        out.push_str(&replacement);
        out.push('\n');
        out.push_str(&doc[idx..]);
        return Ok(out);
    }
    let mut out = doc.trim_end().to_string();
    out.push_str("\n\n");
    out.push_str(&replacement);
    out.push('\n');
    Ok(out)
}

/// The commit a generated block describes. When the part's HEAD is our own
/// `stack-sync:` block commit, walk back to the first non-sync ancestor so the
/// block text stays stable after the block commit lands.
fn sync_base_sha(part_dir: &Path, fallback: &str) -> String {
    let log = match git_out(part_dir, &["log", "--format=%H%x09%s", "-n", "8"]) {
        Ok(l) => l,
        Err(_) => return fallback.to_string(),
    };
    for line in log.lines() {
        let mut it = line.splitn(2, '\t');
        let sha = it.next().unwrap_or("");
        let subject = it.next().unwrap_or("");
        if sha.is_empty() || subject.starts_with("stack-sync:") {
            continue;
        }
        return sha.to_string();
    }
    fallback.to_string()
}

fn short(sha: &str) -> String {
    sha.chars().take(7).collect()
}

fn repo_url(part: &Value) -> String {
    let r = s(part, "repo").to_string();
    if r.is_empty() {
        format!("https://github.com/{ORG}/{}.git", s(part, "name"))
    } else {
        r
    }
}

fn git_web_file(path: &str) -> String {
    format!("https://github.com/{ORG}/{STACK_REPO}/blob/main/{path}")
}

fn render_part_block(manifest: &Value, excerpt: &str, part: &Value, _base_sha: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    lines.push(format!(
        "<!-- generated by {STACK_REPO} stack-sync; edit stack.json / POSITIONING.md / HOW-IT-WORKS.md there, then run: stack-sync apply -->"
    ));
    lines.push("### Why this stack is better".to_string());
    lines.push(String::new());
    lines.push(excerpt.trim().to_string());
    lines.push(String::new());
    lines.push("#### The live stack".to_string());
    lines.push(String::new());
    lines.push("| Part | Role |".to_string());
    lines.push("|---|---|".to_string());
    for p in parts(manifest, LIVE) {
        let name = s(p, "name");
        if is_private(p) {
            lines.push(format!("| {} | {} |", name, s(p, "role")));
        } else {
            lines.push(format!(
                "| [{}]({}) | {} |",
                name,
                repo_url(p),
                s(p, "role")
            ));
        }
    }
    let pending: Vec<String> = parts(manifest, PENDING)
        .iter()
        .map(|p| s(p, "name").to_string())
        .collect();
    if !pending.is_empty() {
        lines.push(String::new());
        lines.push(format!(
            "Pending (not in the manifest submodules yet): {}",
            pending.join(", ")
        ));
    }
    lines.push(String::new());
    lines.push(format!(
        "- **How it works together:** [HOW-IT-WORKS.md]({})",
        git_web_file("HOW-IT-WORKS.md")
    ));
    lines.push(format!(
        "- **Stack manifest:** [stack.json]({}) · stack version `{}` · this part `{}` (commit record lives in stack.json, not here: a part README citing its own commit hash can never be committed in sync)",
        git_web_file("stack.json"),
        s(manifest, "version"),
        s(part, "name")
    ));
    lines.push(format!(
        "- **Self-description:** `stack-part.json` · **Canonical excerpt:** [POSITIONING.md]({})",
        git_web_file("POSITIONING.md")
    ));
    lines.join("\n")
}

fn render_parts_table(manifest: &Value) -> String {
    let mut lines: Vec<String> = Vec::new();
    lines.push("| Part | Role | Why it matters | Repo | Self-description | Commit |".to_string());
    lines.push("|---|---|---|---|---|---|".to_string());
    for p in parts(manifest, "all") {
        let name = s(p, "name");
        let status = p.get("status").and_then(|x| x.as_str()).unwrap_or(LIVE);
        let private = is_private(p);
        let url = repo_url(p);
        let link = if private {
            format!("{name} (private — not linked)")
        } else {
            format!("[{name}]({url})")
        };
        let self_link = if status == LIVE && !private {
            format!("[stack-part.json](https://github.com/{ORG}/{name}/blob/main/stack-part.json)")
        } else {
            "—".to_string()
        };
        let repo_col = if private { "—" } else { url.as_str() };
        let commit = if private {
            "—".to_string()
        } else {
            p.get("submodule_sha")
                .and_then(|x| x.as_str())
                .map(short)
                .unwrap_or_else(|| "—".to_string())
        };
        let role = if status == PENDING {
            format!("{} (pending)", s(p, "role"))
        } else {
            s(p, "role").to_string()
        };
        lines.push(format!(
            "| **{link}** | {role} | {} | {repo_col} | {self_link} | `{commit}` |",
            s(p, "why")
        ));
    }
    lines.join("\n")
}

fn cmd_apply(root: &Path, quiet: bool) -> Result<usize, String> {
    let manifest = load_manifest(root)?;
    let ex = excerpt(root)?;
    let mut changed = 0usize;

    // README parts table in this repo.
    let readme_path = root.join("README.md");
    if let Ok(doc) = read_text(&readme_path) {
        if doc.contains(&start_marker(PARTS_BLOCK)) {
            let table = render_parts_table(&manifest);
            let new = replace_block(&doc, PARTS_BLOCK, &table)?;
            if new != doc {
                fs::write(&readme_path, new).map_err(|e| format!("write README.md: {e}"))?;
                changed += 1;
                if !quiet {
                    println!("updated README.md (parts table)");
                }
            }
        }
    }

    for p in parts(&manifest, LIVE) {
        let name = s(p, "name");
        let path = s(p, "path");
        if path.is_empty() {
            return Err(format!("manifest part {name}: missing path"));
        }
        let dir = root.join(path);
        let readme = dir.join("README.md");
        let doc = read_text(&readme)?;
        let fallback = p
            .get("submodule_sha")
            .and_then(|x| x.as_str())
            .unwrap_or("");
        let base = sync_base_sha(&dir, fallback);
        let block = render_part_block(&manifest, &ex, p, &base);
        let new = replace_block(&doc, PART_BLOCK, &block)?;
        if new != doc {
            fs::write(&readme, new).map_err(|e| format!("write {}: {e}", readme.display()))?;
            changed += 1;
            if !quiet {
                println!("updated {path}/README.md");
            }
        }
    }
    Ok(changed)
}

fn check_part(root: &Path, p: &Value, errors: &mut Vec<String>, no_remote: bool) {
    let name = s(p, "name");
    let path = s(p, "path");
    let prefix = format!("{name}:");
    if path.is_empty() {
        errors.push(format!("{prefix} manifest path is empty"));
        return;
    }
    let dir = root.join(path);
    if is_private(p) && !dir.join(".git").exists() {
        // Private parts are not cloneable by public CI; skip when not checked out.
        return;
    }
    if !dir.is_dir() {
        if is_private(p) {
            return;
        }
        errors.push(format!(
            "{prefix} folder {path} missing (submodule not initialized?)"
        ));
        return;
    }
    // 1. stack-part.json matches the manifest mirror.
    let sp_path = dir.join("stack-part.json");
    match read_text(&sp_path).and_then(|t| {
        serde_json::from_str::<Value>(&t).map_err(|e| format!("stack-part.json: {e}"))
    }) {
        Ok(sp) => {
            match p.get("self").filter(|x| x.is_object()) {
                Some(mirror) => {
                    for field in REQUIRED_SELF_FIELDS {
                        let a = sp.get(*field);
                        let b = mirror.get(*field);
                        if a.is_none() {
                            errors
                                .push(format!("{prefix} stack-part.json missing field `{field}`"));
                        } else if a != b {
                            errors.push(format!(
                                "{prefix} stack-part.json field `{field}` differs from stack.json self"
                            ));
                        }
                    }
                }
                None => errors.push(format!("{prefix} manifest missing self mirror object")),
            }
            if s(&sp, "repo") != s(p, "repo") {
                errors.push(format!(
                    "{prefix} stack-part.json repo differs from manifest"
                ));
            }
        }
        Err(e) => errors.push(format!("{prefix} {e}")),
    }
    // 2. docs ref and README generated block.
    let docs = s(p, "docs");
    if !docs.starts_with("http") && !docs.is_empty() && !dir.join(docs).exists() {
        errors.push(format!("{prefix} docs ref `{docs}` missing under {path}/"));
    }
    match read_text(&dir.join("README.md")) {
        Ok(readme) => {
            if !readme.contains(&start_marker(PART_BLOCK))
                || !readme.contains(&end_marker(PART_BLOCK))
            {
                errors.push(format!("{prefix} README missing STACK:AUTO block"));
            }
        }
        Err(e) => errors.push(format!("{prefix} {e}")),
    }
    // 3. Submodule SHAs: recorded gitlink == checked-out HEAD == pushed HEAD.
    let gitlink = git_out(root, &["ls-tree", "HEAD", "--", path])
        .ok()
        .and_then(|line| {
            line.split_whitespace()
                .nth(2)
                .filter(|sha| sha.len() == 40 && sha.chars().all(|c| c.is_ascii_hexdigit()))
                .map(|s| s.to_string())
        });
    let head = git_out(&dir, &["rev-parse", "HEAD"]).ok();
    let recorded = p
        .get("submodule_sha")
        .and_then(|x| x.as_str())
        .unwrap_or("");
    match (gitlink.clone(), head.clone()) {
        (Some(g), Some(h)) => {
            if g != h {
                errors.push(format!(
                    "{prefix} submodule worktree {} != recorded gitlink {}",
                    short(&h),
                    short(&g)
                ));
            }
            if !recorded.is_empty() && recorded != g {
                errors.push(format!(
                    "{prefix} stack.json submodule_sha {} != gitlink {}",
                    short(recorded),
                    short(&g)
                ));
            }
            if !no_remote && !is_private(p) {
                match git_out(root, &["ls-remote", &repo_url(p), "HEAD"]) {
                    Ok(out) => match out.split_whitespace().next() {
                        Some(remote) if remote == g => {}
                        Some(remote) => errors.push(format!(
                            "{prefix} submodule {} != pushed HEAD {}",
                            short(&g),
                            short(remote)
                        )),
                        None => errors.push(format!("{prefix} ls-remote returned no HEAD")),
                    },
                    Err(e) => errors.push(format!("{prefix} remote check failed: {e}")),
                }
            }
        }
        (g, h) => {
            if g.is_none() {
                errors.push(format!(
                    "{prefix} not a submodule in HEAD (no gitlink for {path})"
                ));
            }
            if h.is_none() {
                errors.push(format!("{prefix} cannot read checked-out HEAD in {path}"));
            }
        }
    }
}

fn cmd_check(root: &Path, quiet: bool, no_remote: bool) -> Result<(), Vec<String>> {
    let mut errors: Vec<String> = Vec::new();
    let manifest = match load_manifest(root) {
        Ok(m) => m,
        Err(e) => return Err(vec![e]),
    };
    for rel in [
        "stack.json",
        "POSITIONING.md",
        "HOW-IT-WORKS.md",
        "stack-part.json",
    ] {
        if !root.join(rel).is_file() {
            errors.push(format!("canonical file {rel} missing"));
        }
    }
    if let Err(e) = excerpt(root) {
        errors.push(e);
    }
    // Own self-description present + matches name/license.
    match read_text(&root.join("stack-part.json")) {
        Ok(t) => match serde_json::from_str::<Value>(&t) {
            Ok(sp) => {
                for field in REQUIRED_SELF_FIELDS {
                    if sp.get(*field).is_none() {
                        errors.push(format!("stack-part.json: missing field `{field}`"));
                    }
                }
                if s(&sp, "name") != s(&manifest, "name") {
                    errors.push("stack-part.json name != stack.json name".into());
                }
            }
            Err(e) => errors.push(format!("stack-part.json: {e}")),
        },
        Err(e) => errors.push(e),
    }
    // README parts-table markers.
    match read_text(&root.join("README.md")) {
        Ok(doc) => {
            if !doc.contains(&start_marker(PARTS_BLOCK)) || !doc.contains(&end_marker(PARTS_BLOCK))
            {
                errors.push("README.md missing STACK:AUTO parts markers".into());
            }
        }
        Err(e) => errors.push(e),
    }
    let live = parts(&manifest, LIVE);
    for p in &live {
        check_part(root, p, &mut errors, no_remote);
    }
    if errors.is_empty() {
        if !quiet {
            println!(
                "stack-sync check: OK ({} live part(s), {} pending)",
                live.len(),
                parts(&manifest, PENDING).len()
            );
        }
        Ok(())
    } else {
        Err(errors)
    }
}

fn print_errors(errors: &[String]) {
    eprintln!("stack-sync check: DRIFT ({} issue(s))", errors.len());
    for e in errors {
        eprintln!("  - {e}");
    }
}

fn watch(root: &Path, interval: u64, no_remote: bool, quiet: bool) {
    loop {
        let applied = cmd_apply(root, true);
        match applied {
            Ok(n) if n > 0 && !quiet => println!("stack-sync watch: applied {n} update(s)"),
            Err(e) => eprintln!("stack-sync watch: apply failed: {e}"),
            _ => {}
        }
        if let Err(errors) = cmd_check(root, true, no_remote) {
            print_errors(&errors);
        } else if !quiet {
            println!("stack-sync watch: clean");
        }
        thread::sleep(Duration::from_secs(interval.max(1)));
    }
}

fn usage() -> String {
    format!(
        "stack-sync {version} — keep the {STACK_REPO} parts in sync\n\n\
         Usage: stack-sync [--root DIR] [--quiet] [--no-remote] <check|apply|watch [--interval N]>\n\n\
         Commands:\n  \
         check                 exit non-zero on drift (manifest, submodule SHAs, docs, blocks)\n  \
         apply                 refresh generated STACK:AUTO blocks in part READMEs + parts table\n  \
         watch [--interval N]  apply + check every N seconds (default 60)\n\n\
         Options:\n  \
         --root DIR            stack checkout root (default: current directory or $HERMES_STACK_ROOT)\n  \
         --quiet               suppress success/update chatter; errors still print\n  \
         --no-remote           check skips `git ls-remote` pushed-HEAD verification\n  \
         -h, --help            show this help\n  \
         -V, --version         show version\n",
        version = env!("CARGO_PKG_VERSION")
    )
}

fn parse_args() -> Result<(Opts, String), String> {
    let mut args = env::args().skip(1);
    let mut root: Option<PathBuf> = env::var_os("HERMES_STACK_ROOT").map(PathBuf::from);
    let mut quiet = false;
    let mut no_remote = false;
    let mut interval = 60u64;
    let mut cmd: Option<String> = None;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--root" => {
                let v = args.next().ok_or("--root needs a path")?;
                root = Some(PathBuf::from(v));
            }
            "--quiet" | "-q" => quiet = true,
            "--no-remote" => no_remote = true,
            "--interval" => {
                let v = args.next().ok_or("--interval needs seconds")?;
                interval = v
                    .parse::<u64>()
                    .map_err(|_| "--interval must be a number")?;
            }
            "-h" | "--help" => {
                print!("{}", usage());
                std::process::exit(0);
            }
            "-V" | "--version" => {
                println!("stack-sync {}", env!("CARGO_PKG_VERSION"));
                std::process::exit(0);
            }
            other if other.starts_with('-') => return Err(format!("unknown option {other}")),
            other => {
                if cmd.is_some() {
                    return Err(format!("unexpected argument {other}"));
                }
                cmd = Some(other.to_string());
            }
        }
    }
    let cmd = cmd.ok_or("missing command (check | apply | watch)")?;
    if !matches!(cmd.as_str(), "check" | "apply" | "watch") {
        return Err(format!("unknown command {cmd} (check | apply | watch)"));
    }
    let root = root.unwrap_or(env::current_dir().map_err(|e| e.to_string())?);
    Ok((
        Opts {
            root,
            quiet,
            no_remote,
            interval,
        },
        cmd,
    ))
}

fn main() -> ExitCode {
    let (opts, cmd) = match parse_args() {
        Ok(v) => v,
        Err(e) => {
            eprintln!("stack-sync: {e}\n\n{}", usage());
            return ExitCode::from(2);
        }
    };
    let root = match opts.root.canonicalize() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("stack-sync: root {}: {e}", opts.root.display());
            return ExitCode::from(2);
        }
    };
    match cmd.as_str() {
        "apply" => match cmd_apply(&root, opts.quiet) {
            Ok(n) => {
                if !opts.quiet {
                    println!("stack-sync apply: {n} file(s) updated");
                }
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("stack-sync apply: {e}");
                ExitCode::FAILURE
            }
        },
        "check" => match cmd_check(&root, opts.quiet, opts.no_remote) {
            Ok(()) => ExitCode::SUCCESS,
            Err(errors) => {
                print_errors(&errors);
                ExitCode::FAILURE
            }
        },
        "watch" => {
            watch(&root, opts.interval, opts.no_remote, opts.quiet);
            ExitCode::SUCCESS
        }
        _ => ExitCode::from(2),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replace_block_replaces_between_markers() {
        let doc = "# T\n\n<!-- STACK:AUTO:START stack -->\nold\n<!-- STACK:AUTO:END stack -->\n\n## About\nx\n";
        let out = replace_block(doc, "stack", "new body").unwrap();
        assert!(out
            .contains("<!-- STACK:AUTO:START stack -->\nnew body\n<!-- STACK:AUTO:END stack -->"));
        assert!(!out.contains("old"));
        assert!(out.ends_with("## About\nx\n"));
    }

    #[test]
    fn replace_block_inserts_before_about_when_missing() {
        let doc = "# T\n\n## About\nbody\n";
        let out = replace_block(doc, "stack", "hello").unwrap();
        let about = out.find("## About").unwrap();
        let start = out.find("STACK:AUTO:START").unwrap();
        assert!(start < about);
        assert!(out.contains("hello"));
    }

    #[test]
    fn short_sha_is_seven_chars() {
        assert_eq!(short("0123456789abcdef"), "0123456");
    }

    #[test]
    fn private_parts_are_listed_without_links() {
        let manifest: Value = serde_json::from_str(
            r#"{"version":"0.1.0","parts":[
                {"name":"pub-rs","status":"live","role":"public part","why":"w","repo":"https://github.com/org/pub-rs","install_order":1,"submodule_sha":"0123456789abcdef0123456789abcdef01234567"},
                {"name":"priv-rs","status":"live","private":true,"role":"private part","why":"w","repo":"https://github.com/org/priv-rs","install_order":2,"submodule_sha":"89abcdef0123456789abcdef0123456789abcdef"}
            ]}"#,
        )
        .unwrap();
        let table = render_parts_table(&manifest);
        assert!(table.contains("[pub-rs](https://github.com/org/pub-rs)"));
        assert!(table.contains("priv-rs (private — not linked)"));
        assert!(!table.contains("github.com/org/priv-rs"));
        let block = render_part_block(
            &manifest,
            "excerpt",
            &manifest["parts"][0],
            "0123456789abcdef0123456789abcdef01234567",
        );
        assert!(block.contains("| [pub-rs](https://github.com/org/pub-rs) | public part |"));
        assert!(block.contains("| priv-rs | private part |"));
        assert!(!block.contains("github.com/org/priv-rs"));
    }
}
