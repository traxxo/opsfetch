use super::{K8sInfo, NodeStatus};
use anyhow::Result;
use k8s_openapi::api::core::v1::{Node, Pod};
use kube::{Api, Client, Config};

pub async fn collect() -> Result<K8sInfo> {
    // Load kubeconfig — context name and cluster URL come from here
    let kube_config = kube::config::Kubeconfig::read()?;
    let context = kube_config.current_context.clone();
    let cluster_url = extract_cluster_url(&kube_config, context.as_deref());

    // Build client from default kubeconfig
    let config = Config::infer().await?;
    let client = Client::try_from(config)?;

    // Nodes
    let nodes_api: Api<Node> = Api::all(client.clone());
    let node_list = nodes_api.list(&Default::default()).await?;
    let node_statuses: Vec<NodeStatus> = node_list
        .items
        .iter()
        .map(|n| {
            let name = n
                .metadata
                .name
                .clone()
                .unwrap_or_else(|| "unknown".to_string());
            let ready = is_node_ready(n);
            NodeStatus { name, ready }
        })
        .collect();

    // Pods — catch RBAC errors gracefully
    let (crashloop_pods, pending_pods) = match fetch_problem_pods(&client).await {
        Ok(pair) => pair,
        Err(e) => {
            eprintln!("opsfetch: k8s pod listing error (RBAC?): {}", e);
            (vec![], vec![])
        }
    };

    Ok(K8sInfo {
        context,
        cluster_url,
        node_statuses,
        crashloop_pods,
        pending_pods,
    })
}

fn extract_cluster_url(
    kubeconfig: &kube::config::Kubeconfig,
    context_name: Option<&str>,
) -> Option<String> {
    let ctx_name = context_name?;
    // Find the named context
    let context = kubeconfig
        .contexts
        .iter()
        .find(|c| c.name == ctx_name)?;
    let cluster_name = context.context.as_ref()?.cluster.as_str();

    // Find the matching cluster
    kubeconfig
        .clusters
        .iter()
        .find(|c| c.name == cluster_name)
        .and_then(|c| c.cluster.as_ref())
        .and_then(|c| c.server.clone())
}

fn is_node_ready(node: &Node) -> bool {
    use k8s_openapi::api::core::v1::NodeCondition;
    node.status
        .as_ref()
        .and_then(|s| s.conditions.as_ref())
        .and_then(|conds: &Vec<NodeCondition>| {
            conds
                .iter()
                .find(|c| c.type_ == "Ready")
                .map(|c| c.status == "True")
        })
        .unwrap_or(false)
}

async fn fetch_problem_pods(client: &Client) -> Result<(Vec<String>, Vec<String>)> {
    let pods_api: Api<Pod> = Api::all(client.clone());
    let pod_list = pods_api.list(&Default::default()).await?;

    let mut crashloop = Vec::new();
    let mut pending = Vec::new();

    for pod in &pod_list.items {
        let name = pod
            .metadata
            .name
            .clone()
            .unwrap_or_else(|| "unknown".to_string());
        let namespace = pod
            .metadata
            .namespace
            .as_deref()
            .unwrap_or("default")
            .to_string();
        let full_name = format!("{}/{}", namespace, name);

        if let Some(status) = &pod.status {
            // Pending phase
            if status.phase.as_deref() == Some("Pending") {
                pending.push(full_name.clone());
            }

            // CrashLoopBackOff in container statuses
            let container_statuses = status.container_statuses.as_deref().unwrap_or(&[]);
            for cs in container_statuses {
                if let Some(waiting) = cs.state.as_ref().and_then(|s| s.waiting.as_ref()) {
                    if waiting.reason.as_deref() == Some("CrashLoopBackOff") {
                        crashloop.push(full_name.clone());
                        break;
                    }
                }
            }
        }
    }

    Ok((crashloop, pending))
}
