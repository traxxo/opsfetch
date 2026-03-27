---
phase: 02-tech-stats
plan: 01
subsystem: infra
tags: [rust, gix, regex, terraform, ansible, git, kubernetes]

requires:
  - phase: 01-cli-art
    provides: FocusedResult enum, display_sub.rs build_*_detail functions, scanner.rs scan_* functions

provides:
  - TerraformInfo.module_count field populated by MODULE_RE regex matching module blocks
  - AnsibleInfo.task_file_count field populated by counting YAML files under tasks/ dirs
  - GitInfo.commit_count field populated by gix revision walking from HEAD
  - FocusedResult::K8s holds K8sManifestInfo (file-based), not Option<K8sInfo> (live cluster)
  - scan_k8s uses spawn_blocking + collect_manifests (no network calls in tech mode)

affects: [02-02-display-enrichment]

tech-stack:
  added: []
  patterns:
    - "LazyLock<Regex> static for module counting in terraform.rs"
    - "gix ancestor walking for commit counting in git/repo.rs"
    - "Non-exclusive task file check before role detection in ansible.rs"

key-files:
  created: []
  modified:
    - src/iac/mod.rs
    - src/iac/terraform.rs
    - src/iac/ansible.rs
    - src/git/mod.rs
    - src/git/repo.rs
    - src/scanner.rs
    - src/display_sub.rs

key-decisions:
  - "K8s focused mode uses K8sManifestInfo (file-based) not K8sInfo (live cluster)"
  - "task_file_count counts all .yml/.yaml files under any tasks/ directory, non-exclusively"
  - "commit_count uses gix head_commit().ancestors().all() walk, returns Option<u64>"
  - "module_count uses MODULE_RE matching ^\s*module \"...\"\s*{ to count Terraform module blocks"

patterns-established:
  - "Non-exclusive counters: task_file_count check has no continue so role detection still fires"
  - "LazyLock<Regex> pattern for Terraform: MODULE_RE alongside existing PROVIDER_RE"

requirements-completed: [STAT-01, STAT-02, STAT-03, STAT-07, STAT-08]

duration: 15min
completed: 2026-03-27
---

# Phase 2 Plan 1: Tech Stats Data Layer Summary

**Added module_count/task_file_count/commit_count collector fields and switched K8s focused mode from live cluster queries to file-based manifest scanning**

## Performance

- **Duration:** ~15 min
- **Started:** 2026-03-27T10:45:00Z
- **Completed:** 2026-03-27T11:00:00Z
- **Tasks:** 2
- **Files modified:** 7

## Accomplishments

- TerraformInfo gains `module_count: usize` populated by regex-counting `module "..." {` blocks in `.tf` files
- AnsibleInfo gains `task_file_count: usize` counting `.yml/.yaml` files under any `tasks/` directory
- GitInfo gains `commit_count: Option<u64>` using `gix` ancestor revision walking from HEAD
- `FocusedResult::K8s` changed from `Option<K8sInfo>` to `K8sManifestInfo` — focused K8s scan is now fully file-based with zero network calls
- `build_k8s_detail` rewritten to render `K8sManifestInfo` (manifest totals, namespace count)

## Task Commits

Each task was committed atomically:

1. **Task 1: Add missing fields to collector structs and implementations** - `29c691f` (feat)
2. **Task 2: Switch K8s focused scanner from live cluster to file-based manifest scanning** - `c81f700` (feat)

**Plan metadata:** see final docs commit

## Files Created/Modified

- `src/iac/mod.rs` - Added `module_count` to TerraformInfo, `task_file_count` to AnsibleInfo
- `src/iac/terraform.rs` - Added MODULE_RE static, module_count accumulation, included in returned struct
- `src/iac/ansible.rs` - Added task_file_count counter, non-exclusive tasks/ path check, included in returned struct
- `src/git/mod.rs` - Added `commit_count: Option<u64>` to GitInfo
- `src/git/repo.rs` - Added `get_commit_count` function using gix ancestors walk
- `src/scanner.rs` - Changed FocusedResult::K8s to K8sManifestInfo, rewrote scan_k8s to use spawn_blocking
- `src/display_sub.rs` - Rewrote build_k8s_detail to accept &K8sManifestInfo

## Decisions Made

- Task file counting is non-exclusive: the `tasks/` check does not `continue`, so role detection still fires for `roles/<name>/tasks/main.yml` — this means a role's task files are counted both in `task_file_count` and contribute to `role_names`. Consistent with D-06.
- K8s display stub shows manifest total and namespace count only; full stat rendering is Plan 02's scope (D-04).

## Deviations from Plan

None - plan executed exactly as written.

## Issues Encountered

None.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- All three new collector fields (module_count, task_file_count, commit_count) are populated and serializable
- FocusedResult::K8s wired to K8sManifestInfo — display builders in plan 02 can safely read all K8sManifestInfo fields
- `build_k8s_detail` is a minimal stub — plan 02 will enrich it with full stats per D-02/D-03/D-04

---
*Phase: 02-tech-stats*
*Completed: 2026-03-27*
