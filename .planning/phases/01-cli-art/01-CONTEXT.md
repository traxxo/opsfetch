# Phase 1: CLI & Art - Context

**Gathered:** 2026-03-27
**Status:** Ready for planning

<domain>
## Phase Boundary

Wire `opsfetch <tech>` dispatch with positional argument parsing, technology aliases, error handling for unknown/undetected techs, flag composition (--json, --minimal, --no-color), and all 7 neofetch-style ASCII art logos with brand-colored side-by-side layout.

The 7 supported technologies: kubernetes, terraform, ansible, github-actions, docker, gitops (flux+argocd), git.

</domain>

<decisions>
## Implementation Decisions

### CLI Dispatch Model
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

### Logo Art Style
- **D-04:** Neofetch-style detailed ASCII art logos, ~15-20 lines tall. Each logo should depict a recognizable shape/symbol of the technology (e.g., Kubernetes helm wheel, Docker whale, Terraform diamond).
- **D-05:** Single brand color per logo applied via ANSI escape codes:
  - Kubernetes: Blue (#326CE5)
  - Terraform: Purple (#7B42BC)
  - Ansible: Red (#EE0000)
  - GitHub Actions: White/Gray
  - Docker: Cyan (#2496ED)
  - GitOps (Flux): Blue (#316CE4)
  - Git: Orange (#F05032)
- **D-06:** Colors stripped when `NO_COLOR` is set or `--no-color` flag is used (existing `strip_ansi` infrastructure handles this).

### Error Handling
- **D-07:** When a valid tech is requested but not detected in the repo: show the logo anyway with a friendly message ("Not detected in this repository") plus a tip about what opsfetch looks for. Exit code 0.
- **D-08:** When an unknown tech name is provided: print to stderr listing all supported technologies with their aliases. Exit code 1.

### ArgoCD Grouping
- **D-09:** Rename from `flux` to `gitops`. `opsfetch gitops` shows both Flux CD and ArgoCD data (whichever is detected). Single combined GitOps logo. `flux`, `argocd`, and `argo` are aliases for `gitops`.

### Claude's Discretion
- Logo exact dimensions and ASCII art details (within the ~15-20 line height guideline)
- Internal code structure for the alias matching (HashMap, match arms, etc.)
- How to structure the "not detected" tip messages per technology

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Project Context
- `.planning/PROJECT.md` -- Project vision, constraints, key decisions
- `.planning/REQUIREMENTS.md` -- CLI-01 through CLI-05, ART-01 through ART-04 requirements
- `.planning/ROADMAP.md` -- Phase 1 goal and success criteria

### Existing Implementation
- `src/config.rs` -- Current CLI parsing (SubCommand enum to be replaced)
- `src/art.rs` -- Current logo constants and strip_ansi/logo_width utilities
- `src/scanner.rs` -- FocusedResult enum and scan_* functions (to be updated)
- `src/display_sub.rs` -- Focused view renderer (render_focused, build_focused_info)
- `src/main.rs` -- Dispatch logic (focused_scan function to be reworked)

### Codebase Analysis
- `.planning/codebase/STRUCTURE.md` -- "Where to Add New Code" section for new subcommands

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `art.rs`: `strip_ansi()`, `logo_width()`, `visible_len()` -- handle ANSI-colored logos correctly for layout
- `display_sub.rs`: `render_focused()` -- already implements side-by-side logo + info layout with minimal fallback
- `display.rs`: `render_with_logo()`, `hdr()`, `kv()`, `dim_line()` color helpers -- reuse for all focused views
- `display.rs`: `RenderOpts` struct -- carries no_color and minimal flags

### Established Patterns
- Logos are `pub const LOGO_*: &[&str]` arrays in `art.rs`
- Each focused scan has a `scan_*()` async function in `scanner.rs` returning `FocusedResult`
- `FocusedResult` is a tagged enum with `#[serde(tag = "type", content = "data")]` for JSON output
- Color helpers use `C::*` enum variants (Blue, Purple, Cyan, etc.)

### Integration Points
- `main.rs:62-68` -- `focused_scan()` maps subcommand to (result, logo) tuple; needs rework for positional arg
- `main.rs:33-59` -- Main dispatch matches `cli.command`; will change to match `cli.tech`
- `scanner.rs:32-37` -- `FocusedResult` enum needs new variants (Docker, Terraform, Git)
- `config.rs` -- `SubCommand` enum replaced by `tech: Option<String>` field on `Cli`

</code_context>

<specifics>
## Specific Ideas

No specific requirements -- open to standard approaches

</specifics>

<deferred>
## Deferred Ideas

None -- discussion stayed within phase scope

</deferred>

---

*Phase: 01-cli-art*
*Context gathered: 2026-03-27*
