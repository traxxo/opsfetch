use ignore::WalkBuilder;
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Default, Serialize)]
pub struct GitOpsInfo {
    pub flux: Option<FluxInfo>,
    pub argocd: Option<ArgoCdInfo>,
    pub helm_charts: Vec<HelmChartInfo>,
}

#[derive(Debug, Default, Serialize)]
pub struct FluxInfo {
    pub kustomizations: usize,
    pub helm_releases: usize,
    pub helm_repositories: usize,
    pub git_repositories: usize,
    pub oci_repositories: usize,
}

impl FluxInfo {
    #[allow(dead_code)]
    pub fn total_sources(&self) -> usize {
        self.helm_repositories + self.git_repositories + self.oci_repositories
    }
}

#[derive(Debug, Default, Serialize)]
pub struct ArgoCdInfo {
    pub applications: usize,
    pub application_sets: usize,
    pub auto_sync_count: usize,
}

#[derive(Debug, Serialize)]
pub struct HelmChartInfo {
    pub name: String,
    pub version: String,
}

pub fn collect(root: &Path) -> GitOpsInfo {
    let mut flux = FluxInfo::default();
    let mut has_flux = false;
    let mut argocd = ArgoCdInfo::default();
    let mut has_argocd = false;
    let mut helm_charts: Vec<HelmChartInfo> = Vec::new();

    let walker = WalkBuilder::new(root)
        .hidden(false)
        .git_ignore(true)
        .follow_links(false)
        .build();

    for entry in walker.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }

        let file_name = match path.file_name().and_then(|n| n.to_str()) {
            Some(n) => n,
            None => continue,
        };

        // Helm Chart.yaml — parse name + version
        if file_name == "Chart.yaml" || file_name == "Chart.yml" {
            if let Some(chart) = parse_helm_chart(path) {
                helm_charts.push(chart);
            }
            continue;
        }

        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        if ext != "yaml" && ext != "yml" {
            continue;
        }

        let Ok(content) = std::fs::read_to_string(path) else { continue };

        // A single file may contain multiple YAML docs separated by ---
        for segment in content.split("\n---") {
            scan_segment(segment, &mut flux, &mut has_flux, &mut argocd, &mut has_argocd);
        }
    }

    GitOpsInfo {
        flux: if has_flux { Some(flux) } else { None },
        argocd: if has_argocd { Some(argocd) } else { None },
        helm_charts,
    }
}

/// Scan a single YAML document segment for GitOps resource types.
fn scan_segment(
    segment: &str,
    flux: &mut FluxInfo,
    has_flux: &mut bool,
    argocd: &mut ArgoCdInfo,
    has_argocd: &mut bool,
) {
    let mut api_version = "";
    let mut kind = "";
    let mut has_automated = false;

    for line in segment.lines() {
        let t = line.trim_start();
        if let Some(rest) = t.strip_prefix("apiVersion:") {
            api_version = rest.trim();
        } else if let Some(rest) = t.strip_prefix("kind:") {
            kind = rest.trim();
        } else if t.starts_with("automated:") {
            has_automated = true;
        }
        // Stop early once we have both — rest of doc is spec content
        if !api_version.is_empty() && !kind.is_empty() {
            // keep scanning for `automated:` but we already have what we need for type detection
        }
    }

    if api_version.is_empty() || kind.is_empty() {
        return;
    }

    // ── Flux resources ─────────────────────────────────────────────────────
    if api_version.contains("toolkit.fluxcd.io") {
        *has_flux = true;
        match kind {
            "Kustomization"   => flux.kustomizations += 1,
            "HelmRelease"     => flux.helm_releases += 1,
            "HelmRepository"  => flux.helm_repositories += 1,
            "GitRepository"   => flux.git_repositories += 1,
            "OCIRepository"   => flux.oci_repositories += 1,
            _ => {}
        }
        return;
    }

    // ── ArgoCD resources ────────────────────────────────────────────────────
    if api_version.contains("argoproj.io") {
        *has_argocd = true;
        match kind {
            "Application" => {
                argocd.applications += 1;
                if has_automated {
                    argocd.auto_sync_count += 1;
                }
            }
            "ApplicationSet" => argocd.application_sets += 1,
            _ => {}
        }
    }
}

fn parse_helm_chart(path: &Path) -> Option<HelmChartInfo> {
    use yaml_rust2::YamlLoader;
    let content = std::fs::read_to_string(path).ok()?;
    let docs = YamlLoader::load_from_str(&content).ok()?;
    let doc = docs.first()?;
    let name    = doc["name"].as_str()?.to_string();
    let version = doc["version"].as_str()?.to_string();
    Some(HelmChartInfo { name, version })
}
