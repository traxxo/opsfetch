# opsfetch

**Instant, beautiful visibility into what technologies a GitOps/homelab repository uses — at a glance from the terminal.**

A neofetch/onefetch-inspired CLI tool that inspects a repository and displays a summary of its ops stack. Built in Rust with concurrent scanning via Tokio.

```
         ╱▔▔▔▔▔▔▔╲
       ╱▔▔▔╲   ╱▔▔▔╲
      ▕     ▏ ▕     ▏
  ╱▔▔╲▕  ●  ▏ ▕  ●  ▏╱▔▔╲
 ▕    ▏ ╲   ╱   ╲   ╱ ▕    ▏
  ╲▄▄╱  ╲   ╱▔▔▔╲   ╱  ╲▄▄╱
       ▕   ▕  ☸  ▏   ▏
  ╱▔▔╲  ╱   ╲▄▄▄╱   ╲  ╱▔▔╲
 ▕    ▏ ╱   ╱   ╲   ╲ ▕    ▏
  ╲▄▄╱▕  ●  ▏ ▕  ●  ▏╲▄▄╱
      ▕     ▏ ▕     ▏
       ╲▄▄▄╱   ╲▄▄▄╱
         ╲▄▄▄▄▄▄▄╱
      K u b e r n e t e s

  Manifests                  12
  Namespaces                 3
  Requests                   CPU: 4.5 cores, Memory: 8.0 GiB
  Storage                    PVCs: 2, Total: 100 GiB
  CRDs                       (4)
```

## Features

- **Full repo scan** — Overview of all 7 supported technologies in a beautiful side-by-side layout with ASCII art logos
- **Per-technology focused views** — Run `opsfetch <tech>` to dive deep into one technology
- **File-based scanning** — Fast, offline, no dependencies on live clusters or external services
- **7 supported technologies** — Kubernetes, Terraform, Ansible, GitHub Actions, Docker, Flux/ArgoCD, Git
- **JSON output** — Perfect for scripts and CI/CD pipelines
- **Minimal mode** — Single-column layout for narrow terminals
- **NO_COLOR support** — Respects `NO_COLOR` env var for accessibility
- **Concurrent scanning** — All collectors run in parallel via Tokio

## Installation

### From Source

```bash
git clone https://github.com/yourusername/opsfetch.git
cd opsfetch
cargo build --release
./target/release/opsfetch
```

### Requirements

- Rust 1.80+ (for `LazyLock` in collectors)
- Git (for repo info scanning)

## Usage

### Full Scan

```bash
opsfetch                  # Scan current directory
opsfetch --path /some/repo   # Scan a specific repo
```

### Per-Technology Focused Views

```bash
opsfetch k8s              # Kubernetes focus (manifest counts, resources, namespaces, etc.)
opsfetch tf               # Terraform focus (files, providers, modules)
opsfetch ansible          # Ansible focus (roles, playbooks, task files)
opsfetch gha              # GitHub Actions focus (workflows, CodeQL, secret scanning)
opsfetch docker           # Docker focus (Dockerfiles, base images, compose)
opsfetch flux             # GitOps focus (Flux CD, ArgoCD, Helm charts)
opsfetch git              # Git focus (branch, commits, repo size)
```

Aliases work too:
```bash
opsfetch k8s              # Same as opsfetch kubernetes
opsfetch tf               # Same as opsfetch terraform
```

### Output Formats

```bash
opsfetch --json           # JSON output (works with tech views too)
opsfetch --minimal        # Single-column layout
opsfetch k8s --json       # JSON for specific tech view
NO_COLOR=1 opsfetch       # Disable colors
```

### Performance

```bash
opsfetch --no-k8s         # Skip live K8s cluster check (faster)
opsfetch --watch          # Watch mode: re-scan every 5 seconds
opsfetch --interval 10    # Custom refresh interval
```

## Configuration

Optional config file at `~/.config/opsfetch/config.toml`:

```toml
[display]
minimal = false
no_color = false
```

## What Each View Shows

### Kubernetes
- **Manifests** — Total count of resources
- **Resources** — Top resource kinds by count
- **Namespaces** — List of namespaces (capped at 8)
- **Requests** — CPU and memory totals
- **Storage** — PVC count and total size
- **CRDs** — Custom resource definitions (capped at 8)
- **Images** — Container images used (capped at 8)

### Terraform
- **TF Files** — Count of .tf files
- **Modules** — Count of module blocks
- **Providers** — List of providers used (capped at 8)

### Ansible
- **Task Files** — Count of task files
- **Roles** — Count and names of roles (capped at 8)
- **Playbooks** — Count and paths of playbooks (capped at 8)

### GitHub Actions
- **Workflows** — Count and names
- **CodeQL** — Presence in workflows
- **Secret Scanning** — Presence in workflows

### Docker
- **Dockerfiles** — Count
- **Base Images** — Deduplicated list (capped at 8)
- **Compose** — Presence and image count

### GitOps (Flux/ArgoCD)
- **Flux CD** — Kustomizations, Helm releases, repositories
- **ArgoCD** — Applications, auto-sync status
- **Helm** — Chart count

### Git
- **Branch** — Current branch
- **Last Commit** — Relative time
- **Size** — Repository size
- **Commits** — Total commit count

## Architecture

```
┌─ main.rs (CLI entry)
├─ config.rs (clap derive)
├─ scanner.rs (Tokio fan-out)
│  ├─ k8s/ (manifest parsing)
│  ├─ iac/ (terraform, ansible)
│  ├─ cicd/ (github actions)
│  ├─ container/ (docker)
│  ├─ gitops.rs (flux, argocd, helm)
│  └─ git/ (gix revision walking)
├─ display.rs (full scan rendering)
├─ display_sub.rs (tech view rendering)
└─ art.rs (7 ASCII art logos)
```

All collectors:
- Run concurrently (K8s via `tokio::spawn`, filesystem via `spawn_blocking`)
- Return serializable `*Info` structs (`#[derive(Serialize)]`)
- Support JSON output via serde

## Performance

- **Full scan:** ~400-500ms on typical homelab repos (2-3 K8s manifests, 10-20 TF files, etc.)
- **Tech views:** ~50-150ms (file-based only, no network)
- **Binary size:** ~8-10 MB (stripped release build)
- **Memory:** ~5-10 MB typical usage

## Development

```bash
cargo build                 # Debug build
cargo build --release       # Optimized release
cargo test                  # Run tests
cargo clippy                # Lint
cargo run -- --help         # Show options
```

The project uses:
- **tokio** — Async runtime
- **clap** — CLI parsing
- **serde/serde_json** — Serialization
- **owo-colors** — Terminal colors
- **gix** — Git operations
- **kube** — K8s API (optional, only for live cluster checks)
- **yaml-rust2** — YAML parsing
- **regex** — Pattern matching

## Compatibility

- **Platforms:** Linux, macOS, Windows (Rust portability)
- **Kubeconfig:** Auto-detected, optional (skip with `--no-k8s`)
- **Terminal:** Truecolor recommended, auto-falls back to minimal if <90 cols
- **Git:** Compatible with any git repository

## Roadmap

See `.planning/ROADMAP.md` for milestone planning.

**v1.0 (shipped):** Per-technology focused views with ASCII art logos and enriched file-based stats.

**v2.0 (planned):** Cross-technology dependency mapping, trend analysis, additional technologies (Pulumi, Kustomize).

## Contributing

Contributions welcome! Please:
1. Check `.planning/` for roadmap context
2. Read `CLAUDE.md` for architecture and conventions
3. Run `cargo clippy` before submitting
4. Test with `cargo test`

## License

MIT

---

**Built with Rust, Tokio, and a lot of ASCII art. Perfect for GitOps repositories and homelabs.**
