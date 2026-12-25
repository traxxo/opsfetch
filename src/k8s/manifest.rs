use crate::manifest::{resources, scalar, Resource};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use yaml_rust2::Yaml;

#[derive(Debug, Default, Serialize)]
pub struct K8sManifestInfo {
    /// Counts of each resource kind found (e.g. Deployment → 5)
    pub resource_counts: BTreeMap<String, usize>,
    /// Distinct namespaces the manifests create or use
    pub namespaces: BTreeSet<String>,
    /// Kinds that are not built into Kubernetes
    pub crds: BTreeSet<String>,
    /// Unique container images referenced in pod specs
    pub images: BTreeSet<String>,
    /// Sum of all requests.cpu in milli-cores (e.g. 4500 = 4500m)
    pub total_cpu_millicores: u64,
    /// Sum of all requests.memory in MiB
    pub total_memory_mib: u64,
    /// Total PVC storage requested in MiB
    pub total_pvc_mib: u64,
    /// Number of PVCs found
    pub pvc_count: usize,
}

/// API groups that are part of Kubernetes itself. Anything else is a custom resource.
const BUILTIN_GROUPS: &[&str] = &[
    "",
    "apps",
    "batch",
    "autoscaling",
    "policy",
    "extensions",
    "admissionregistration.k8s.io",
    "apiextensions.k8s.io",
    "apiregistration.k8s.io",
    "authentication.k8s.io",
    "authorization.k8s.io",
    "certificates.k8s.io",
    "coordination.k8s.io",
    "discovery.k8s.io",
    "events.k8s.io",
    "flowcontrol.apiserver.k8s.io",
    "networking.k8s.io",
    "node.k8s.io",
    "rbac.authorization.k8s.io",
    "resource.k8s.io",
    "scheduling.k8s.io",
    "storage.k8s.io",
];

/// Files for the kustomize tool. They look like resources but never reach the cluster.
const KUSTOMIZE_GROUP: &str = "kustomize.config.k8s.io";

const MIB: f64 = 1024.0 * 1024.0;

pub fn collect(root: &Path) -> K8sManifestInfo {
    let mut info  = K8sManifestInfo::default();
    let mut bytes = Bytes::default();

    for file in crate::walk::files(root).filter(|f| f.is_yaml() && !f.is_helm_chart()) {
        let Some(content) = file.read() else { continue };
        for resource in resources(&content) {
            add_resource(&resource, &mut info, &mut bytes);
        }
    }

    info.total_memory_mib = (bytes.memory / MIB).round() as u64;
    info.total_pvc_mib    = (bytes.storage / MIB).round() as u64;
    info
}

/// Sums in bytes, so that small values are not rounded away one by one.
#[derive(Default)]
struct Bytes {
    memory:  f64,
    storage: f64,
}

fn add_resource(resource: &Resource, info: &mut K8sManifestInfo, bytes: &mut Bytes) {
    let body = &resource.body;

    if resource.group() == KUSTOMIZE_GROUP {
        info.namespaces.extend(body["namespace"].as_str().map(String::from));
        return;
    }

    *info.resource_counts.entry(resource.kind.clone()).or_insert(0) += 1;
    info.namespaces.extend(body["metadata"]["namespace"].as_str().map(String::from));

    if !BUILTIN_GROUPS.contains(&resource.group()) {
        info.crds.insert(resource.kind.clone());
    } else if resource.kind == "Namespace" {
        info.namespaces.extend(body["metadata"]["name"].as_str().map(String::from));
    } else if resource.kind == "PersistentVolumeClaim" {
        info.pvc_count += 1;
        bytes.storage += quantity(&body["spec"]["resources"]["requests"]["storage"]);
    }

    add_containers(body, info, bytes);
}

/// Find the containers of a pod spec, wherever the resource keeps it.
fn add_containers(yaml: &Yaml, info: &mut K8sManifestInfo, bytes: &mut Bytes) {
    match yaml {
        Yaml::Array(items) => items.iter().for_each(|item| add_containers(item, info, bytes)),
        Yaml::Hash(fields) => {
            for (key, value) in fields {
                let is_init = key.as_str() == Some("initContainers");
                let containers = match value.as_vec() {
                    Some(list) if is_init || key.as_str() == Some("containers") => list,
                    _ => {
                        add_containers(value, info, bytes);
                        continue;
                    }
                };
                for container in containers {
                    info.images.extend(container["image"].as_str().filter(|i| !i.is_empty()).map(String::from));
                    // Init containers are done before the others start, so they do not add up
                    if !is_init {
                        let requests = &container["resources"]["requests"];
                        info.total_cpu_millicores += (quantity(&requests["cpu"]) * 1000.0).round() as u64;
                        bytes.memory += quantity(&requests["memory"]);
                    }
                }
            }
        }
        _ => {}
    }
}

/// A Kubernetes quantity such as `500m`, `1.5`, `128Mi` or `1G` as a plain number.
fn quantity(yaml: &Yaml) -> f64 {
    scalar(yaml).map_or(0.0, |s| parse_quantity(&s))
}

fn parse_quantity(s: &str) -> f64 {
    const UNITS: &[(&str, f64)] = &[
        ("Ki", 1024.0),
        ("Mi", MIB),
        ("Gi", 1024.0 * MIB),
        ("Ti", 1024.0 * 1024.0 * MIB),
        ("Pi", 1024.0 * 1024.0 * 1024.0 * MIB),
        ("m", 1e-3),
        ("k", 1e3),
        ("M", 1e6),
        ("G", 1e9),
        ("T", 1e12),
        ("P", 1e15),
    ];
    let s = s.trim();
    let (number, factor) = UNITS.iter()
        .find_map(|(unit, factor)| Some((s.strip_suffix(unit)?, *factor)))
        .unwrap_or((s, 1.0));
    number.parse::<f64>().ok().filter(|n| n.is_finite() && *n >= 0.0).map_or(0.0, |n| n * factor)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quantities() {
        assert_eq!(parse_quantity("500m"), 0.5);
        assert_eq!(parse_quantity("2"), 2.0);
        assert_eq!(parse_quantity("1.5Gi"), 1536.0 * MIB);
        assert_eq!(parse_quantity("1G"), 1e9);
        assert_eq!(parse_quantity("{{ x }}"), 0.0);
    }

    #[test]
    fn embedded_manifests_do_not_count() {
        let mut info = K8sManifestInfo::default();
        let yaml = "apiVersion: v1\nkind: ConfigMap\ndata:\n  pod.yaml: |\n    apiVersion: v1\n    kind: Pod\n    spec:\n      containers:\n        - image: hidden\n";
        for r in resources(yaml) { add_resource(&r, &mut info, &mut Bytes::default()); }
        assert_eq!(info.resource_counts.keys().collect::<Vec<_>>(), ["ConfigMap"]);
        assert!(info.images.is_empty());
    }
}
