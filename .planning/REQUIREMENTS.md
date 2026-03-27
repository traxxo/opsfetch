# Requirements: opsfetch

**Defined:** 2026-03-27
**Core Value:** Instant, beautiful visibility into what technologies a GitOps repo uses — at a glance from the terminal.

## v1 Requirements

Requirements for per-technology focused view. Each maps to roadmap phases.

### CLI Interface

- [ ] **CLI-01**: User can run `opsfetch <tech>` to view focused info for one technology
- [ ] **CLI-02**: User can use aliases (k8s, tf, gha) interchangeably with full names
- [ ] **CLI-03**: User sees clear error message when requested tech is not detected in the repo
- [ ] **CLI-04**: User can combine tech arg with --json for JSON output of that tech's stats
- [ ] **CLI-05**: User can combine tech arg with --minimal for single-column layout

### ASCII Art

- [ ] **ART-01**: Each of the 7 supported technologies has a hardcoded ASCII art logo
- [ ] **ART-02**: Logos render in brand colors by default
- [ ] **ART-03**: Logos render without color when NO_COLOR is set
- [ ] **ART-04**: Tech view uses side-by-side layout (logo left, stats right)

### Stats

- [x] **STAT-01**: Kubernetes shows manifest counts, resource types, namespace count from files
- [x] **STAT-02**: Terraform shows .tf file count, provider names, module count
- [x] **STAT-03**: Ansible shows role count, playbook count, task file count
- [ ] **STAT-04**: GitHub Actions shows workflow count, workflow names, CodeQL/secret scanning presence
- [ ] **STAT-05**: Docker shows Dockerfile count, base images, compose file presence
- [ ] **STAT-06**: Flux/ArgoCD shows resource counts by kind, Helm chart count
- [x] **STAT-07**: Git shows branch, last commit, repo size, commit count
- [x] **STAT-08**: Tech mode uses file-only scanning (no live k8s queries)

## v2 Requirements

### Enhanced Stats

- **ESTAT-01**: Per-technology trend over git history (e.g., how many Dockerfiles added over time)
- **ESTAT-02**: Cross-technology dependency mapping (e.g., Terraform provisions what k8s consumes)

### Additional Technologies

- **TECH-01**: Support for Pulumi detection and stats
- **TECH-02**: Support for Kustomize detection and stats

## Out of Scope

| Feature | Reason |
|---------|--------|
| Live cluster queries in tech mode | Tech mode is file-based only for speed and offline capability |
| Custom/plugin ASCII art | Hardcoded logos keep binary simple and fast |
| Interactive TUI | Print-and-exit tool like neofetch |
| Remote repo scanning | Local filesystem only |

## Traceability

Which phases cover which requirements. Updated during roadmap creation.

| Requirement | Phase | Status |
|-------------|-------|--------|
| CLI-01 | Phase 1 | Pending |
| CLI-02 | Phase 1 | Pending |
| CLI-03 | Phase 1 | Pending |
| CLI-04 | Phase 1 | Pending |
| CLI-05 | Phase 1 | Pending |
| ART-01 | Phase 1 | Pending |
| ART-02 | Phase 1 | Pending |
| ART-03 | Phase 1 | Pending |
| ART-04 | Phase 1 | Pending |
| STAT-01 | Phase 2 | Complete |
| STAT-02 | Phase 2 | Complete |
| STAT-03 | Phase 2 | Complete |
| STAT-04 | Phase 2 | Pending |
| STAT-05 | Phase 2 | Pending |
| STAT-06 | Phase 2 | Pending |
| STAT-07 | Phase 2 | Complete |
| STAT-08 | Phase 2 | Complete |

**Coverage:**
- v1 requirements: 17 total
- Mapped to phases: 17
- Unmapped: 0

---
*Requirements defined: 2026-03-27*
*Last updated: 2026-03-27 after roadmap creation*
