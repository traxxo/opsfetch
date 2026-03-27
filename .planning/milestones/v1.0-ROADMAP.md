# Roadmap: opsfetch

## Overview

Two phases deliver the per-technology focused view feature. Phase 1 wires the CLI entry point and paints all seven ASCII art logos with correct layout and color behavior. Phase 2 fills those views with real file-based stats for each technology. Both phases build on existing infrastructure (SubCommand, FocusedResult, display_sub.rs, art.rs) without breaking the existing default scan.

## Phases

**Phase Numbering:**
- Integer phases (1, 2, 3): Planned milestone work
- Decimal phases (2.1, 2.2): Urgent insertions (marked with INSERTED)

Decimal phases appear between their surrounding integers in numeric order.

- [x] **Phase 1: CLI & Art** - Wire `opsfetch <tech>` dispatch, aliases, error handling, flag composition, and all 7 ASCII art logos with side-by-side layout (completed 2026-03-27)
- [x] **Phase 2: Tech Stats** - Implement file-based stat collection for all 7 technologies so each focused view shows real data (completed 2026-03-27)

## Phase Details

### Phase 1: CLI & Art
**Goal**: Users can run `opsfetch <tech>` and see a colored ASCII art logo with the correct layout for any supported technology
**Depends on**: Nothing (first phase)
**Requirements**: CLI-01, CLI-02, CLI-03, CLI-04, CLI-05, ART-01, ART-02, ART-03, ART-04
**Success Criteria** (what must be TRUE):
  1. User can run `opsfetch ansible` (or any supported tech name) and get a focused view instead of the full scan
  2. User can use short aliases like `opsfetch k8s`, `opsfetch tf`, `opsfetch gha` and reach the same view as the full name
  3. User sees a descriptive error message when requesting a tech not detected in the repo (not a panic, not silence)
  4. Running `opsfetch ansible --json` outputs JSON and `opsfetch ansible --minimal` renders single-column — existing flags compose correctly
  5. Each of the 7 technologies displays a recognizable ASCII art logo in brand colors by default, and without color when NO_COLOR is set
**Plans:** 2/2 plans complete
Plans:
- [x] 01-01-PLAN.md — CLI dispatch refactor, scanner extension, and ASCII art logos
- [x] 01-02-PLAN.md — Display builders, color enum extension, and visual verification
**UI hint**: yes

### Phase 2: Tech Stats
**Goal**: Each focused tech view displays accurate, file-based statistics drawn from the repo
**Depends on**: Phase 1
**Requirements**: STAT-01, STAT-02, STAT-03, STAT-04, STAT-05, STAT-06, STAT-07, STAT-08
**Success Criteria** (what must be TRUE):
  1. `opsfetch k8s` shows manifest counts, resource types, and namespace count sourced from YAML files (no live cluster queries)
  2. `opsfetch tf` shows .tf file count, provider names, and module count
  3. `opsfetch ansible` shows role count, playbook count, and task file count
  4. `opsfetch gha` shows workflow count, workflow names, and CodeQL/secret scanning presence
  5. `opsfetch docker`, `opsfetch flux`, and `opsfetch git` each show their respective stats as defined in STAT-05 through STAT-07
**Plans:** 2/2 plans complete
Plans:
- [x] 02-01-PLAN.md — Collector enhancements (module_count, task_file_count, commit_count) and K8s file-mode switch
- [x] 02-02-PLAN.md — Display builder rewrites with enriched structured stats for all 7 views

## Progress

**Execution Order:**
Phases execute in numeric order: 1 → 2

| Phase | Plans Complete | Status | Completed |
|-------|----------------|--------|-----------|
| 1. CLI & Art | 2/2 | Complete   | 2026-03-27 |
| 2. Tech Stats | 2/2 | Complete   | 2026-03-27 |
