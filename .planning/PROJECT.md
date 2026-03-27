# opsfetch

## What This Is

A neofetch/onefetch-inspired CLI tool that inspects a GitOps/homelab repository and displays a summary of its ops stack. Built in Rust with concurrent scanning via Tokio. Supports both a full repo overview and per-technology focused views with ASCII art logos.

## Core Value

Instant, beautiful visibility into what technologies a GitOps repo uses — at a glance from the terminal.

## Requirements

### Validated

- ✓ Full repo scan with side-by-side logo + info layout — existing
- ✓ Concurrent collector pipeline (k8s, iac, cicd, container, gitops, git, loc) — existing
- ✓ JSON output mode (`--json`) — existing
- ✓ Minimal display mode (`--minimal`) — existing
- ✓ Config file support (`~/.config/opsfetch/config.toml`) — existing
- ✓ `NO_COLOR` env var support — existing
- ✓ `--no-k8s` flag to skip live cluster queries — existing
- ✓ LOC counting with colored bar chart — existing
- ✓ Git info (branch, last commit, repo size) — existing
- ✓ Per-technology focused view via positional arg (`opsfetch <tech>`) — Validated in Phase 1: CLI & Art
- ✓ ASCII art logos for each supported technology (hardcoded, colored) — Validated in Phase 1: CLI & Art
- ✓ Technology aliases (k8s, tf, gha, etc.) — Validated in Phase 1: CLI & Art
- ✓ Error when requested tech not detected in repo — Validated in Phase 1: CLI & Art
- ✓ Tech mode composes with existing flags (--json, --minimal) — Validated in Phase 1: CLI & Art
- ✓ Aggregated file-based stats per technology — Validated in Phase 2: Tech Stats
- ✓ File-only scanning in tech mode (no live k8s queries) — Validated in Phase 2: Tech Stats

### Active

None — all milestone requirements validated.

### Out of Scope

- Live cluster queries in tech mode — tech mode is file-based only, keeps it fast and offline-capable
- Interactive/TUI mode — this is a print-and-exit tool like neofetch
- Plugin/extension system for custom technologies — hardcoded is simpler and faster
- Remote repo scanning — local filesystem only

## Context

- Brownfield project with ~2225 lines of Rust across 22 source files
- Architecture supports focused scanning: `TechKind` enum, `FocusedResult` (7 variants), `display_sub.rs` with enriched stat builders, `art.rs` with 7 colored logos
- Current collectors: k8s, terraform, ansible, github-actions, docker, flux/argocd, git
- Inspired by neofetch (system info) and onefetch (git repo info)
- Each collector returns its own `*Info` struct, all `#[derive(Serialize, Default)]`

## Constraints

- **Tech stack**: Rust, Tokio, clap, owo-colors — stay within existing dependencies
- **Binary size**: ASCII art hardcoded in binary — keep logos reasonable size
- **Compatibility**: Must not break existing CLI interface (positional arg is additive)

## Key Decisions

| Decision | Rationale | Outcome |
|----------|-----------|---------|
| Hardcoded ASCII logos | Simpler than external files, no runtime dependency on assets | Validated Phase 1 |
| File-only in tech mode | Keeps tech mode fast, offline, no cluster access needed | Validated Phase 2 |
| Positional arg (not subcommand) | Simpler UX: `opsfetch ansible` not `opsfetch show ansible` | Validated Phase 1 |
| Colored logos by default | Matches neofetch style, respects NO_COLOR | Validated Phase 1 |

## Evolution

This document evolves at phase transitions and milestone boundaries.

**After each phase transition** (via `/gsd:transition`):
1. Requirements invalidated? → Move to Out of Scope with reason
2. Requirements validated? → Move to Validated with phase reference
3. New requirements emerged? → Add to Active
4. Decisions to log? → Add to Key Decisions
5. "What This Is" still accurate? → Update if drifted

**After each milestone** (via `/gsd:complete-milestone`):
1. Full review of all sections
2. Core Value check — still the right priority?
3. Audit Out of Scope — reasons still valid?
4. Update Context with current state

---
*Last updated: 2026-03-27 after Phase 2 completion*
