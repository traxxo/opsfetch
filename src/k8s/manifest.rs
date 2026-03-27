use ignore::WalkBuilder;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

#[derive(Debug, Default, Serialize)]
pub struct K8sManifestInfo {
    /// Counts of each standard k8s resource kind found (e.g. Deployment → 5)
    pub resource_counts: BTreeMap<String, usize>,
    /// Distinct namespaces referenced in metadata.namespace
    pub namespaces: BTreeSet<String>,
    /// CRDs / non-standard resource kinds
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

/// Well-known core + apps + batch k8s kinds. Anything else with a group apiVersion is a CRD.
const KNOWN_KINDS: &[&str] = &[
    "Pod",
    "Deployment",
    "StatefulSet",
    "DaemonSet",
    "ReplicaSet",
    "Job",
    "CronJob",
    "Service",
    "Ingress",
    "ConfigMap",
    "Secret",
    "PersistentVolumeClaim",
    "PersistentVolume",
    "ServiceAccount",
    "Role",
    "RoleBinding",
    "ClusterRole",
    "ClusterRoleBinding",
    "Namespace",
    "NetworkPolicy",
    "HorizontalPodAutoscaler",
    "PodDisruptionBudget",
    "LimitRange",
    "ResourceQuota",
    "Endpoints",
    "EndpointSlice",
];

/// Known core apiVersion prefixes that do NOT indicate a CRD.
fn is_builtin_api(api_version: &str) -> bool {
    let v = api_version.trim_matches('"');
    v == "v1"
        || v.starts_with("apps/")
        || v.starts_with("batch/")
        || v.starts_with("networking.k8s.io/")
        || v.starts_with("rbac.authorization.k8s.io/")
        || v.starts_with("policy/")
        || v.starts_with("autoscaling/")
        || v.starts_with("storage.k8s.io/")
        || v.starts_with("coordination.k8s.io/")
        || v.starts_with("discovery.k8s.io/")
        || v.starts_with("admissionregistration.k8s.io/")
        || v.starts_with("apiextensions.k8s.io/")
        || v.starts_with("certificates.k8s.io/")
        || v.starts_with("scheduling.k8s.io/")
        || v.starts_with("node.k8s.io/")
        || v.starts_with("events.k8s.io/")
        || v.starts_with("flowcontrol.apiserver.k8s.io/")
}

pub fn collect(root: &Path) -> K8sManifestInfo {
    let mut info = K8sManifestInfo::default();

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

        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        if ext != "yaml" && ext != "yml" {
            continue;
        }

        // Skip Helm Chart.yaml — not a k8s manifest
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if name == "Chart.yaml" || name == "Chart.yml" {
                continue;
            }
        }

        let Ok(content) = std::fs::read_to_string(path) else {
            continue;
        };

        for segment in content.split("\n---") {
            scan_manifest_segment(segment, &mut info);
        }
    }

    info
}

fn scan_manifest_segment(segment: &str, info: &mut K8sManifestInfo) {
    let mut api_version = String::new();
    let mut kind = String::new();
    let mut namespace = String::new();
    let mut in_containers = false;
    let mut in_resources = false;
    let mut in_requests = false;
    let mut in_pvc_resources = false;
    let mut in_pvc_requests = false;
    let mut is_pvc = false;

    for line in segment.lines() {
        let trimmed = line.trim_start();

        // Top-level fields
        if let Some(rest) = trimmed.strip_prefix("apiVersion:") {
            api_version = rest.trim().trim_matches('"').to_string();
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("kind:") {
            kind = rest.trim().trim_matches('"').to_string();
            if kind == "PersistentVolumeClaim" {
                is_pvc = true;
            }
            continue;
        }

        // Namespace from metadata
        if let Some(rest) = trimmed.strip_prefix("namespace:") {
            if !api_version.is_empty() {
                let ns = rest.trim().trim_matches('"');
                if !ns.is_empty() {
                    namespace = ns.to_string();
                }
            }
            continue;
        }

        // Detect container image lines
        if trimmed.starts_with("containers:") || trimmed.starts_with("initContainers:") {
            in_containers = true;
            in_resources = false;
            in_requests = false;
            continue;
        }

        if in_containers && trimmed.starts_with("- image:") {
            let img = trimmed["- image:".len()..].trim().trim_matches('"');
            if !img.is_empty() {
                info.images.insert(img.to_string());
            }
            continue;
        }
        if in_containers && trimmed.starts_with("image:") && !trimmed.starts_with("imagePull") {
            let img = trimmed["image:".len()..].trim().trim_matches('"');
            if !img.is_empty() {
                info.images.insert(img.to_string());
            }
            continue;
        }

        // Resource requests (in container specs)
        if trimmed == "resources:" {
            in_resources = true;
            in_requests = false;
            continue;
        }
        if in_resources && trimmed == "requests:" {
            in_requests = true;
            continue;
        }
        if in_resources && trimmed == "limits:" {
            in_requests = false;
            continue;
        }
        // Exit resources block on less-indented line
        if in_resources && !trimmed.is_empty() && !line.starts_with(' ') && !line.starts_with('\t') {
            in_resources = false;
            in_requests = false;
        }

        if in_requests {
            if let Some(rest) = trimmed.strip_prefix("cpu:") {
                let val = rest.trim().trim_matches('"');
                info.total_cpu_millicores += parse_cpu_millis(val);
            } else if let Some(rest) = trimmed.strip_prefix("memory:") {
                let val = rest.trim().trim_matches('"');
                info.total_memory_mib += parse_memory_mib(val);
            }
        }

        // PVC storage requests
        if is_pvc && trimmed == "resources:" {
            in_pvc_resources = true;
            in_pvc_requests = false;
            continue;
        }
        if in_pvc_resources && trimmed == "requests:" {
            in_pvc_requests = true;
            continue;
        }
        if in_pvc_requests && trimmed.starts_with("storage:") {
            let val = trimmed["storage:".len()..].trim().trim_matches('"');
            info.total_pvc_mib += parse_memory_mib(val);
        }
    }

    if kind.is_empty() {
        return;
    }

    // Only count things that look like k8s resources (have apiVersion)
    if api_version.is_empty() {
        return;
    }

    *info.resource_counts.entry(kind.clone()).or_insert(0) += 1;

    if !namespace.is_empty() {
        info.namespaces.insert(namespace);
    }

    if kind == "PersistentVolumeClaim" {
        info.pvc_count += 1;
    }

    // Determine if this is a CRD
    if !KNOWN_KINDS.contains(&kind.as_str()) && !is_builtin_api(&api_version) {
        info.crds.insert(kind);
    }
}

/// Parse CPU value like "500m", "1", "2.5" into millicores
fn parse_cpu_millis(s: &str) -> u64 {
    let s = s.trim();
    if let Some(stripped) = s.strip_suffix('m') {
        stripped.parse::<u64>().unwrap_or(0)
    } else if let Ok(cores) = s.parse::<f64>() {
        (cores * 1000.0) as u64
    } else {
        0
    }
}

/// Parse memory value like "128Mi", "1Gi", "256M", "1G", "1024" into MiB
fn parse_memory_mib(s: &str) -> u64 {
    let s = s.trim();
    if let Some(stripped) = s.strip_suffix("Gi") {
        stripped.parse::<f64>().map(|v| (v * 1024.0) as u64).unwrap_or(0)
    } else if let Some(stripped) = s.strip_suffix("Mi") {
        stripped.parse::<u64>().unwrap_or(0)
    } else if let Some(stripped) = s.strip_suffix("Ki") {
        stripped.parse::<f64>().map(|v| (v / 1024.0) as u64).unwrap_or(0)
    } else if let Some(stripped) = s.strip_suffix("Ti") {
        stripped.parse::<f64>().map(|v| (v * 1024.0 * 1024.0) as u64).unwrap_or(0)
    } else if let Some(stripped) = s.strip_suffix('G') {
        stripped.parse::<f64>().map(|v| (v * 1000.0 * 1_000_000.0 / 1_048_576.0) as u64).unwrap_or(0)
    } else if let Some(stripped) = s.strip_suffix('M') {
        stripped.parse::<f64>().map(|v| (v * 1_000_000.0 / 1_048_576.0) as u64).unwrap_or(0)
    } else if let Some(stripped) = s.strip_suffix('T') {
        stripped.parse::<f64>().map(|v| (v * 1e12 / 1_048_576.0) as u64).unwrap_or(0)
    } else if let Ok(bytes) = s.parse::<u64>() {
        bytes / (1024 * 1024)
    } else {
        0
    }
}
