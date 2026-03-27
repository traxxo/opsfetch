use crate::{
    display::{dim_line, hdr, kv, render_with_logo, C, RenderOpts},
    scanner::FocusedResult,
};

const MIN_COLS_FOR_LOGO: u16 = 90;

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

// ── Kubernetes ────────────────────────────────────────────────────────────────

fn build_k8s_detail(k8s: &Option<crate::k8s::K8sInfo>, uc: bool) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    v.push(hdr("Kubernetes", uc, C::Blue));

    let Some(k8s) = k8s else {
        v.push(dim_line("  Not detected in this repository", uc));
        v.push(dim_line("  Tip: opsfetch checks for a live Kubernetes cluster connection", uc));
        return v;
    };

    if let Some(ctx) = &k8s.context {
        v.push(kv("  Context", ctx, uc, C::Blue));
    }
    if let Some(url) = &k8s.cluster_url {
        v.push(kv("  Cluster", url, uc, C::Blue));
    }

    if !k8s.node_statuses.is_empty() {
        v.push(String::new());
        v.push(hdr("  Nodes", uc, C::Blue));
        for node in &k8s.node_statuses {
            let status = if node.ready { "Ready" } else { "NotReady" };
            v.push(kv(&format!("    {}", node.name), status, uc, C::Blue));
        }
    }

    if !k8s.crashloop_pods.is_empty() {
        v.push(String::new());
        v.push(hdr("  CrashLoopBackOff", uc, C::Blue));
        for pod in &k8s.crashloop_pods {
            v.push(dim_line(&format!("    {}", pod), uc));
        }
    }

    if !k8s.pending_pods.is_empty() {
        v.push(String::new());
        v.push(hdr("  Pending", uc, C::Blue));
        for pod in &k8s.pending_pods {
            v.push(dim_line(&format!("    {}", pod), uc));
        }
    }

    v.push(String::new());
    v.push(dim_line(&format!("  {} node(s) total", k8s.node_statuses.len()), uc));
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

    if !ans.role_names.is_empty() {
        v.push(String::new());
        v.push(hdr(&format!("  Roles ({})", ans.role_count), uc, C::Purple));
        for name in &ans.role_names {
            v.push(dim_line(&format!("    {}", name), uc));
        }
    } else {
        v.push(kv("  Roles", "0", uc, C::Purple));
    }

    if !ans.playbook_paths.is_empty() {
        v.push(String::new());
        v.push(hdr(&format!("  Playbooks ({})", ans.playbook_count), uc, C::Purple));
        for pb in &ans.playbook_paths {
            v.push(dim_line(&format!("    {}", pb), uc));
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

    v.push(kv("  TF Files", &tf.tf_file_count.to_string(), uc, C::Purple));

    if !tf.providers.is_empty() {
        v.push(String::new());
        v.push(hdr(&format!("  Providers ({})", tf.providers.len()), uc, C::Purple));
        for p in &tf.providers {
            v.push(dim_line(&format!("    {}", p), uc));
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

    if !container.base_images.is_empty() {
        v.push(kv("  Dockerfiles", &container.base_images.len().to_string(), uc, C::Cyan));
        v.push(String::new());
        v.push(hdr("  Base Images", uc, C::Cyan));
        let mut uniq: Vec<&String> = container.base_images.iter().collect();
        uniq.sort();
        uniq.dedup();
        for img in &uniq {
            v.push(dim_line(&format!("    {}", img), uc));
        }
    }

    v.push(kv("  Compose", if container.has_compose { "detected" } else { "not found" }, uc, C::Cyan));
    if container.has_compose && container.total_image_count > 0 {
        v.push(kv("  Compose Images", &container.total_image_count.to_string(), uc, C::Cyan));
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

    for wf in &cicd.workflows {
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

    let has_codeql    = cicd.workflows.iter().any(|w| w.has_codeql);
    let has_secrets   = cicd.workflows.iter().any(|w| w.has_secret_scanning);

    v.push(String::new());
    v.push(kv("  CodeQL",          if has_codeql  { "enabled" } else { "not detected" }, uc, C::Cyan));
    v.push(kv("  Secret Scanning", if has_secrets { "enabled" } else { "not detected" }, uc, C::Cyan));

    v
}
