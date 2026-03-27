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
        FocusedResult::GitOps(info)        => build_flux_detail(info, uc),
        FocusedResult::GithubActions(info) => build_github_actions_detail(info, uc),
        FocusedResult::Terraform(_)        => vec![String::from("Terraform")],
        FocusedResult::Docker(_)           => vec![String::from("Docker")],
        FocusedResult::Git(_)              => vec![String::from("Git")],
    }
}

// ── Kubernetes ────────────────────────────────────────────────────────────────

fn build_k8s_detail(k8s: &Option<crate::k8s::K8sInfo>, uc: bool) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    v.push(hdr("Kubernetes", uc, C::Blue));

    let Some(k8s) = k8s else {
        v.push(dim_line("  No cluster connection", uc));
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
        v.push(dim_line("  No Ansible found", uc));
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

// ── Flux ──────────────────────────────────────────────────────────────────────

fn build_flux_detail(gitops: &crate::gitops::GitOpsInfo, uc: bool) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    v.push(hdr("Flux CD", uc, C::Purple));

    let Some(flux) = &gitops.flux else {
        v.push(dim_line("  No Flux resources found", uc));
        return v;
    };

    v.push(kv("  Kustomizations",  &flux.kustomizations.to_string(),  uc, C::Purple));
    v.push(kv("  Helm Releases",   &flux.helm_releases.to_string(),   uc, C::Purple));
    v.push(kv("  Git Repositories",&flux.git_repositories.to_string(),uc, C::Purple));
    v.push(kv("  Helm Repositories",&flux.helm_repositories.to_string(),uc, C::Purple));
    v.push(kv("  OCI Repositories",&flux.oci_repositories.to_string(),uc, C::Purple));

    let total_sources = flux.git_repositories + flux.helm_repositories + flux.oci_repositories;
    v.push(String::new());
    v.push(kv("  Total Sources", &total_sources.to_string(), uc, C::Purple));

    if let Some(argo) = &gitops.argocd {
        v.push(String::new());
        v.push(hdr("ArgoCD", uc, C::Purple));
        v.push(kv("  Applications",   &argo.applications.to_string(),    uc, C::Purple));
        v.push(kv("  ApplicationSets",&argo.application_sets.to_string(),uc, C::Purple));
        if argo.applications > 0 {
            let s = format!("{} / {}", argo.auto_sync_count, argo.applications);
            v.push(kv("  Auto-Sync", &s, uc, C::Purple));
        }
    }

    v
}

// ── GitHub Actions ────────────────────────────────────────────────────────────

fn build_github_actions_detail(cicd: &crate::cicd::CicdInfo, uc: bool) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    v.push(hdr("GitHub Actions", uc, C::Cyan));

    if cicd.workflows.is_empty() {
        v.push(dim_line("  No workflows found", uc));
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
