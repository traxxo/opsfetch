# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```bash
cargo build                    # debug build
cargo build --release          # optimized build (LTO, strip)
cargo run -- --help            # show CLI options
cargo run -- --path /some/repo # scan a specific repo
cargo run -- --json            # JSON output
cargo run -- --no-k8s          # skip live k8s cluster check
cargo test                     # run tests
cargo clippy                   # lint
```

## Architecture

`opsfetch` is a neofetch-style CLI that inspects a GitOps/homelab repository and displays a summary of its ops stack. Scans run concurrently via Tokio.

**Data flow:**
1. `main.rs` — parses CLI (`config.rs`) and optional config file (`config_file.rs` → `~/.config/opsfetch/config.toml`)
2. `scanner::run_all_scans` — fans out all collectors in parallel (k8s via `tokio::spawn`, rest via `spawn_blocking`) and assembles a `ScanResult`
3. `display::render` — renders `ScanResult` to terminal (side-by-side logo+info layout, or `--minimal` single-column); respects `NO_COLOR` env var and auto-falls back to minimal if terminal is <90 cols
4. `--json` flag bypasses display and serialises `ScanResult` directly with serde

**Collector modules** (each returns its own `*Info` struct, all `#[derive(Serialize, Default)]`):
- `k8s/` — live cluster query via `kube` crate; reads kubeconfig context, node ready status, crashloop/pending pods
- `iac/` — filesystem scan: `terraform/` (counts `.tf` files, extracts `required_providers`), `ansible/` (detects roles dirs and playbook YAMLs)
- `cicd/` — `github_actions/` scans `.github/workflows/*.yml` for workflow names, CodeQL, secret scanning steps
- `container/` — `docker/` scans Dockerfiles for `FROM` base images and detects compose files
- `gitops.rs` — walks YAML files, detects Flux (`toolkit.fluxcd.io`) and ArgoCD (`argoproj.io`) resources by `apiVersion`/`kind`, parses Helm `Chart.yaml`
- `git/` — uses `gix` to read branch name, last commit time (formatted as relative), and repo size
- `loc.rs` — counts lines of code by language category with colour assignments for the bar chart

**Config precedence:** CLI flags > `~/.config/opsfetch/config.toml` > defaults. The config file can toggle sections (kubernetes, iac, cicd, containers, gitops, loc) and display options (minimal, no_color).

<!-- GSD:project-start source:PROJECT.md -->
## Project

**opsfetch**

A neofetch/onefetch-inspired CLI tool that inspects a GitOps/homelab repository and displays a summary of its ops stack. Built in Rust with concurrent scanning via Tokio. Supports both a full repo overview and per-technology focused views with ASCII art logos.

**Core Value:** Instant, beautiful visibility into what technologies a GitOps repo uses — at a glance from the terminal.

### Constraints

- **Tech stack**: Rust, Tokio, clap, owo-colors — stay within existing dependencies
- **Binary size**: ASCII art hardcoded in binary — keep logos reasonable size
- **Compatibility**: Must not break existing CLI interface (positional arg is additive)
<!-- GSD:project-end -->

<!-- GSD:stack-start source:codebase/STACK.md -->
## Technology Stack

## Languages
- Rust (2021 edition) - Entire codebase (~2225 lines across 22 source files)
- None - Pure Rust project
## Runtime
- Rust (compiled native binary)
- Tokio async runtime (`#[tokio::main]` in `src/main.rs`)
- Cargo 1.94.0
- Lockfile: `Cargo.lock` present and committed
## Frameworks
- tokio 1 (full features) - Async runtime for concurrent scanning (`src/scanner.rs`)
- clap 4 (derive feature) - CLI argument parsing (`src/config.rs`)
- serde 1 (derive feature) - Serialization for all info structs and JSON output
- serde_json 1 - `--json` output mode (`src/main.rs:41`)
- anyhow 1 - Result type for K8s client operations (`src/k8s/client.rs`)
- thiserror 2 - Custom error enum in `src/error.rs`
- cargo build / cargo clippy / cargo test (standard Cargo toolchain)
- No custom build scripts or proc-macros beyond derive macros
## Key Dependencies
- `kube` 0.98 (client feature) - Live Kubernetes cluster API queries (`src/k8s/client.rs`)
- `k8s-openapi` 0.24 (v1_30 feature) - K8s resource type definitions (Node, Pod)
- `gix` 0.72 (revision feature, default-features=false) - Git repository inspection (`src/git/repo.rs`)
- `ignore` 0.4 - Gitignore-aware filesystem walking, used by every scanner module
- `yaml-rust2` 0.9 - YAML parsing for Helm Chart.yaml, workflow names, compose files
- `owo-colors` 4 - Terminal color output with truecolor support (`src/display.rs`)
- `terminal_size` 0.4 - Auto-detect terminal width for layout decisions (`src/main.rs:95-98`)
- `regex` 1 - Terraform provider extraction (`src/iac/terraform.rs`), Dockerfile FROM parsing (`src/container/docker.rs`)
- `toml` 0.8 - Config file parsing (`src/config_file.rs`)
- `chrono` 0.4 - Listed as dependency but not directly imported in source (may be transitive)
## Configuration
- Optional config file at `~/.config/opsfetch/config.toml` (`src/config_file.rs`)
- Respects `XDG_CONFIG_HOME` env var for config path
- Config sections: `[sections]` (toggle kubernetes/iac/cicd/containers/gitops/loc), `[display]` (minimal, no_color)
- `NO_COLOR` - Respected for disabling color output (`src/display.rs:13`)
- `XDG_CONFIG_HOME` - Config directory override (`src/config_file.rs:65`)
- `HOME` - Fallback config path (`src/config_file.rs:69`)
- `KUBECONFIG` - Standard kubeconfig (used implicitly by `kube` crate)
- `opt-level = 3` - Maximum optimization
- `lto = true` - Link-time optimization (full)
- `codegen-units = 1` - Single codegen unit for better optimization
- `strip = true` - Strip debug symbols from binary
## Platform Requirements
- Rust 2021 edition (requires rustc 1.56+ minimum, uses `LazyLock` requiring 1.80+)
- No platform-specific code beyond terminal size detection
- Kubeconfig required only if K8s scanning enabled (skippable with `--no-k8s`)
- Single static binary, no runtime dependencies
- Linux/macOS/Windows compatible (standard Rust portability)
- Terminal with truecolor support recommended for full color display
## Concurrency Model
- K8s live queries run as `tokio::spawn` (async, network I/O) in `src/scanner.rs:76`
- All filesystem scanners run as `tokio::task::spawn_blocking` (CPU-bound, blocking I/O) in `src/scanner.rs:82-100`
- Results joined after all tasks complete; `ScanResult` assembled synchronously
<!-- GSD:stack-end -->

<!-- GSD:conventions-start source:CONVENTIONS.md -->
## Conventions

## Naming Patterns
- Use `snake_case.rs` for all source files
- Module directories contain a `mod.rs` that re-exports the public API
- Implementation files sit alongside `mod.rs` in subdirectories: e.g. `k8s/client.rs`, `k8s/manifest.rs`
- Single-file modules live directly under `src/`: e.g. `src/gitops.rs`, `src/loc.rs`
- Use `snake_case` for all functions
- Collector entry points are always named `collect` and take `&Path` (or no args for async k8s): `pub fn collect(root: &Path) -> TypeInfo`
- Private helpers use descriptive names: `parse_helm_chart`, `extract_workflow_name`, `scan_manifest_segment`
- Display builders follow `build_*` naming: `build_info_lines`, `build_k8s_detail`, `build_focused_info`
- Use `snake_case` throughout
- Short abbreviations are acceptable for local scope: `uc` (use_color), `v` (vec of lines), `p` (path clone), `ext` (extension)
- Handle variables use `_h` suffix: `iac_h`, `cicd_h`, `ctr_h`, `git_h`
- Use `PascalCase` for structs and enums
- Info structs follow `*Info` suffix convention: `K8sInfo`, `GitInfo`, `LocInfo`, `CicdInfo`, `ContainerInfo`, `GitOpsInfo`
- Sub-info structs use descriptive names: `FluxInfo`, `ArgoCdInfo`, `HelmChartInfo`, `NodeStatus`, `WorkflowInfo`
- Internal enums use `Kind` suffix: `ToolKind` in `src/loc.rs`
- Use `SCREAMING_SNAKE_CASE`: `KNOWN_KINDS`, `BAR_W`, `MIN_COLS_FOR_LOGO`, `MAX_CHARTS`
- Logo constants use `LOGO_*` prefix: `LOGO_DEFAULT`, `LOGO_K8S`, `LOGO_ANSIBLE`
## Code Style
- No `.rustfmt.toml` or `rustfmt.toml` present -- uses default `rustfmt` settings
- Manual column-alignment is used for struct fields and variable bindings (e.g. `src/scanner.rs` lines 17-26, `src/main.rs` lines 24-25)
- Alignment uses extra spaces before `=` and `:` to visually group related fields
- `cargo clippy` is the lint tool (per `CLAUDE.md`)
- No `.clippy.toml` present -- uses default clippy rules
- No `#[allow(...)]` attributes anywhere in the codebase
- No explicit limit configured; lines occasionally exceed 100 chars in display logic
## Import Organization
- None configured. All internal imports use `crate::` or `super::` paths.
- Group related imports with `use crate::{...}` multi-import blocks (see `src/scanner.rs` lines 4-13)
- External crates imported individually, one per line
- `super::` used for intra-module references (e.g. `use super::ContainerInfo;` in `src/container/docker.rs`)
## Error Handling
## Derive Macros
#[derive(Debug, Default, Serialize)]     // Most info structs
#[derive(Debug, Serialize)]              // Structs without meaningful Default (HelmChartInfo, WorkflowInfo, NodeStatus)
#[derive(Debug, Default, Clone, Serialize)]  // LocInfo, LocCategory (cloned for display)
- `#[serde(tag = "type", content = "data")]` on `FocusedResult` enum for tagged JSON output
- `#[serde(default)]` and `#[serde(default = "yes")]` on config file fields (`src/config_file.rs`)
- `#[derive(Parser, Debug)]` on `Cli` struct
- `#[derive(Subcommand, Debug)]` on `SubCommand` enum
- All CLI args use `#[arg(long, ...)]` with `global = true`
## Module Design
- Each module directory (`k8s/`, `iac/`, `cicd/`, `container/`, `git/`) has a `mod.rs` that:
- Single-file modules (`gitops.rs`, `loc.rs`) define structs and `collect` function together
- `mod.rs` files act as barrel re-exports: `pub use client::collect;` in `src/k8s/mod.rs`
- `src/main.rs` declares all top-level modules but does not re-export them
- Module-internal helpers are private (no `pub` prefix)
- Display helpers use `pub(crate)` for cross-module access within `display.rs`/`display_sub.rs`
- All `*Info` struct fields are `pub` for serialization and cross-module access
## Function Design
- Collectors take `&Path` for the repo root
- Display functions take `&ScanResult`/`&FocusedResult` and `bool` for `use_color`
- Color helpers take `&str`, `bool` (use_color), and `C` (color enum)
- Collectors return `TypeInfo` or `Option<TypeInfo>` (None = not detected)
- Display builders return `Vec<String>` (lines to print)
## Logging
- `eprintln!("opsfetch: ...")` for user-facing warnings (config parse error, k8s RBAC error)
- Prefix warnings with `"opsfetch: "` for identification
- Silent failures are preferred over noisy warnings in collectors
## Comments
- Section headers use decorated comment lines: `// -- Section Name ---...`
- Doc comments (`///`) on public functions and key private helpers
- Inline comments explain non-obvious logic (e.g., "Stop early once we have both")
- Used on struct fields for important semantics: `/// Wall-clock milliseconds for the entire scan`
- Used on functions to explain purpose: `/// Scan a single YAML document segment for GitOps resource types.`
- Not used exhaustively -- many functions have no doc comment
## Concurrency Pattern
- K8s collector runs via `tokio::spawn` (truly async, uses kube client)
- All filesystem collectors run via `tokio::task::spawn_blocking` (CPU/IO bound)
- Path is shared via `Arc<PathBuf>` cloned per task
- Results joined with `.await.unwrap_or_default()`
## Walker Pattern
<!-- GSD:conventions-end -->

<!-- GSD:architecture-start source:ARCHITECTURE.md -->
## Architecture

## Pattern Overview
- Single binary CLI with Tokio async runtime
- Fan-out scanning: all collectors run in parallel via `tokio::spawn` / `spawn_blocking`
- Two execution modes: full scan (all collectors) and focused scan (single technology subcommand)
- Strict separation between data collection, data structures, and rendering
- All collector output is serializable (`#[derive(Serialize)]`) for JSON output mode
## Layers
- Purpose: Parse command-line arguments and optional config file, merge into effective options
- Location: `src/config.rs`, `src/config_file.rs`, `src/main.rs`
- Contains: `Cli` (clap derive struct), `SubCommand` enum, `FileConfig` (TOML deserialization), `RenderOpts`
- Depends on: clap, toml, serde
- Used by: `src/main.rs` (entry point), `src/scanner.rs` (receives `&Cli`)
- Purpose: Fan out all collectors concurrently, join results into `ScanResult` or `FocusedResult`
- Location: `src/scanner.rs`
- Contains: `ScanResult` struct (aggregates all `*Info` types), `FocusedResult` enum (tagged union for subcommands), `run_all_scans()`, individual `scan_*()` functions
- Depends on: All collector modules, tokio
- Used by: `src/main.rs`
- Purpose: Each module inspects one aspect of the target repository or cluster
- Location: `src/k8s/`, `src/iac/`, `src/cicd/`, `src/container/`, `src/git/`, `src/gitops.rs`, `src/loc.rs`
- Contains: `collect()` functions that return `*Info` structs
- Depends on: Filesystem (via `ignore::WalkBuilder`), kube crate (k8s only), gix (git only), yaml-rust2, regex
- Used by: `src/scanner.rs` exclusively
- Purpose: Render `ScanResult` or `FocusedResult` to terminal with color and layout
- Location: `src/display.rs`, `src/display_sub.rs`, `src/art.rs`
- Contains: `render()`, `render_focused()`, `render_with_logo()`, color helpers, LOC bar chart, ASCII art logos
- Depends on: owo-colors, terminal_size, scanner data types
- Used by: `src/main.rs`
- Purpose: Unified error type for the crate
- Location: `src/error.rs`
- Contains: `OpsfetchError` enum (Kubernetes, Git, Io, Yaml variants), `Result<T>` type alias
- Depends on: thiserror, kube
- Used by: Collectors (though most collectors currently use `anyhow::Result` or return `Default` on failure)
## Data Flow
- No persistent state between scans
- All data is computed fresh each scan cycle
- Path sharing between tasks uses `Arc<PathBuf>`
## Key Abstractions
- Purpose: Aggregate of all collector outputs for the full scan
- Definition: `src/scanner.rs` (line 15)
- Pattern: Flat struct with one field per collector, all `#[derive(Serialize, Default)]`
- Purpose: Tagged enum for single-technology subcommand output
- Definition: `src/scanner.rs` (line 32)
- Pattern: `#[serde(tag = "type", content = "data")]` enum with one variant per subcommand
- Purpose: Uniform interface for all data gathering
- Examples: `src/k8s/client.rs::collect()`, `src/iac/mod.rs::collect()`, `src/gitops.rs::collect()`, `src/loc.rs::collect()`
- Pattern: Each takes `&Path` (or nothing for k8s async) and returns its `*Info` struct or `Option<*Info>`
- Purpose: Typed data containers for each technology's scan results
- Examples: `K8sInfo` (`src/k8s/mod.rs`), `IacInfo` (`src/iac/mod.rs`), `GitOpsInfo` (`src/gitops.rs`), `LocInfo` (`src/loc.rs`)
- Pattern: All derive `Debug`, `Serialize`, `Default`; fields are simple types (strings, counts, vecs, options)
- Purpose: Filesystem traversal that respects `.gitignore`
- Used in: `src/k8s/manifest.rs`, `src/gitops.rs`, `src/loc.rs`, `src/iac/terraform.rs`, `src/iac/ansible.rs`, `src/cicd/github_actions.rs`, `src/container/docker.rs`
- Pattern: `WalkBuilder::new(root).hidden(false).git_ignore(true).follow_links(false).build()`
## Entry Points
- Location: `src/main.rs`
- Triggers: CLI invocation (`opsfetch`, `opsfetch k8s`, `opsfetch --json`, etc.)
- Responsibilities: Parse args, load config, dispatch to full or focused scan, choose JSON or display output
- Location: `src/scanner.rs::run_all_scans()`
- Triggers: Called from `main.rs` for default (no subcommand) mode
- Responsibilities: Spawn all collectors concurrently, await results, assemble `ScanResult`
## Concurrency Model
- `tokio::spawn()` for async k8s collector (network I/O via kube crate)
- `tokio::task::spawn_blocking()` for all filesystem collectors (blocking I/O)
## Error Handling
- `unwrap_or_default()` on all `spawn_blocking` join handles in `src/scanner.rs`
- `.ok().and_then()` for k8s async spawn in `src/scanner.rs`
- `let Ok(content) = ... else { continue }` pattern in filesystem walkers to skip unreadable files
- `eprintln!()` for recoverable errors (e.g., RBAC failures in `src/k8s/client.rs` line 36)
- `OpsfetchError` in `src/error.rs` exists but is underutilized; most collectors use `anyhow::Result` or silent defaults
## Cross-Cutting Concerns
<!-- GSD:architecture-end -->

<!-- GSD:workflow-start source:GSD defaults -->
## GSD Workflow Enforcement

Before using Edit, Write, or other file-changing tools, start work through a GSD command so planning artifacts and execution context stay in sync.

Use these entry points:
- `/gsd:quick` for small fixes, doc updates, and ad-hoc tasks
- `/gsd:debug` for investigation and bug fixing
- `/gsd:execute-phase` for planned phase work

Do not make direct repo edits outside a GSD workflow unless the user explicitly asks to bypass it.
<!-- GSD:workflow-end -->

<!-- GSD:profile-start -->
## Developer Profile

> Profile not yet configured. Run `/gsd:profile-user` to generate your developer profile.
> This section is managed by `generate-claude-profile` -- do not edit manually.
<!-- GSD:profile-end -->
