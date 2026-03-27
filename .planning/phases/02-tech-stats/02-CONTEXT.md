# Phase 2: Tech Stats - Context

**Gathered:** 2026-03-27
**Status:** Ready for planning

<domain>
## Phase Boundary

Implement file-based stat collection for all 7 technologies so each focused view (`opsfetch <tech>`) shows real data. Fill gaps in existing collectors (Terraform module count, Ansible task file count, Git commit count), switch K8s focused mode from live cluster to file-based manifest scanning, and enrich all display builders with structured stat output.

The 7 technologies: kubernetes, terraform, ansible, github-actions, docker, gitops (flux+argocd), git.

</domain>

<decisions>
## Implementation Decisions

### K8s File-Mode Stats
- **D-01:** `opsfetch k8s` must use `K8sManifestInfo` (file-based YAML scanning) instead of live cluster `K8sInfo`. No network calls in tech mode.
- **D-02:** Display top 5-6 resource kinds by count (e.g., Deployment: 12, Service: 8) plus a total manifest count. Do not list every kind.
- **D-03:** Show all available data from `K8sManifestInfo`: resource counts, namespaces, CRDs, container images, CPU request total, memory request total, PVC storage, PVC count.
- **D-04:** Organize K8s stats into structured sections with headers: Resources, Namespaces, Requests, Images. Target ~20-30 lines, scannable at a glance.

### Missing Collector Fields
- **D-05:** Terraform module count: count `module {}` block declarations in `.tf` files (module usages, not module definitions).
- **D-06:** Ansible task file count: count files in `tasks/` directories under roles or standalone task YAML files.
- **D-07:** Git commit count: total reachable commits from HEAD (equivalent to `git rev-list --count HEAD`). Use `gix` crate's revision walking.

### Stats Display Density
- **D-08:** All focused views use structured sections with headers — group related stats, not a flat key:value dump.
- **D-09:** List fields (images, namespaces, CRDs, role names, etc.) capped at 8 items with `...and N more` suffix when exceeding cap.

### Stat Additions Beyond Requirements
- **D-10:** Show everything the collectors already gather, not just what STAT-01 through STAT-08 require. If data is collected, display it. Subject to the 8-item list cap.
- **D-11:** Exception: Helm charts in GitOps view show count only (e.g., "Helm Charts: 5"), not individual chart names+versions.

### Claude's Discretion
- Exact section ordering within each tech view
- How to format CPU/memory totals (e.g., "4.5 cores / 8 GiB" vs "4500m CPU, 8192 MiB RAM")
- Whether CRDs get their own subsection or fold into the resource counts section
- Ansible task file detection heuristic details (which files count as "task files")

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Project Context
- `.planning/PROJECT.md` — Project vision, constraints (file-only in tech mode)
- `.planning/REQUIREMENTS.md` — STAT-01 through STAT-08 requirements
- `.planning/ROADMAP.md` — Phase 2 goal and success criteria

### Phase 1 Context
- `.planning/phases/01-cli-art/01-CONTEXT.md` — Prior decisions on CLI dispatch, logo style, error handling, ArgoCD grouping

### Existing Collectors (data sources)
- `src/k8s/manifest.rs` — `K8sManifestInfo` struct and `collect()` — already scans YAML files for resource counts, namespaces, CRDs, images, CPU/mem/PVC
- `src/k8s/mod.rs` — `K8sInfo` struct (live cluster) — NOT to be used in tech mode
- `src/iac/mod.rs` — `TerraformInfo` (tf_file_count, providers) and `AnsibleInfo` (role_count, playbook_count, role_names, playbook_paths, has_cfg)
- `src/iac/terraform.rs` — Terraform collector implementation (needs module count addition)
- `src/iac/ansible.rs` — Ansible collector implementation (needs task file count addition)
- `src/git/mod.rs` — `GitInfo` (branch, last_commit_relative, repo_size_kb — needs commit_count)
- `src/git/repo.rs` — Git collector implementation using `gix` crate
- `src/cicd/mod.rs` — `CicdInfo`/`WorkflowInfo` (workflows, CodeQL, secret scanning)
- `src/container/mod.rs` — `ContainerInfo` (base_images, has_compose, total_image_count)
- `src/gitops.rs` — `GitOpsInfo` (FluxInfo, ArgoCdInfo, HelmChartInfo)

### Display System
- `src/display_sub.rs` — Focused view display builders (all `build_*_detail` functions to be enriched)
- `src/display.rs` — Color helpers (`hdr`, `kv`, `dim_line`), `RenderOpts`, `render_with_logo`

### Scanner
- `src/scanner.rs` — `FocusedResult` enum, `scan_k8s()` (must switch to manifest-based), all `scan_*()` functions

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `K8sManifestInfo` in `src/k8s/manifest.rs`: Already collects all K8s file-based stats needed (resource_counts, namespaces, CRDs, images, CPU/mem/PVC). Just needs to be wired into the focused K8s view.
- `display.rs` helpers: `hdr()`, `kv()`, `dim_line()` — consistent formatting for all display builders
- `WalkBuilder` pattern: Every collector uses the same `ignore::WalkBuilder` setup — reuse for new file counting

### Established Patterns
- Collectors return `*Info` structs with `#[derive(Debug, Default, Serialize)]`
- Display builders return `Vec<String>` and use `hdr`/`kv`/`dim_line` consistently
- Lists use indented `dim_line` entries under a section header
- "Not detected" tips are already in place for every tech

### Integration Points
- `scanner.rs:scan_k8s()` — must change from `tokio::spawn(crate::k8s::collect())` to `spawn_blocking(crate::k8s::collect_manifests(&path))`
- `scanner.rs:FocusedResult::K8s` — variant type must change from `Option<K8sInfo>` to `K8sManifestInfo`
- `display_sub.rs:build_k8s_detail()` — must rewrite to use `K8sManifestInfo` instead of `K8sInfo`
- Three `*Info` structs need new fields: `TerraformInfo.module_count`, `AnsibleInfo.task_file_count`, `GitInfo.commit_count`

</code_context>

<specifics>
## Specific Ideas

No specific requirements — open to standard approaches

</specifics>

<deferred>
## Deferred Ideas

None — discussion stayed within phase scope

</deferred>

---

*Phase: 02-tech-stats*
*Context gathered: 2026-03-27*
