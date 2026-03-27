# Project Retrospective

*A living document updated after each milestone. Lessons feed forward into future planning.*

## Milestone: v1.0 — Per-Technology Focused Views

**Shipped:** 2026-03-27
**Phases:** 2 | **Plans:** 4 | **Sessions:** ~3

### What Was Built
- Positional `opsfetch <tech>` dispatch with alias resolution for 7 technologies
- 7 colored ASCII art logos with side-by-side layout and NO_COLOR support
- Enriched collector data (module_count, task_file_count, commit_count, file-based K8s)
- 7 structured display builders with section headers, list caps, and "Not detected" tips

### What Worked
- Wave-based plan execution kept dependencies clean (collectors before display builders)
- Human-verify checkpoints caught visual issues early
- File-based K8s scanning decision eliminated network dependency in tech mode
- Existing infrastructure (FocusedResult, display_sub.rs, art.rs) made extension straightforward

### What Was Inefficient
- Phase 1 CLI/ART requirements not marked complete in REQUIREMENTS.md traceability during phase completion
- Pre-existing clippy warnings accumulated across phases — should fix as they appear

### Patterns Established
- `collect()` taking `&Path` for all filesystem collectors
- `build_*_detail` returning `Vec<String>` with `hdr()`/`kv()`/`dim_line()` helpers
- `LIST_CAP = 8` with "...and N more" suffix for all list fields
- `spawn_blocking` for all file-based scans, `tokio::spawn` only for network I/O

### Key Lessons
1. Fix clippy warnings immediately — they compound across phases and become noisy
2. Traceability table updates should be part of phase completion, not deferred to milestone

### Cost Observations
- Model mix: ~30% opus (orchestration), ~70% sonnet (execution/verification)
- Sessions: ~3
- Notable: Parallel executor agents reduced wall-clock time significantly for Wave 1

---

## Cross-Milestone Trends

### Process Evolution

| Milestone | Sessions | Phases | Key Change |
|-----------|----------|--------|------------|
| v1.0 | ~3 | 2 | First milestone — established collector/display patterns |

### Top Lessons (Verified Across Milestones)

1. Fix lint warnings immediately rather than accumulating technical debt
2. Human-verify checkpoints are worth the pause — catch visual/UX issues early
