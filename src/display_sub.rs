use crate::{
    display::{dim_line, hdr, kv, render_with_logo, C, RenderOpts},
    scanner::FocusedResult,
};

const MIN_COLS_FOR_LOGO: u16 = 90;

const LIST_CAP: usize = 8;

pub fn render_focused(result: &FocusedResult, logo: &[&str], opts: &RenderOpts) {
    let use_color = !opts.no_color && std::env::var("NO_COLOR").is_err();
    let minimal   = opts.minimal || crate::terminal_width() < MIN_COLS_FOR_LOGO;
    let info      = build_focused_info(result, use_color);
    render_with_logo(logo, &info, minimal, use_color);
}

fn build_focused_info(result: &FocusedResult, uc: bool) -> Vec<String> {
    match result {
        FocusedResult::K8s(info)           => build_k8s_detail(info, uc),
        FocusedResult::Ansible(info)       => build_ansible_detail(info, uc),
        FocusedResult::GitOps(info)        => build_gitops_detail(info, uc),
        FocusedResult::GithubActions(info) => build_github_actions_detail(info, uc),
        FocusedResult::Terraform(info)     => build_terraform_detail(info, uc),
        FocusedResult::Docker(info)        => build_docker_detail(info, uc),
        FocusedResult::Git(info)           => build_git_detail(info, uc),
    }
}

// ── List cap helper ───────────────────────────────────────────────────────────

fn capped_list(items: &[impl AsRef<str>], uc: bool) -> Vec<String> {
    let mut v = Vec::new();
    let show = items.len().min(LIST_CAP);
    for item in &items[..show] {
        v.push(dim_line(&format!("    {}", item.as_ref()), uc));
    }
    if items.len() > LIST_CAP {
        v.push(dim_line(&format!("    ...and {} more", items.len() - LIST_CAP), uc));
    }
    v
}

// ── Kubernetes ────────────────────────────────────────────────────────────────

fn build_k8s_detail(k8s: &crate::k8s::K8sManifestInfo, uc: bool) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    v.push(hdr("Kubernetes", uc, C::Blue));

    let total: usize = k8s.resource_counts.values().sum();
    if total == 0 && k8s.namespaces.is_empty() {
        v.push(dim_line("  Not detected in this repository", uc));
        v.push(dim_line("  Tip: opsfetch looks for Kubernetes YAML manifests", uc));
        return v;
    }

    // -- Resources --
    v.push(String::new());
    v.push(hdr("  Resources", uc, C::Blue));
    v.push(kv("  Total Manifests", &total.to_string(), uc, C::Blue));

    let mut sorted: Vec<(&String, &usize)> = k8s.resource_counts.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));
    let show_kinds = sorted.len().min(6);
    for (kind, count) in &sorted[..show_kinds] {
        v.push(kv(&format!("    {}", kind), &count.to_string(), uc, C::Blue));
    }
    if sorted.len() > 6 {
        v.push(dim_line(&format!("    ...and {} more kinds", sorted.len() - 6), uc));
    }

    // -- Namespaces --
    if !k8s.namespaces.is_empty() {
        v.push(String::new());
        v.push(hdr(&format!("  Namespaces ({})", k8s.namespaces.len()), uc, C::Blue));
        let ns_list: Vec<String> = k8s.namespaces.iter().cloned().collect();
        for line in capped_list(&ns_list, uc) {
            v.push(line);
        }
    }

    // -- Requests -- (only if values > 0)
    if k8s.total_cpu_millicores > 0 || k8s.total_memory_mib > 0 {
        v.push(String::new());
        v.push(hdr("  Requests", uc, C::Blue));
        if k8s.total_cpu_millicores > 0 {
            let cores = format!("{:.1} cores", k8s.total_cpu_millicores as f64 / 1000.0);
            v.push(kv("    CPU", &cores, uc, C::Blue));
        }
        if k8s.total_memory_mib > 0 {
            let mem = if k8s.total_memory_mib >= 1024 {
                format!("{:.1} GiB", k8s.total_memory_mib as f64 / 1024.0)
            } else {
                format!("{} MiB", k8s.total_memory_mib)
            };
            v.push(kv("    Memory", &mem, uc, C::Blue));
        }
    }

    // -- Storage -- (only if PVCs present)
    if k8s.pvc_count > 0 {
        v.push(String::new());
        v.push(hdr("  Storage", uc, C::Blue));
        v.push(kv("    PVCs", &k8s.pvc_count.to_string(), uc, C::Blue));
        let total_pvc = if k8s.total_pvc_mib >= 1024 {
            format!("{:.1} GiB", k8s.total_pvc_mib as f64 / 1024.0)
        } else {
            format!("{} MiB", k8s.total_pvc_mib)
        };
        v.push(kv("    Total", &total_pvc, uc, C::Blue));
    }

    // -- CRDs -- (only if non-empty)
    if !k8s.crds.is_empty() {
        v.push(String::new());
        v.push(hdr(&format!("  CRDs ({})", k8s.crds.len()), uc, C::Blue));
        let crd_list: Vec<String> = k8s.crds.iter().cloned().collect();
        for line in capped_list(&crd_list, uc) {
            v.push(line);
        }
    }

    // -- Images -- (only if non-empty)
    if !k8s.images.is_empty() {
        v.push(String::new());
        v.push(hdr(&format!("  Images ({})", k8s.images.len()), uc, C::Blue));
        let img_list: Vec<String> = k8s.images.iter().cloned().collect();
        for line in capped_list(&img_list, uc) {
            v.push(line);
        }
    }

    v
}

// ── Ansible ───────────────────────────────────────────────────────────────────

fn build_ansible_detail(ansible: &Option<crate::iac::AnsibleInfo>, uc: bool) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    v.push(hdr("Ansible", uc, C::Purple));

    let Some(ans) = ansible else {
        v.push(dim_line("  Not detected in this repository", uc));
        v.push(dim_line("  Tip: opsfetch looks for roles/ directories and playbook YAML files", uc));
        return v;
    };

    v.push(kv("  ansible.cfg", if ans.has_cfg { "found" } else { "not found" }, uc, C::Purple));

    // -- Overview --
    v.push(String::new());
    v.push(hdr("  Overview", uc, C::Purple));
    v.push(kv("    Task Files", &ans.task_file_count.to_string(), uc, C::Purple));

    // -- Roles --
    if !ans.role_names.is_empty() {
        v.push(String::new());
        v.push(hdr(&format!("  Roles ({})", ans.role_count), uc, C::Purple));
        for line in capped_list(&ans.role_names, uc) {
            v.push(line);
        }
    } else {
        v.push(kv("  Roles", "0", uc, C::Purple));
    }

    // -- Playbooks --
    if !ans.playbook_paths.is_empty() {
        v.push(String::new());
        v.push(hdr(&format!("  Playbooks ({})", ans.playbook_count), uc, C::Purple));
        for line in capped_list(&ans.playbook_paths, uc) {
            v.push(line);
        }
    } else {
        v.push(kv("  Playbooks", "0", uc, C::Purple));
    }

    v
}

// ── GitOps ────────────────────────────────────────────────────────────────────

fn build_gitops_detail(gitops: &crate::gitops::GitOpsInfo, uc: bool) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    v.push(hdr("GitOps", uc, C::Blue));

    if gitops.flux.is_none() && gitops.argocd.is_none() && gitops.helm_charts.is_empty() {
        v.push(dim_line("  Not detected in this repository", uc));
        v.push(dim_line("  Tip: opsfetch looks for Flux CD (toolkit.fluxcd.io) and", uc));
        v.push(dim_line("  ArgoCD (argoproj.io) resources in YAML files", uc));
        return v;
    }

    if let Some(flux) = &gitops.flux {
        v.push(hdr("  Flux CD", uc, C::Blue));
        v.push(kv("    Kustomizations",   &flux.kustomizations.to_string(),   uc, C::Blue));
        v.push(kv("    Helm Releases",    &flux.helm_releases.to_string(),    uc, C::Blue));
        v.push(kv("    Git Repositories", &flux.git_repositories.to_string(), uc, C::Blue));
        v.push(kv("    Helm Repositories",&flux.helm_repositories.to_string(),uc, C::Blue));
        v.push(kv("    OCI Repositories", &flux.oci_repositories.to_string(), uc, C::Blue));

        let total_sources = flux.git_repositories + flux.helm_repositories + flux.oci_repositories;
        v.push(String::new());
        v.push(kv("    Total Sources", &total_sources.to_string(), uc, C::Blue));
    }

    if let Some(argo) = &gitops.argocd {
        v.push(String::new());
        v.push(hdr("  ArgoCD", uc, C::Blue));
        v.push(kv("    Applications",   &argo.applications.to_string(),    uc, C::Blue));
        v.push(kv("    ApplicationSets",&argo.application_sets.to_string(),uc, C::Blue));
        if argo.applications > 0 {
            let s = format!("{} / {}", argo.auto_sync_count, argo.applications);
            v.push(kv("    Auto-Sync", &s, uc, C::Blue));
        }
    }

    if !gitops.helm_charts.is_empty() {
        v.push(String::new());
        v.push(kv("  Helm Charts", &gitops.helm_charts.len().to_string(), uc, C::Blue));
    }

    v
}

// ── Terraform ─────────────────────────────────────────────────────────────────

fn build_terraform_detail(terraform: &Option<crate::iac::TerraformInfo>, uc: bool) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    v.push(hdr("Terraform", uc, C::Purple));

    let Some(tf) = terraform else {
        v.push(dim_line("  Not detected in this repository", uc));
        v.push(dim_line("  Tip: opsfetch looks for .tf files in terraform/ directories", uc));
        return v;
    };

    // -- Overview --
    v.push(String::new());
    v.push(hdr("  Overview", uc, C::Purple));
    v.push(kv("    TF Files", &tf.tf_file_count.to_string(), uc, C::Purple));
    v.push(kv("    Modules", &tf.module_count.to_string(), uc, C::Purple));

    // -- Providers --
    if !tf.providers.is_empty() {
        v.push(String::new());
        v.push(hdr(&format!("  Providers ({})", tf.providers.len()), uc, C::Purple));
        for line in capped_list(&tf.providers, uc) {
            v.push(line);
        }
    } else {
        v.push(kv("  Providers", "none detected", uc, C::Purple));
    }

    v
}

// ── Docker ────────────────────────────────────────────────────────────────────

fn build_docker_detail(container: &crate::container::ContainerInfo, uc: bool) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    v.push(hdr("Docker", uc, C::Cyan));

    if container.base_images.is_empty() && !container.has_compose {
        v.push(dim_line("  Not detected in this repository", uc));
        v.push(dim_line("  Tip: opsfetch looks for Dockerfiles and docker-compose files", uc));
        return v;
    }

    // -- Overview --
    v.push(String::new());
    v.push(hdr("  Overview", uc, C::Cyan));
    v.push(kv("    Dockerfiles", &container.base_images.len().to_string(), uc, C::Cyan));
    v.push(kv(
        "    Compose",
        if container.has_compose { "detected" } else { "not found" },
        uc,
        C::Cyan,
    ));
    if container.has_compose && container.total_image_count > 0 {
        v.push(kv("    Compose Images", &container.total_image_count.to_string(), uc, C::Cyan));
    }

    // -- Base Images (deduplicated) --
    if !container.base_images.is_empty() {
        let mut uniq: Vec<String> = container.base_images.clone();
        uniq.sort();
        uniq.dedup();
        v.push(String::new());
        v.push(hdr(&format!("  Base Images ({})", uniq.len()), uc, C::Cyan));
        for line in capped_list(&uniq, uc) {
            v.push(line);
        }
    }

    v
}

// ── Git ───────────────────────────────────────────────────────────────────────

fn build_git_detail(git: &crate::git::GitInfo, uc: bool) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    v.push(hdr("Git", uc, C::Orange));

    if git.branch.is_none() && git.last_commit_relative.is_none() && git.repo_size_kb.is_none() {
        v.push(dim_line("  Not detected in this repository", uc));
        v.push(dim_line("  Tip: opsfetch looks for a .git directory", uc));
        return v;
    }

    if let Some(branch) = &git.branch {
        v.push(kv("  Branch", branch, uc, C::Orange));
    }
    if let Some(commit) = &git.last_commit_relative {
        v.push(kv("  Last Commit", commit, uc, C::Orange));
    }
    if let Some(kb) = git.repo_size_kb {
        if kb >= 1024 {
            v.push(kv("  Size", &format!("{:.1} MB", kb as f64 / 1024.0), uc, C::Orange));
        } else {
            v.push(kv("  Size", &format!("{} KB", kb), uc, C::Orange));
        }
    }
    if let Some(count) = git.commit_count {
        v.push(kv("  Commits", &count.to_string(), uc, C::Orange));
    }

    v
}

// ── GitHub Actions ────────────────────────────────────────────────────────────

fn build_github_actions_detail(cicd: &crate::cicd::CicdInfo, uc: bool) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    v.push(hdr("GitHub Actions", uc, C::Cyan));

    if cicd.workflows.is_empty() {
        v.push(dim_line("  Not detected in this repository", uc));
        v.push(dim_line("  Tip: opsfetch looks for .github/workflows/*.yml files", uc));
        return v;
    }

    v.push(kv("  Total Workflows", &cicd.workflows.len().to_string(), uc, C::Cyan));
    v.push(String::new());
    v.push(hdr("  Workflows", uc, C::Cyan));

    let show = cicd.workflows.len().min(LIST_CAP);
    for wf in &cicd.workflows[..show] {
        let mut badges = Vec::new();
        if wf.has_codeql          { badges.push("CodeQL"); }
        if wf.has_secret_scanning { badges.push("SecretScan"); }
        let suffix = if badges.is_empty() {
            String::new()
        } else {
            format!("  [{}]", badges.join(", "))
        };
        v.push(dim_line(&format!("    {}{}", wf.name, suffix), uc));
    }
    if cicd.workflows.len() > LIST_CAP {
        v.push(dim_line(&format!("    ...and {} more", cicd.workflows.len() - LIST_CAP), uc));
    }

    let has_codeql  = cicd.workflows.iter().any(|w| w.has_codeql);
    let has_secrets = cicd.workflows.iter().any(|w| w.has_secret_scanning);

    v.push(String::new());
    v.push(kv("  CodeQL",          if has_codeql  { "enabled" } else { "not detected" }, uc, C::Cyan));
    v.push(kv("  Secret Scanning", if has_secrets { "enabled" } else { "not detected" }, uc, C::Cyan));

    v
}
