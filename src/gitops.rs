use crate::manifest::{resources, scalar, Resource};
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
    let mut info = GitOpsInfo::default();

    for file in crate::walk::files(root).filter(|f| f.is_yaml()) {
        let Some(content) = file.read() else { continue };
        if file.is_helm_chart() {
            info.helm_charts.extend(parse_helm_chart(&content));
            continue;
        }
        for resource in resources(&content) {
            add_resource(&resource, &mut info);
        }
    }

    info
}

/// Count a resource if it belongs to Flux or ArgoCD.
fn add_resource(resource: &Resource, info: &mut GitOpsInfo) {
    let kind = resource.kind.as_str();

    if resource.group().ends_with("toolkit.fluxcd.io") {
        let flux = info.flux.get_or_insert_with(FluxInfo::default);
        match kind {
            "Kustomization"  => flux.kustomizations += 1,
            "HelmRelease"    => flux.helm_releases += 1,
            "HelmRepository" => flux.helm_repositories += 1,
            "GitRepository"  => flux.git_repositories += 1,
            "OCIRepository"  => flux.oci_repositories += 1,
            _ => {}
        }
    }

    // argoproj.io is also the group of Argo Workflows and Rollouts
    if resource.group() == "argoproj.io" && matches!(kind, "Application" | "ApplicationSet" | "AppProject") {
        let argocd = info.argocd.get_or_insert_with(ArgoCdInfo::default);
        match kind {
            "Application" => {
                argocd.applications += 1;
                let automated = &resource.body["spec"]["syncPolicy"]["automated"];
                if !automated.is_badvalue() && automated["enabled"].as_bool() != Some(false) {
                    argocd.auto_sync_count += 1;
                }
            }
            "ApplicationSet" => argocd.application_sets += 1,
            _ => {}
        }
    }
}

fn parse_helm_chart(content: &str) -> Option<HelmChartInfo> {
    let docs    = yaml_rust2::YamlLoader::load_from_str(content).ok()?;
    let doc     = docs.first()?;
    let name    = doc["name"].as_str()?.to_string();
    let version = scalar(&doc["version"])?;
    Some(HelmChartInfo { name, version })
}
