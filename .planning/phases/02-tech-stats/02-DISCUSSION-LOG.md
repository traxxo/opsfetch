# Phase 2: Tech Stats - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-03-27
**Phase:** 02-tech-stats
**Areas discussed:** K8s file-mode stats, Missing collector fields, Stats display density, Stat additions beyond reqs

---

## K8s File-Mode Stats

### Resource Count Display

| Option | Description | Selected |
|--------|-------------|----------|
| Top resources + total | Show top 5-6 resource kinds by count plus total manifest count | ✓ |
| Full breakdown | List every resource kind found with its count | |
| Summary only | Just total manifest count and total resource types count | |

**User's choice:** Top resources + total
**Notes:** Keeps it scannable like neofetch

### CPU/Memory/Images

| Option | Description | Selected |
|--------|-------------|----------|
| Yes, show all available | CPU requests total, memory requests total, PVC storage, unique container images | ✓ |
| CPU/mem only, skip images | Resource requests as quick health indicator, skip image list | |
| Skip resource requests | Stick to just manifest counts per STAT-01 | |

**User's choice:** Yes, show all available
**Notes:** Data is already collected — makes the view rich and useful

---

## Missing Collector Fields

### Terraform Module Count

| Option | Description | Selected |
|--------|-------------|----------|
| module {} blocks in .tf files | Count module block declarations — what users think of as 'modules used' | ✓ |
| Directories with main.tf | Count subdirectories containing main.tf — counts 'module definitions' | |
| You decide | Claude picks | |

**User's choice:** module {} blocks in .tf files
**Notes:** None

### Git Commit Count

| Option | Description | Selected |
|--------|-------------|----------|
| Total repo commits | Count all reachable commits from HEAD | ✓ |
| Current branch only | Commits since branching from main | |
| You decide | Claude picks | |

**User's choice:** Total repo commits
**Notes:** None

---

## Stats Display Density

### View Density

| Option | Description | Selected |
|--------|-------------|----------|
| Structured sections | Group stats into sections with headers. ~20-30 lines, scannable. | ✓ |
| Compact flat list | All stats as simple key:value pairs, no section headers | |
| Expandable detail | Short summary by default, --detail flag for full breakdown | |

**User's choice:** Structured sections
**Notes:** Feels like neofetch — scannable at a glance

### List Cap

| Option | Description | Selected |
|--------|-------------|----------|
| Cap at 8, show '+N more' | Show up to 8 items, then '...and N more' | ✓ |
| Show all | Display every item | |
| Cap at 5 | Tighter cap for compact output | |

**User's choice:** Cap at 8, show '+N more'
**Notes:** None

---

## Stat Additions Beyond Requirements

### Extra Collected Data

| Option | Description | Selected |
|--------|-------------|----------|
| Show everything collected | Display all gathered data, subject to 8-item cap | ✓ |
| Requirements only | Stick strictly to STAT-01 through STAT-08 | |
| You decide per tech | Claude judges case-by-case | |

**User's choice:** Show everything collected
**Notes:** None

### Helm Charts in GitOps View

| Option | Description | Selected |
|--------|-------------|----------|
| Yes, name + version | Show each chart with version for dependency auditing | |
| Count only | Just 'Helm Charts: 5' | ✓ |
| You decide | Claude picks | |

**User's choice:** Count only
**Notes:** User chose count-only despite selecting "show everything" globally — explicit exception for Helm charts

---

## Claude's Discretion

- Exact section ordering within each tech view
- CPU/memory total formatting
- CRD subsection placement
- Ansible task file detection heuristic details

## Deferred Ideas

None — discussion stayed within phase scope
