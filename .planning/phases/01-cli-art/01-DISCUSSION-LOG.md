# Phase 1: CLI & Art - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md -- this log preserves the alternatives considered.

**Date:** 2026-03-27
**Phase:** 01-cli-art
**Areas discussed:** CLI dispatch model, Logo art style & size, Error on undetected tech, ArgoCD grouping

---

## CLI Dispatch Model

### Tech Argument Parsing

| Option | Description | Selected |
|--------|-------------|----------|
| Positional string arg | Single optional positional arg parsed as string, matched manually to known tech names + aliases | :heavy_check_mark: |
| Keep clap subcommands + aliases | Keep current SubCommand enum, add missing variants, use clap's #[command(alias)] | |
| You decide | Claude picks the best approach | |

**User's choice:** Positional string arg
**Notes:** Replaces current SubCommand enum approach. Enables custom error messages and flexible alias matching.

### Alias Design

| Option | Description | Selected |
|--------|-------------|----------|
| Short aliases only | k8s, tf, gha, plus full names | :heavy_check_mark: |
| Full + short + abbreviations | More aliases: k8s/kube, tf/terra, gha/actions, dk/compose, etc. | |
| You decide | Claude picks reasonable aliases | |

**User's choice:** Short aliases only
**Notes:** kubernetes|k8s, terraform|tf, github-actions|gha. No aliases for ansible, docker, flux, git.

---

## Logo Art Style & Size

### Art Style

| Option | Description | Selected |
|--------|-------------|----------|
| Neofetch-style detailed | Larger (~15-20 lines), recognizable icon shapes, visually impressive | :heavy_check_mark: |
| Compact text-art | Keep current ~10 line size, add colors, stay minimal | |
| Onefetch-style minimal | Very clean, ~8-12 lines, no boxes, just logo shape with color | |

**User's choice:** Neofetch-style detailed
**Notes:** Logos should depict recognizable technology symbols.

### Brand Colors

| Option | Description | Selected |
|--------|-------------|----------|
| Single brand color per logo | Each logo in its primary brand color. Clean, consistent, matches neofetch style. | :heavy_check_mark: |
| Multi-color gradients | 2-3 colors per logo for gradient effects | |
| You decide | Claude picks appropriate colors | |

**User's choice:** Single brand color per logo
**Notes:** K8s=Blue, Terraform=Purple, Ansible=Red, GHA=White/Gray, Docker=Cyan, Flux=Blue, Git=Orange.

---

## Error on Undetected Tech

### Not Detected Behavior

| Option | Description | Selected |
|--------|-------------|----------|
| Friendly message + exit 0 | Show logo with "Not detected" message and tip about what opsfetch looks for | :heavy_check_mark: |
| Error message + exit 1 | Print to stderr, exit 1 | |
| Show logo + empty stats | Keep current behavior with zeros/empty | |

**User's choice:** Friendly message + exit 0
**Notes:** Logo still displays. Tip tells user what files/dirs opsfetch looks for.

### Unknown Tech Name

| Option | Description | Selected |
|--------|-------------|----------|
| List supported techs | Print "Unknown technology" + full list of supported techs with aliases. Exit 1. | :heavy_check_mark: |
| Fuzzy suggest | Suggest closest match using string distance | |
| You decide | Claude picks the best approach | |

**User's choice:** List supported techs
**Notes:** Exit 1 since it's a user input error. List all 7 techs with their aliases.

---

## ArgoCD Grouping

| Option | Description | Selected |
|--------|-------------|----------|
| Single 'gitops' entry | Rename from 'flux' to 'gitops'. Combined logo. flux/argocd/argo as aliases. | :heavy_check_mark: |
| Separate entries | Split into opsfetch flux and opsfetch argocd with separate logos (8 techs) | |
| Keep as 'flux' | Keep current naming, ArgoCD data shown under flux | |

**User's choice:** Single 'gitops' entry
**Notes:** `opsfetch gitops` is the canonical name. flux, argocd, argo are aliases. Single combined GitOps logo.

---

## Claude's Discretion

- Logo exact dimensions and ASCII art details
- Internal code structure for alias matching
- "Not detected" tip message content per technology

## Deferred Ideas

None -- discussion stayed within phase scope
