---
phase: 01-cli-art
plan: 01
subsystem: cli-dispatch
tags: [cli, ascii-art, routing, focused-scan]
dependency_graph:
  requires: []
  provides: [TechKind enum, resolve_tech, FocusedResult 7 variants, 7 ASCII logos]
  affects: [src/main.rs, src/config.rs, src/scanner.rs, src/art.rs, src/display_sub.rs]
tech_stack:
  added: []
  patterns: [positional-arg-dispatch, alias-resolution, stub-match-arms]
key_files:
  created:
    - src/config.rs
    - src/main.rs
    - src/scanner.rs
    - src/art.rs
    - src/display_sub.rs
  modified: []
decisions:
  - Positional TECH arg replaces SubCommand enum for simpler UX
  - TechKind enum in main.rs centralizes alias resolution
  - FocusedResult::Flux renamed to GitOps to reflect broader gitops scope
  - Stub match arms in display_sub.rs allow compile while Plan 02 adds display builders
metrics:
  duration: 4 minutes
  completed: 2026-03-27
  tasks_completed: 2
  files_changed: 5
---

# Phase 01 Plan 01: CLI Dispatch and ASCII Art Summary

**One-liner:** Positional TECH arg with TechKind alias resolution for 7 technologies, 7 colored ASCII logos, extended FocusedResult enum with scan functions for Terraform/Docker/Git.

## Completed Tasks

| Task | Name | Commit | Files |
|------|------|--------|-------|
| 1 | Replace SubCommand with positional TECH arg, wire TechKind dispatch | 2c34bd1 | src/config.rs, src/main.rs, src/scanner.rs, src/display_sub.rs |
| 2 | Create all 7 colored ASCII art logos in art.rs | 888a1a2 | src/art.rs |

## What Was Built

### Task 1: CLI Dispatch

- **src/config.rs**: Removed `SubCommand` enum and `#[command(subcommand)]` field. Added positional `#[arg(index = 1, value_name = "TECH")] pub tech: Option<String>` field.
- **src/main.rs**: Added `TechKind` enum with 7 variants. Added `resolve_tech(s: &str) -> Option<TechKind>` with aliases (`k8s`, `tf`, `gha`, `flux`, `argocd`, `argo`). Updated `focused_scan` and `watch_loop_focused` to take `TechKind`. Unknown tech prints helpful error to stderr and exits 1.
- **src/scanner.rs**: Renamed `FocusedResult::Flux` to `GitOps`. Added `Terraform(Option<TerraformInfo>)`, `Docker(ContainerInfo)`, `Git(GitInfo)` variants. Added `scan_terraform`, `scan_docker`, `scan_git`, `scan_gitops` functions. Removed `scan_flux`.
- **src/display_sub.rs**: Updated match arm `Flux` → `GitOps`. Added stub arms for `Terraform`, `Docker`, `Git` returning simple string vec (Plan 02 will implement display builders).

### Task 2: ASCII Art Logos

Seven colored logos added to `src/art.rs`:
- `LOGO_K8S`: Kubernetes helm wheel, blue `#326CE5`
- `LOGO_TERRAFORM`: Diamond/T shape, purple `#7B42BC`
- `LOGO_ANSIBLE`: Triangle/A pyramid, red `#EE0000`
- `LOGO_GITHUB_ACTIONS`: Octocat workflow, gray `#C8C8C8`
- `LOGO_DOCKER`: Container stack, cyan `#2496ED`
- `LOGO_GITOPS`: Gear/infinity with Flux+ArgoCD labels, blue `#316CE4`
- `LOGO_GIT`: Branching graph, orange `#F05032`

`LOGO_FLUX` removed. Each logo is 15 lines, all lines end with `\x1b[0m` reset.

## Verification

```
cargo build    -- PASSED (0 errors)
cargo clippy   -- PASSED (0 new warnings from our code)
opsfetch --help -- shows [TECH] positional arg
opsfetch foobar -- stderr error with list, exit 1
opsfetch k8s    -- dispatches to K8s scanner, shows K8s logo
opsfetch tf     -- dispatches to Terraform scanner, shows Terraform logo
opsfetch flux   -- resolves to GitOps, shows GitOps logo
opsfetch argocd -- resolves to GitOps correctly
opsfetch ansible --json -- produces JSON output
```

## Deviations from Plan

### Auto-fixed Issues

None — plan executed exactly as written.

Note: art.rs (Task 2) was written before Task 1's commit because Task 1 references the new logo constants and would not compile without them. The logical separation is maintained in commits.

## Known Stubs

**display_sub.rs stub match arms** (intentional per plan):
- `FocusedResult::Terraform(_) => vec![String::from("Terraform")]` — line 22
- `FocusedResult::Docker(_) => vec![String::from("Docker")]` — line 23
- `FocusedResult::Git(_) => vec![String::from("Git")]` — line 24

These are intentional per the plan design. Plan 02 (`01-02-PLAN.md`) will replace these with proper display builders (`build_terraform_detail`, `build_docker_detail`, `build_git_detail`).

## Self-Check: PASSED

Files exist:
- src/config.rs: FOUND
- src/main.rs: FOUND
- src/scanner.rs: FOUND
- src/art.rs: FOUND
- src/display_sub.rs: FOUND

Commits exist:
- 2c34bd1: FOUND
- 888a1a2: FOUND
