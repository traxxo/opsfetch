//! Runs the real program on the invented repository in tests/fixtures/homelab.

use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/homelab");

fn opsfetch(path: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_opsfetch"))
        .arg("--path").arg(path)
        .args(args)
        // Keep the user's own settings and cluster out of the tests
        .env("XDG_CONFIG_HOME", "/nonexistent")
        .env("KUBECONFIG", "/nonexistent")
        .output()
        .unwrap()
}

fn text(args: &[&str]) -> String {
    let out = opsfetch(Path::new(FIXTURE), args);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap()
}

fn json(args: &[&str]) -> Value {
    serde_json::from_str(&text(&[args, &["--json"]].concat())).unwrap()
}

/// An empty folder of its own for one test.
fn temp_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn kubernetes() {
    let data = &json(&["k8s"])["data"];
    assert_eq!(data["resource_counts"], json!({
        "Application": 2, "Certificate": 1, "ConfigMap": 1, "Deployment": 1, "GitRepository": 1,
        "HelmRelease": 1, "HelmRepository": 1, "HorizontalPodAutoscaler": 1, "Ingress": 1,
        "Kustomization": 2, "Namespace": 1, "PersistentVolumeClaim": 2, "Service": 1, "StatefulSet": 1,
    }));
    assert_eq!(data["namespaces"], json!(["argocd", "flux-system", "monitoring", "photos", "wiki"]));
    assert_eq!(data["crds"], json!([
        "Application", "Certificate", "GitRepository", "HelmRelease", "HelmRepository", "Kustomization",
    ]));
    assert_eq!(data["images"].as_array().unwrap().len(), 4);
    assert_eq!(data["total_cpu_millicores"], 2000);
    assert_eq!(data["total_memory_mib"], 3840);
    assert_eq!(data["pvc_count"], 2);
    assert_eq!(data["total_pvc_mib"], 510 * 1024);
}

#[test]
fn gitops() {
    let data = &json(&["flux"])["data"];
    assert_eq!(data["flux"], json!({
        "kustomizations": 2, "helm_releases": 1, "helm_repositories": 1,
        "git_repositories": 1, "oci_repositories": 0,
    }));
    assert_eq!(data["argocd"], json!({ "applications": 2, "application_sets": 0, "auto_sync_count": 1 }));
    assert_eq!(data["helm_charts"], json!([{ "name": "dashboard", "version": "0.3.1" }]));
}

#[test]
fn terraform() {
    assert_eq!(json(&["tf"])["data"], json!({
        "tf_file_count": 2, "module_count": 2, "providers": ["cloudflare", "hcloud", "random"],
    }));
}

#[test]
fn ansible() {
    assert_eq!(json(&["ansible"])["data"], json!({
        "role_count": 2, "role_names": ["backup", "base"], "task_file_count": 2, "has_cfg": true,
        "playbook_count": 2, "playbook_paths": ["ansible/playbooks/setup.yml", "ansible/site.yml"],
    }));
}

#[test]
fn github_actions() {
    assert_eq!(json(&["gha"])["data"]["workflows"], json!([
        { "name": "Security", "has_codeql": true, "has_secret_scanning": true },
        { "name": "Validate", "has_codeql": false, "has_secret_scanning": false },
    ]));
}

#[test]
fn docker() {
    assert_eq!(json(&["docker"])["data"], json!({
        "dockerfile_count": 1, "base_images": ["node", "nginx"],
        "has_compose": true, "compose_image_count": 2, "total_image_count": 4,
    }));
}

#[test]
fn git() {
    let dir = temp_dir("git");
    let git = |args: &[&str]| {
        let status = Command::new("git").arg("-C").arg(&dir)
            .args(["-c", "user.name=t", "-c", "user.email=t@example.org", "-c", "commit.gpgsign=false"])
            .args(args).status().unwrap();
        assert!(status.success());
    };
    git(&["init", "-q", "-b", "trunk"]);
    for _ in 0..3 { git(&["commit", "-q", "--allow-empty", "-m", "x"]); }
    std::fs::create_dir(dir.join("apps")).unwrap();

    // Also from a folder inside the repository
    for (from, path) in [(".", dir.to_str().unwrap()), (".", dir.join("apps").to_str().unwrap()), (dir.to_str().unwrap(), "apps")] {
        let out = Command::new(env!("CARGO_BIN_EXE_opsfetch"))
            .current_dir(from).args(["git", "--json", "--path", path]).output().unwrap();
        let data = &serde_json::from_slice::<Value>(&out.stdout).unwrap()["data"];
        assert_eq!((&data["branch"], &data["commit_count"]), (&json!("trunk"), &json!(3)));
    }
}

#[test]
fn full_scan_adds_everything_up_without_a_cluster() {
    let data = json(&[]);
    assert_eq!(data["k8s"], Value::Null);
    let loc = &data["loc"];
    let sum: u64 = loc["categories"].as_array().unwrap().iter().map(|c| c["loc"].as_u64().unwrap()).sum();
    assert_eq!(loc["total_loc"], sum);
    for name in ["Kubernetes", "Terraform", "Ansible", "Docker", "Helm", "GitHub Actions", "Shell"] {
        assert!(loc["categories"].as_array().unwrap().iter().any(|c| c["name"] == name), "{name}");
    }
}

#[test]
fn piped_output_is_plain_and_fits() {
    for args in [&[][..], &["k8s"], &["tf"], &["ansible"], &["gha"], &["docker"], &["flux"], &["git"]] {
        let out = text(args);
        assert!(!out.contains('\x1b'));
        assert!(out.contains('█'), "no logo for {args:?}");
        assert!(out.lines().all(|line| line.chars().count() <= 120));
    }
    assert!(!text(&["k8s", "--minimal"]).contains('█'));
}

#[test]
fn sections_can_be_switched_off() {
    let config = temp_dir("config");
    std::fs::create_dir(config.join("opsfetch")).unwrap();
    std::fs::write(config.join("opsfetch/config.toml"), "[sections]\nkubernetes = false\nloc = false\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_opsfetch"))
        .args(["--path", FIXTURE, "--minimal"]).env("XDG_CONFIG_HOME", &config).output().unwrap();
    let out = String::from_utf8(out.stdout).unwrap();
    assert!(out.contains("GitOps") && !out.contains("Kubernetes") && !out.contains("Lines of Code"));
}

#[test]
fn an_empty_folder_and_wrong_input() {
    let empty = opsfetch(&temp_dir("empty"), &["tf"]);
    assert!(String::from_utf8_lossy(&empty.stdout).contains("Not detected"));

    assert_eq!(opsfetch(Path::new("/nonexistent"), &[]).status.code(), Some(1));
    assert_eq!(opsfetch(Path::new(FIXTURE), &["cobol"]).status.code(), Some(1));
    assert_eq!(opsfetch(Path::new(FIXTURE), &["--watch", "--interval", "0"]).status.code(), Some(2));
}

#[test]
fn a_missing_cluster_is_reported_and_the_scan_goes_on() {
    let out = opsfetch(Path::new(FIXTURE), &["--live", "--minimal"]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("cannot read the cluster"));
    assert!(String::from_utf8_lossy(&out.stdout).contains("Kubernetes"));
}
