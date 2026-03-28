pub mod client;
pub mod manifest;

use serde::Serialize;

#[derive(Debug, Default, Serialize)]
pub struct K8sInfo {
    pub context: Option<String>,
    pub cluster_url: Option<String>,
    pub node_statuses: Vec<NodeStatus>,
    pub crashloop_pods: Vec<String>,
    pub pending_pods: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct NodeStatus {
    pub name: String,
    pub ready: bool,
}

pub use client::collect;
pub use manifest::{collect as collect_manifests, K8sManifestInfo};
