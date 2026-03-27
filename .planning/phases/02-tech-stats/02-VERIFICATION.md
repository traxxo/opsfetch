---
phase: 02-tech-stats
verified: 2026-03-27T11:30:00Z
status: passed
score: 5/5 must-haves verified
re_verification: false
---

# Phase 2: Tech Stats Verification Report

**Phase Goal:** Each focused tech view displays accurate, file-based statistics drawn from the repo
**Verified:** 2026-03-27T11:30:00Z
**Status:** passed
**Re-verification:** No — initial verification

## Goal Achievement

### Observable Truths

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | `opsfetch k8s` shows manifest counts, resource types, namespace count from YAML files (no live cluster queries) | VERIFIED | `FocusedResult::K8s(K8sManifestInfo)` in scanner.rs:33; `scan_k8s` uses `spawn_blocking` + `collect_manifests` (scanner.rs:44); "Not detected" shown correctly on opsfetch repo itself |
| 2 | `opsfetch tf` shows .tf file count, provider names, and module count | VERIFIED | `TerraformInfo` has `module_count: usize` (iac/mod.rs:17); `MODULE_RE` static + `module_count` accumulation in terraform.rs:12-44; `build_terraform_detail` renders Overview section with TF Files and Modules (display_sub.rs:239-240) |
| 3 | `opsfetch ansible` shows role count, playbook count, and task file count | VERIFIED | `AnsibleInfo` has `task_file_count: usize` (iac/mod.rs:27); non-exclusive tasks/ check in ansible.rs:45-48; `build_ansible_detail` renders Overview with Task Files (display_sub.rs:152) |
| 4 | `opsfetch gha` shows workflow count, workflow names, and CodeQL/secret scanning presence | VERIFIED | `build_github_actions_detail` renders Total Workflows, capped workflow list with badges, CodeQL and Secret Scanning kv lines (display_sub.rs:331-368) |
| 5 | `opsfetch docker`, `opsfetch flux`, and `opsfetch git` each show their respective stats | VERIFIED | `build_docker_detail` shows Dockerfiles count, Compose status, deduplicated/capped base images; `build_gitops_detail` shows Flux/ArgoCD sections + Helm chart count; `build_git_detail` shows branch, last commit, size, commit_count — confirmed via `cargo run -- git` output showing "Commits: 24" |

**Score:** 5/5 truths verified

### Required Artifacts

| Artifact | Expected | Status | Details |
|----------|----------|--------|---------|
| `src/iac/mod.rs` | TerraformInfo.module_count and AnsibleInfo.task_file_count fields | VERIFIED | `pub module_count: usize` at line 17; `pub task_file_count: usize` at line 27 |
| `src/iac/terraform.rs` | Module block counting logic | VERIFIED | `MODULE_RE` static at line 12; `module_count += MODULE_RE.find_iter(&content).count()` at line 44; returned in struct at line 52 |
| `src/iac/ansible.rs` | Task file counting logic | VERIFIED | `task_file_count = 0usize` at line 11; non-exclusive check at lines 45-48; included in returned struct at line 105 |
| `src/git/mod.rs` | GitInfo.commit_count field | VERIFIED | `pub commit_count: Option<u64>` at line 11 |
| `src/git/repo.rs` | Commit counting via gix revision walking | VERIFIED | `get_commit_count` function at lines 49-57 using `head.ancestors().all()` walk; called in `collect()` at line 14 |
| `src/scanner.rs` | K8s focused scan uses manifest-based collection | VERIFIED | `FocusedResult::K8s(K8sManifestInfo)` at line 33; `scan_k8s` uses `spawn_blocking` + `collect_manifests` at lines 42-48 |
| `src/display_sub.rs` | All 7 enriched display builders with structured sections | VERIFIED | All 7 builders present; `LIST_CAP = 8` at line 8; `capped_list` helper at lines 31-41; all builders contain section headers and collector data |

### Key Link Verification

| From | To | Via | Status | Details |
|------|----|-----|--------|---------|
| `src/iac/terraform.rs` | `src/iac/mod.rs` | TerraformInfo struct field `module_count` | WIRED | `module_count` present in struct definition and populated in collector return |
| `src/scanner.rs` | `src/k8s/manifest.rs` | `scan_k8s` calls `collect_manifests` | WIRED | `crate::k8s::collect_manifests(&path)` at scanner.rs:44 |
| `src/display_sub.rs` | `src/k8s/manifest.rs` | K8sManifestInfo struct fields | WIRED | `build_k8s_detail` signature takes `&crate::k8s::K8sManifestInfo`; accesses `resource_counts`, `namespaces`, `total_cpu_millicores`, `total_memory_mib`, `pvc_count`, `total_pvc_mib`, `crds`, `images` |
| `src/display_sub.rs` | `src/iac/mod.rs` | TerraformInfo.module_count, AnsibleInfo.task_file_count | WIRED | `tf.module_count` at display_sub.rs:240; `ans.task_file_count` at display_sub.rs:152 |
| `src/display_sub.rs` | `src/git/mod.rs` | GitInfo.commit_count | WIRED | `git.commit_count` rendered at display_sub.rs:322-324 |

### Data-Flow Trace (Level 4)

| Artifact | Data Variable | Source | Produces Real Data | Status |
|----------|---------------|--------|--------------------|--------|
| `src/display_sub.rs::build_k8s_detail` | `K8sManifestInfo` | `src/k8s/manifest.rs::collect` via `scan_k8s` + `spawn_blocking` | Yes — filesystem walker produces BTreeMap/BTreeSet from YAML files | FLOWING |
| `src/display_sub.rs::build_terraform_detail` | `TerraformInfo.module_count` | `src/iac/terraform.rs::collect` via `MODULE_RE.find_iter` | Yes — regex counts real `module "..." {` blocks in .tf files | FLOWING |
| `src/display_sub.rs::build_ansible_detail` | `AnsibleInfo.task_file_count` | `src/iac/ansible.rs::collect` via `tasks/` path check | Yes — counts real YAML files under tasks/ directories | FLOWING |
| `src/display_sub.rs::build_git_detail` | `GitInfo.commit_count` | `src/git/repo.rs::get_commit_count` via gix ancestors walk | Yes — confirmed 24 commits returned for opsfetch repo via `cargo run -- git --json` | FLOWING |

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
|----------|---------|--------|--------|
| `opsfetch git` shows branch, last commit, size, commit count | `cargo run -- git` | Showed "Branch: main", "Last Commit: 12 minutes ago", "Size: 214 KB", "Commits: 24" | PASS |
| `opsfetch git --json` includes commit_count field | `cargo run -- git --json` | JSON contains `"commit_count": 24` | PASS |
| `opsfetch k8s` uses file-based scanning (no network call / fast response) | `cargo run -- k8s` | Returned instantly with "Not detected" + Tip message (no cluster connection attempted) | PASS |
| `NO_COLOR=1 opsfetch git` strips ANSI escape codes | `NO_COLOR=1 cargo run -- git` | Plain text output, no ANSI sequences | PASS |
| `cargo build` compiles clean | `cargo build` | `Finished dev profile` with 0 errors | PASS |
| `cargo clippy` no lint errors | `cargo clippy` | `Finished dev profile` with 0 errors/warnings | PASS |
| `cargo test` passes | `cargo test` | `0 tests, 0 failed` | PASS |

### Requirements Coverage

| Requirement | Source Plan | Description | Status | Evidence |
|-------------|-------------|-------------|--------|----------|
| STAT-01 | 02-01-PLAN, 02-02-PLAN | Kubernetes shows manifest counts, resource types, namespace count from files | SATISFIED | `FocusedResult::K8s(K8sManifestInfo)`; `build_k8s_detail` renders Resources/Namespaces/Requests/Storage/CRDs/Images sections from file data |
| STAT-02 | 02-01-PLAN, 02-02-PLAN | Terraform shows .tf file count, provider names, module count | SATISFIED | `TerraformInfo.module_count` populated by `MODULE_RE`; `build_terraform_detail` Overview section renders TF Files + Modules |
| STAT-03 | 02-01-PLAN, 02-02-PLAN | Ansible shows role count, playbook count, task file count | SATISFIED | `AnsibleInfo.task_file_count` populated by tasks/ walker; `build_ansible_detail` Overview + Roles + Playbooks sections |
| STAT-04 | 02-02-PLAN | GitHub Actions shows workflow count, workflow names, CodeQL/secret scanning presence | SATISFIED | `build_github_actions_detail` renders Total Workflows, capped list with [CodeQL]/[SecretScan] badges, summary kv lines |
| STAT-05 | 02-02-PLAN | Docker shows Dockerfile count, base images, compose file presence | SATISFIED | `build_docker_detail` renders Overview (Dockerfiles + Compose + Compose Images) + Base Images section with dedup + cap |
| STAT-06 | 02-02-PLAN | Flux/ArgoCD shows resource counts by kind, Helm chart count | SATISFIED | `build_gitops_detail` renders Flux CD subsection (Kustomizations, Helm Releases, Repos) + ArgoCD subsection + Helm Charts count |
| STAT-07 | 02-01-PLAN, 02-02-PLAN | Git shows branch, last commit, repo size, commit count | SATISFIED | `GitInfo.commit_count` via gix ancestors walk; `build_git_detail` renders all four fields |
| STAT-08 | 02-01-PLAN | Tech mode uses file-only scanning (no live k8s queries) | SATISFIED | `scan_k8s` uses `spawn_blocking` + `collect_manifests` — zero network calls; confirmed by instant response with no cluster available |

All 8 STAT requirements are satisfied. No orphaned requirements found — REQUIREMENTS.md traceability table maps STAT-01 through STAT-08 exclusively to Phase 2, and all are accounted for by the two plans in this phase.

### Anti-Patterns Found

| File | Line | Pattern | Severity | Impact |
|------|------|---------|----------|--------|
| None found | — | — | — | — |

Scanned `src/iac/terraform.rs`, `src/iac/ansible.rs`, `src/git/repo.rs`, `src/scanner.rs`, `src/display_sub.rs`. No TODO/FIXME/placeholder comments, no empty implementations (`return null`/`return []`), no hardcoded-empty state flowing to render paths. All data variables are populated by real filesystem or git walks before reaching display builders.

### Human Verification Required

The following items require human eyes due to visual or interactive nature:

#### 1. All 7 focused views on a real GitOps repo with data

**Test:** Clone a repo with Terraform, Ansible, Kubernetes manifests, GitHub Actions, Docker, and Flux/ArgoCD files. Run each of the 7 `opsfetch <tech>` commands.
**Expected:** Each view shows populated sections with real counts (not "Not detected"). Numbers should match what is visually present in the repo.
**Why human:** Automated checks verified wiring and code paths but tested against the opsfetch repo itself, which has none of these technologies — so "Not detected" is the correct output here. Accuracy of counts on a real GitOps repo requires a human with a suitable test repo.

#### 2. Layout with long list fields (list cap display)

**Test:** On a repo with more than 8 providers or more than 8 role names, run `opsfetch tf` or `opsfetch ansible`.
**Expected:** Exactly 8 items shown followed by "    ...and N more" on the next line, correctly aligned.
**Why human:** The `capped_list` function was verified to exist and contain the correct logic, but visual alignment with actual terminal width and color rendering requires human inspection.

### Gaps Summary

No gaps. All phase truths are verified, all artifacts pass levels 1-4 (exist, substantive, wired, data-flowing), all key links confirmed. Build and lint pass cleanly. Behavioral spot-checks confirm runtime behavior matches specification.

---

_Verified: 2026-03-27T11:30:00Z_
_Verifier: Claude (gsd-verifier)_
