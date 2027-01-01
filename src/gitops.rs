use crate::manifest::{resources, scalar, Resource};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use yaml_rust2::Yaml;

#[derive(Debug, Default, Serialize)]
pub struct GitOpsInfo {
    pub flux: Option<FluxInfo>,
    pub argocd: Option<ArgoCdInfo>,
    pub helm_charts: Vec<HelmChartInfo>,
    /// What Flux or ArgoCD installs: Helm releases and applications
    pub releases: Vec<Release>,
    /// Deployments and the like that stand in the repository themselves
    pub workloads: Vec<Workload>,
    /// Host names of ingresses and routes
    pub hosts: BTreeSet<String>,
    /// How secrets are kept: name of the tool and number of secrets
    pub secrets: BTreeMap<&'static str, usize>,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Release {
    pub name: String,
    pub chart: Option<String>,
    pub version: Option<String>,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Workload {
    pub name: String,
    /// Tag of the first image
    pub version: String,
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
    // Versions of charts that are kept apart from the release that uses them
    let mut oci_versions: BTreeMap<String, String> = BTreeMap::new();

    for file in crate::walk::files(root).filter(|f| f.is_yaml()) {
        let Some(content) = file.read() else { continue };
        if file.is_helm_chart() {
            info.helm_charts.extend(parse_helm_chart(&content));
            continue;
        }
        if content.lines().any(|line| line.trim_end() == "sops:") {
            *info.secrets.entry("SOPS").or_insert(0) += 1;
        }
        for resource in resources(&content) {
            add_resource(&resource, &mut info);
            add_details(&resource, &mut info);
            if resource.kind == "OCIRepository" {
                let reference = &resource.body["spec"]["ref"];
                let version   = scalar(&reference["tag"]).or_else(|| scalar(&reference["semver"]));
                oci_versions.extend(name_of(&resource.body).zip(version));
            }
        }
    }

    for release in info.releases.iter_mut().filter(|r| r.version.is_none()) {
        release.version = release.chart.as_ref().and_then(|chart| oci_versions.get(chart)).cloned();
    }
    info.releases.sort_by(|a, b| a.name.cmp(&b.name));
    info.workloads.sort_by(|a, b| a.name.cmp(&b.name));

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

fn name_of(body: &Yaml) -> Option<String> {
    body["metadata"]["name"].as_str().map(str::to_string)
}

/// Collect releases, workloads, host names and ways to keep secrets.
fn add_details(resource: &Resource, info: &mut GitOpsInfo) {
    let body = &resource.body;
    let spec = &body["spec"];
    let text = |yaml: &Yaml| yaml.as_str().map(str::to_string);

    match (resource.group(), resource.kind.as_str()) {
        ("helm.toolkit.fluxcd.io", "HelmRelease") => {
            let chart = &spec["chart"]["spec"];
            info.releases.extend(name_of(body).map(|name| Release {
                name,
                chart:   text(&chart["chart"]).or_else(|| text(&spec["chartRef"]["name"])),
                version: scalar(&chart["version"]),
            }));
        }
        ("argoproj.io", "Application") => {
            let source = if spec["source"].is_badvalue() { &spec["sources"][0] } else { &spec["source"] };
            info.releases.extend(name_of(body).map(|name| Release {
                name,
                chart:   text(&source["chart"]).or_else(|| text(&source["path"])),
                version: scalar(&source["targetRevision"]),
            }));
        }
        ("apps", "Deployment" | "StatefulSet" | "DaemonSet") => {
            let image = spec["template"]["spec"]["containers"][0]["image"].as_str();
            info.workloads.extend(name_of(body).zip(image).map(|(name, image)| Workload { name, version: image_version(image) }));
        }
        ("networking.k8s.io", "Ingress") => {
            let rules = spec["rules"].as_vec().into_iter().flatten();
            info.hosts.extend(rules.filter_map(|rule| text(&rule["host"])));
        }
        ("gateway.networking.k8s.io", "HTTPRoute" | "GRPCRoute" | "TLSRoute") => {
            info.hosts.extend(spec["hostnames"].as_vec().into_iter().flatten().filter_map(text));
        }
        ("traefik.io" | "traefik.containo.us", "IngressRoute") => {
            let routes = spec["routes"].as_vec().into_iter().flatten();
            info.hosts.extend(routes.filter_map(|r| r["match"].as_str()).flat_map(hosts_in_rule));
        }
        _ => {}
    }

    let tool = match resource.kind.as_str() {
        "SealedSecret"                                                      => "Sealed Secrets",
        "ExternalSecret" | "ClusterExternalSecret"                          => "External Secrets",
        "VaultStaticSecret" | "VaultDynamicSecret" | "VaultPKISecret"       => "Vault",
        "OnePasswordItem"                                                   => "1Password",
        _ => return,
    };
    *info.secrets.entry(tool).or_insert(0) += 1;
}

/// `ghcr.io/team/app:1.2@sha256:…` → `1.2`
fn image_version(image: &str) -> String {
    let (name, digest) = image.split_once('@').map_or((image, None), |(name, digest)| (name, Some(digest)));
    // A colon before the last slash belongs to the port of the registry
    let tag = name.rsplit('/').next().and_then(|last| last.split_once(':')).map(|(_, tag)| tag);
    match (tag, digest) {
        (Some(tag), _)       => tag.to_string(),
        (None, Some(digest)) => digest.chars().take(19).collect(),
        (None, None)         => "latest".to_string(),
    }
}

/// The names in a Traefik rule: ``Host(`a.org`) || Host(`b.org`)``
fn hosts_in_rule(rule: &str) -> Vec<String> {
    rule.split("Host(").skip(1)
        .filter_map(|part| part.split(')').next())
        .flat_map(|names| names.split(','))
        .map(|name| name.trim().trim_matches(['`', '"', '\'']).to_string())
        .filter(|name| !name.is_empty())
        .collect()
}

fn parse_helm_chart(content: &str) -> Option<HelmChartInfo> {
    let docs    = yaml_rust2::YamlLoader::load_from_str(content).ok()?;
    let doc     = docs.first()?;
    let name    = doc["name"].as_str()?.to_string();
    let version = scalar(&doc["version"])?;
    Some(HelmChartInfo { name, version })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_versions() {
        assert_eq!(image_version("ghcr.io/team/app:1.2@sha256:0123456789abcdef"), "1.2");
        assert_eq!(image_version("localhost:5000/app"), "latest");
        assert_eq!(image_version("app@sha256:0123456789abcdef"), "sha256:0123456789ab");
    }

    #[test]
    fn traefik_rules() {
        assert_eq!(hosts_in_rule("Host(`a.org`, `b.org`) && PathPrefix(`/x`) || Host(`c.org`)"), ["a.org", "b.org", "c.org"]);
        assert!(hosts_in_rule("PathPrefix(`/`)").is_empty());
    }
}
