# Phase 1: CLI & Art - Research

**Researched:** 2026-03-27
**Domain:** Rust CLI parsing (clap 4), ANSI logo rendering, focused-scan dispatch
**Confidence:** HIGH

---

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

- **D-01:** Replace current clap `SubCommand` enum with a single optional positional `String` argument. Match the string manually against known tech names and aliases.
- **D-02:** Alias map (short aliases only):
  - `kubernetes` | `k8s`
  - `terraform` | `tf`
  - `ansible` (no alias)
  - `github-actions` | `gha`
  - `docker` (no alias)
  - `gitops` | `flux` | `argocd` | `argo`
  - `git` (no alias)
- **D-03:** When `tech` is `None`, run the existing full scan (default behavior unchanged).
- **D-04:** Neofetch-style detailed ASCII art logos, ~15-20 lines tall. Depict recognizable shape/symbol per technology.
- **D-05:** Single brand color per logo via ANSI escape codes:
  - Kubernetes: Blue (#326CE5)
  - Terraform: Purple (#7B42BC)
  - Ansible: Red (#EE0000)
  - GitHub Actions: White/Gray
  - Docker: Cyan (#2496ED)
  - GitOps (Flux+ArgoCD): Blue (#316CE4)
  - Git: Orange (#F05032)
- **D-06:** Colors stripped when `NO_COLOR` is set or `--no-color` flag is used (existing `strip_ansi` infrastructure handles this).
- **D-07:** Valid tech requested but not detected: show logo anyway with friendly message ("Not detected in this repository") + tip about what opsfetch looks for. Exit code 0.
- **D-08:** Unknown tech name: print to stderr listing all supported technologies with aliases. Exit code 1.
- **D-09:** Rename from `flux` to `gitops`. `opsfetch gitops` shows both Flux CD and ArgoCD data. `flux`, `argocd`, and `argo` are aliases for `gitops`.

### Claude's Discretion

- Logo exact dimensions and ASCII art details (within the ~15-20 line height guideline)
- Internal code structure for the alias matching (HashMap, match arms, etc.)
- How to structure the "not detected" tip messages per technology

### Deferred Ideas (OUT OF SCOPE)

None — discussion stayed within phase scope.
</user_constraints>

---

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| CLI-01 | User can run `opsfetch <tech>` to view focused info for one technology | D-01: positional arg dispatch replaces SubCommand enum |
| CLI-02 | User can use aliases (k8s, tf, gha) interchangeably with full names | D-02: alias map; manual string matching in dispatch function |
| CLI-03 | User sees clear error message when requested tech is not detected in the repo | D-07/D-08: two error cases with distinct behavior |
| CLI-04 | User can combine tech arg with --json for JSON output of that tech's stats | Existing `cli.json` flag path in `main.rs` already handles this |
| CLI-05 | User can combine tech arg with --minimal for single-column layout | Existing `opts.minimal` path in `render_focused` already handles this |
| ART-01 | Each of the 7 supported technologies has a hardcoded ASCII art logo | 3 new logos needed (terraform, docker, git); 1 renamed (flux→gitops) |
| ART-02 | Logos render in brand colors by default | Embed ANSI truecolor escapes in `&[&str]` constants in `art.rs` |
| ART-03 | Logos render without color when NO_COLOR is set | `render_with_logo` already calls `strip_ansi`; no new work needed |
| ART-04 | Tech view uses side-by-side layout (logo left, stats right) | `render_focused` + `render_with_logo` already implement this |
</phase_requirements>

---

## Summary

Phase 1 is an in-place refactor and extension of the existing CLI dispatch machinery plus new ASCII art assets. No new collector logic is needed — this phase is purely about routing (`config.rs`, `main.rs`), data shape (`scanner.rs` `FocusedResult` enum), display logic (`display_sub.rs`), and logo artwork (`art.rs`).

The existing architecture already handles the hard problems: `render_with_logo` does the side-by-side layout, `strip_ansi` handles NO_COLOR, `RenderOpts` carries the `--minimal` and `--no-color` flags, and four focused-scan functions already exist. The work is to (a) replace four `SubCommand` variants with a `tech: Option<String>` positional arg and manual alias resolution, (b) extend `FocusedResult` with three new variants (`Docker`, `Terraform`, `Git`) and their scan functions, (c) add three missing logos and update one existing logo name, and (d) wire "not detected" vs "unknown tech" error paths.

The alias matching decision (D-01) trades clap's automatic subcommand help for manual string matching. This is intentional — it gives simpler UX (`opsfetch k8s`) but requires the implementation to produce its own "unknown tech" error message to stderr (D-08). The `--help` text must document the positional arg and all supported names.

**Primary recommendation:** Implement alias resolution as a single function `resolve_tech(s: &str) -> Option<TechKind>` returning a typed enum, then match on `TechKind` everywhere. Keep the enum private to `scanner.rs` or define it in `config.rs`.

---

## Standard Stack

### Core
| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| clap 4 | 4.x (already in Cargo.toml) | CLI parsing; `#[arg(index = 1)]` positional arg | Already the project CLI library |
| owo-colors 4 | 4.x (already in Cargo.toml) | Truecolor ANSI in logos via `.truecolor(r, g, b)` | Already used in LOC bar |

No new dependencies are needed for this phase. Everything required already exists in Cargo.toml.

**Installation:** No new packages to install.

---

## Architecture Patterns

### Recommended Project Structure

No new files or directories are needed. All changes are in-place edits to existing files:

```
src/
├── config.rs        -- Replace SubCommand enum; add tech: Option<String> positional arg
├── main.rs          -- Replace focused_scan SubCommand match; add alias resolution call; add unknown-tech error path
├── scanner.rs       -- Extend FocusedResult with Docker/Terraform/Git; add scan_docker/scan_terraform/scan_git
├── display_sub.rs   -- Add build_docker_detail/build_terraform_detail/build_git_detail; update build_focused_info
└── art.rs           -- Rename LOGO_FLUX→LOGO_GITOPS; add LOGO_TERRAFORM, LOGO_DOCKER, LOGO_GIT
```

### Pattern 1: Positional Arg with Manual Alias Resolution

**What:** Replace `#[command(subcommand)] pub command: Option<SubCommand>` with `#[arg(index = 1)] pub tech: Option<String>` in `config.rs`. Resolve the string to a typed `TechKind` enum in `main.rs` before dispatch.

**When to use:** When you want free-form aliases that don't map 1:1 to clap subcommand names, and when you want a unified error message for unknown inputs.

**Example:**
```rust
// src/config.rs — replace SubCommand with positional arg
#[derive(Parser, Debug)]
#[command(name = "opsfetch", version, about = "GitOps fetch — neofetch for homelab repos")]
pub struct Cli {
    /// Technology to inspect (kubernetes/k8s, terraform/tf, ansible,
    /// github-actions/gha, docker, gitops/flux/argocd/argo, git).
    /// Omit to run the full scan.
    #[arg(index = 1, value_name = "TECH")]
    pub tech: Option<String>,

    // ... existing flags unchanged ...
}
// SubCommand enum is deleted entirely.
```

```rust
// src/main.rs — alias resolution
#[derive(Debug, Clone, Copy)]
enum TechKind {
    Kubernetes,
    Terraform,
    Ansible,
    GithubActions,
    Docker,
    GitOps,
    Git,
}

fn resolve_tech(s: &str) -> Option<TechKind> {
    match s.to_ascii_lowercase().as_str() {
        "kubernetes" | "k8s"                    => Some(TechKind::Kubernetes),
        "terraform"  | "tf"                     => Some(TechKind::Terraform),
        "ansible"                               => Some(TechKind::Ansible),
        "github-actions" | "gha"                => Some(TechKind::GithubActions),
        "docker"                                => Some(TechKind::Docker),
        "gitops" | "flux" | "argocd" | "argo"   => Some(TechKind::GitOps),
        "git"                                   => Some(TechKind::Git),
        _                                       => None,
    }
}
```

### Pattern 2: FocusedResult Extension

**What:** Add three new variants to `FocusedResult` in `scanner.rs` and three matching `scan_*` functions.

**Example:**
```rust
// src/scanner.rs — extend FocusedResult
#[derive(Debug, Serialize)]
#[serde(tag = "type", content = "data")]
pub enum FocusedResult {
    K8s(Option<K8sInfo>),
    Ansible(Option<AnsibleInfo>),
    GitOps(GitOpsInfo),          // renamed from Flux
    GithubActions(CicdInfo),
    Terraform(Option<TerraformInfo>),  // new
    Docker(ContainerInfo),             // new
    Git(GitInfo),                      // new
}
```

Note: `TerraformInfo` already exists in `src/iac/terraform.rs`. `ContainerInfo` is in `src/container/mod.rs`. `GitInfo` is in `src/git/mod.rs`. All three are `#[derive(Serialize, Default)]`.

### Pattern 3: ANSI-Colored Logo Constants

**What:** Embed truecolor ANSI escapes directly in `&[&str]` logo constants. `render_with_logo` already passes raw logo strings through when `use_color` is true, and calls `strip_ansi` when false.

**How to embed color:** Use `\x1b[38;2;R;G;Bm` (foreground truecolor) and `\x1b[0m` (reset) inline in raw string literals.

**Example (Kubernetes Blue #326CE5 = rgb 50, 108, 229):**
```rust
pub const LOGO_K8S: &[&str] = &[
    "\x1b[38;2;50;108;229m        ╭────────────╮        \x1b[0m",
    "\x1b[38;2;50;108;229m    ╭───┤  ●       ●  ├───╮   \x1b[0m",
    // ... more lines ...
    "\x1b[38;2;50;108;229m    ╰───┤  Kubernetes ├───╯   \x1b[0m",
];
```

This approach is already documented in `art.rs` comments: "Lines may contain ANSI escape codes — logo_width() and strip_ansi() handle them correctly."

**Color values for logos:**
| Technology | Hex | RGB |
|------------|-----|-----|
| Kubernetes | #326CE5 | 50, 108, 229 |
| Terraform | #7B42BC | 123, 66, 188 |
| Ansible | #EE0000 | 238, 0, 0 |
| GitHub Actions | #FFFFFF | 255, 255, 255 (or dimmed gray) |
| Docker | #2496ED | 36, 150, 237 |
| GitOps | #316CE4 | 49, 108, 228 |
| Git | #F05032 | 240, 80, 50 |

### Pattern 4: "Not Detected" vs "Unknown Tech" Error Paths

**What:** Two distinct error cases with different output destinations and exit codes (D-07, D-08).

**Example:**
```rust
// In main.rs dispatch
match &cli.tech {
    None => { /* full scan — unchanged */ }
    Some(raw) => {
        match resolve_tech(raw) {
            None => {
                // D-08: unknown tech → stderr, exit 1
                eprintln!("opsfetch: unknown technology '{}'", raw);
                eprintln!("Supported technologies:");
                eprintln!("  kubernetes (k8s)");
                eprintln!("  terraform  (tf)");
                eprintln!("  ansible");
                eprintln!("  github-actions (gha)");
                eprintln!("  docker");
                eprintln!("  gitops (flux, argocd, argo)");
                eprintln!("  git");
                std::process::exit(1);
            }
            Some(kind) => {
                // D-07 handled inside build_*_detail: show logo + "not detected" message
                let (result, logo) = focused_scan(kind, &cli).await;
                if cli.json {
                    println!("{}", serde_json::to_string_pretty(&result).unwrap_or_default());
                } else {
                    display_sub::render_focused(&result, logo, &opts);
                }
            }
        }
    }
}
```

For D-07, the "not detected" message is rendered inside `build_*_detail` functions in `display_sub.rs`, consistent with how existing functions handle `None` data (e.g., `build_ansible_detail` returns `"No Ansible found"` when `ansible` is `None`).

### Anti-Patterns to Avoid

- **Putting `TechKind` in `config.rs` and importing it everywhere:** Keep alias resolution in `main.rs` where it's used, or in a small `tech.rs` helper — but `config.rs` is for clap struct definitions only per project conventions.
- **Calling `std::process::exit()` from deep in display code:** Exit code 1 for unknown tech must be called from `main.rs` after the dispatch match, not from within display helpers.
- **Using `#[allow(...)]` attributes:** The project has zero `#[allow()]` attributes. Any new code must pass `cargo clippy` without suppression.
- **Adding new dependencies:** All needed types already exist. No new crates required.

---

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Stripping ANSI from logos for --no-color | Custom regex | `art::strip_ansi()` already in codebase | Handles all SGR sequences; already tested |
| Computing logo column width for layout | char counting | `art::logo_width()` | Correctly ignores invisible ANSI bytes |
| Side-by-side logo + info layout | Custom print loop | `display::render_with_logo()` | Handles `minimal` fallback, padding, already used |
| --minimal and --no-color flag merging | Duplicate flag checks | `display::RenderOpts` struct | Already carries merged opts from CLI + config file |

**Key insight:** The display and layout infrastructure is complete. The only "new" display work is writing `build_*_detail` functions for terraform, docker, and git — which are straightforward `Vec<String>` builders following the existing pattern.

---

## Common Pitfalls

### Pitfall 1: Breaking watch mode for focused scans

**What goes wrong:** `watch_loop_focused` in `main.rs` currently takes `&SubCommand`. If SubCommand is deleted, this function breaks.
**Why it happens:** The watch loop and focused_scan both match on `SubCommand`. Both need updating together.
**How to avoid:** Update `watch_loop_focused` to accept `TechKind` instead of `&SubCommand`. Keep the match arms in `focused_scan` and `watch_loop_focused` in sync.
**Warning signs:** Compile error on `watch_loop_focused` after removing `SubCommand`.

### Pitfall 2: JSON serialization variant name change

**What goes wrong:** `FocusedResult::Flux` is renamed to `FocusedResult::GitOps`. The serde tag for JSON output changes from `"type": "Flux"` to `"type": "GitOps"`. Any tooling consuming JSON output of `opsfetch flux --json` would break.
**Why it happens:** `#[serde(tag = "type", content = "data")]` uses the variant name as the tag value by default.
**How to avoid:** Add `#[serde(rename = "Flux")]` to the `GitOps` variant if backward compatibility is needed, OR document this as an intentional breaking change since v1 is unreleased. Given project is pre-v1, renaming is acceptable.
**Warning signs:** `--json` output shows `"type": "GitOps"` where integrations expected `"type": "Flux"`.

### Pitfall 3: Logo line width inconsistency breaks side-by-side layout

**What goes wrong:** Logo lines of varying visible length cause misaligned right-hand info column.
**Why it happens:** `render_with_logo` pads based on `logo_width()` (max line width). Lines shorter than the max are padded correctly by `{:<width$}`, but only if the `width` calculation accounts for ANSI bytes being invisible.
**How to avoid:** `logo_width()` already calls `visible_len()` which calls `strip_ansi()` — this is correct. Ensure all logo lines in a constant have consistent padding to the same visual width (pad with trailing spaces inside the ANSI escape if needed, or after the reset code).
**Warning signs:** Info lines shift position depending on which logo line is displayed.

### Pitfall 4: clap positional arg conflicts with `--path`

**What goes wrong:** clap may complain if both `--path <PATH>` and a positional `TECH` arg are present in certain orderings: `opsfetch k8s --path /foo` vs `opsfetch --path /foo k8s`.
**Why it happens:** Clap 4 with `index = 1` positional args generally handles this correctly when named args have `long` forms, but it needs verification.
**How to avoid:** Use `#[arg(index = 1)]` (not `value_name` conflicts). Test `opsfetch --path . k8s` and `opsfetch k8s --path .` both compile and route correctly.
**Warning signs:** clap parse error like "unexpected argument" in specific ordering.

### Pitfall 5: `import config::SubCommand` removed but still referenced

**What goes wrong:** `main.rs` line 18 imports `config::{Cli, SubCommand}`. After deletion, this import causes a compile error.
**Why it happens:** The import must be updated when `SubCommand` is deleted from `config.rs`.
**How to avoid:** Update the import in `main.rs` to just `config::Cli` as part of the same task that removes `SubCommand`.

---

## Code Examples

Verified patterns from the existing codebase:

### Existing: Build detail function pattern (from display_sub.rs)
```rust
// Source: src/display_sub.rs
fn build_ansible_detail(ansible: &Option<crate::iac::AnsibleInfo>, uc: bool) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    v.push(hdr("Ansible", uc, C::Purple));

    let Some(ans) = ansible else {
        v.push(dim_line("  No Ansible found", uc));
        return v;
    };
    // ... kv() pairs ...
    v
}
```
New `build_terraform_detail`, `build_docker_detail`, `build_git_detail` follow this exact pattern.

### Existing: scan_* function pattern (from scanner.rs)
```rust
// Source: src/scanner.rs
pub async fn scan_ansible(cli: &Cli) -> FocusedResult {
    let path = Arc::new(cli.path.clone());
    let info = tokio::task::spawn_blocking(move || crate::iac::ansible::collect(&path))
        .await
        .unwrap_or_default();
    FocusedResult::Ansible(info)
}
```
New `scan_terraform`, `scan_docker`, `scan_git` follow this exact pattern using `crate::iac::terraform::collect`, `crate::container::collect`, `crate::git::collect`.

### Existing: ANSI logo width calculation (from art.rs)
```rust
// Source: src/art.rs
pub fn logo_width(logo: &[&str]) -> usize {
    logo.iter()
        .map(|line| visible_len(line))
        .max()
        .unwrap_or(0)
}
fn visible_len(s: &str) -> usize {
    strip_ansi(s).chars().count()
}
```
Confirms that truecolor ANSI in logo constants is safe — `logo_width` already handles it.

### New: Terraform scan function (to add)
```rust
// src/scanner.rs
pub async fn scan_terraform(cli: &Cli) -> FocusedResult {
    let path = Arc::new(cli.path.clone());
    let info = tokio::task::spawn_blocking(move || crate::iac::terraform::collect(&path))
        .await
        .unwrap_or_default();
    FocusedResult::Terraform(info)
}
```

### New: Docker scan function (to add)
```rust
// src/scanner.rs
pub async fn scan_docker(cli: &Cli) -> FocusedResult {
    let path = Arc::new(cli.path.clone());
    let info = tokio::task::spawn_blocking(move || crate::container::collect(&path))
        .await
        .unwrap_or_default();
    FocusedResult::Docker(info)
}
```

### New: Git scan function (to add)
```rust
// src/scanner.rs
pub async fn scan_git(cli: &Cli) -> FocusedResult {
    let path = Arc::new(cli.path.clone());
    let info = tokio::task::spawn_blocking(move || crate::git::collect(&path))
        .await
        .unwrap_or_default();
    FocusedResult::Git(info)
}
```

---

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| `SubCommand` enum for clap subcommands | `tech: Option<String>` positional + manual resolve | This phase | Enables flexible aliases; loses automatic clap subcommand help |
| `LOGO_FLUX` constant | `LOGO_GITOPS` constant | This phase | Rename only; content updates to combined Flux+ArgoCD |
| 4-variant `FocusedResult` | 7-variant `FocusedResult` | This phase | Adds Docker, Terraform, Git variants |

**Deprecated/outdated after this phase:**
- `SubCommand` enum in `config.rs`: deleted
- `LOGO_FLUX`: renamed to `LOGO_GITOPS`
- `FocusedResult::Flux`: renamed to `FocusedResult::GitOps`

---

## Open Questions

1. **`TerraformInfo` vs `Option<TerraformInfo>` in FocusedResult**
   - What we know: `AnsibleInfo` is wrapped in `Option` in `FocusedResult::Ansible`. `IacInfo` has `terraform: Option<TerraformInfo>` inside it.
   - What's unclear: Should `FocusedResult::Terraform` hold `Option<TerraformInfo>` (parallel to Ansible) or `IacInfo` (which includes both Terraform and Ansible fields)?
   - Recommendation: Use `Option<TerraformInfo>` for clean separation — avoids exposing Ansible data in the Terraform focused view. Requires calling `crate::iac::terraform::collect` directly, which returns `Option<TerraformInfo>`.

2. **GitHub Actions logo brand color**
   - What we know: D-05 says "White/Gray" for GitHub Actions.
   - What's unclear: #24292F (GitHub dark) or pure white for visibility on dark terminals?
   - Recommendation: Use a light gray like `\x1b[38;2;200;200;200m` — white (#FFFFFF) is invisible on white terminals, and dark terminals are the primary target.

---

## Environment Availability

Step 2.6: All dependencies are already in `Cargo.toml`. No external tools, services, or runtimes beyond the existing Rust toolchain are required for this phase.

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| rustc | Build | ✓ | 1.94.0 | — |
| cargo | Build + test | ✓ | 1.94.0 | — |
| clap 4 | CLI parsing | ✓ | in Cargo.toml | — |
| owo-colors 4 | Color output | ✓ | in Cargo.toml | — |

---

## Project Constraints (from CLAUDE.md)

Directives the planner must verify compliance with:

- **Tech stack locked:** Rust, Tokio, clap, owo-colors — no new dependencies permitted
- **Binary size:** ASCII art hardcoded in binary — logos must stay reasonable (target ~15-20 lines per D-04)
- **Compatibility:** Must not break existing CLI interface — `--path`, `--no-k8s`, `--json`, `--minimal`, `--no-color`, `--watch` flags unchanged
- **Naming:** `snake_case` functions, `PascalCase` types with `*Info` suffix, `LOGO_*` prefix for logo constants, `build_*_detail` for display builders, `scan_*` for scan functions
- **No `#[allow(...)]` attributes:** All new code must pass `cargo clippy` without suppression
- **No `.rustfmt.toml`:** Default rustfmt settings apply; manual column alignment acceptable for struct fields
- **Error prefix:** Use `"opsfetch: "` prefix for `eprintln!` user-facing warnings (applies to D-08 unknown tech error)
- **Module design:** `mod.rs` re-exports via `pub use`; no direct submodule calls from `main.rs`
- **GSD Workflow:** Changes must go through `/gsd:execute-phase` per CLAUDE.md enforcement

---

## Sources

### Primary (HIGH confidence)
- `src/config.rs` — Current SubCommand enum structure; verified exact code to replace
- `src/art.rs` — ANSI handling infrastructure; verified `strip_ansi`, `logo_width`, `visible_len`
- `src/scanner.rs` — `FocusedResult` enum and `scan_*` pattern; verified exact structure
- `src/main.rs` — Dispatch logic; verified `focused_scan` signature and watch loop dependency
- `src/display_sub.rs` — `render_focused` and `build_*_detail` patterns; verified full function signatures
- `src/display.rs` — `render_with_logo`, `RenderOpts`, `C` color enum, `hdr`/`kv`/`dim_line` helpers
- `Cargo.toml` — Confirmed no new dependencies needed; clap 4 and owo-colors 4 already present
- `CLAUDE.md` — Project constraints and conventions

### Secondary (MEDIUM confidence)
- Clap 4 documentation: `#[arg(index = 1)]` positional args coexist with named long args without conflict in standard usage
- ANSI truecolor escape format: `\x1b[38;2;R;G;Bm` is the standard 24-bit foreground color code (SGR 38;2)

---

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH — zero new dependencies; all existing crates confirmed in Cargo.toml
- Architecture: HIGH — all patterns taken directly from existing codebase; research is code reading, not speculation
- Pitfalls: HIGH — derived from direct code analysis (known imports, known function signatures)

**Research date:** 2026-03-27
**Valid until:** Indefinite — this is a Rust project with locked Cargo.toml; library APIs don't change without manifest edits
