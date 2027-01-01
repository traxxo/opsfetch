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
    assert_eq!(data["releases"], json!([
        { "name": "by-hand", "chart": null, "version": null },
        { "name": "dashboard", "chart": null, "version": null },
        { "name": "monitoring", "chart": "monitoring", "version": null },
    ]));
    assert_eq!(data["workloads"], json!([{ "name": "photos", "version": "5" }, { "name": "wiki", "version": "2.1" }]));
    assert_eq!(data["hosts"], json!(["wiki.example.org"]));
}

#[test]
fn gitops_versions_hosts_and_secrets() {
    let dir = temp_dir("gitops");
    std::fs::write(dir.join("all.yaml"), "\
apiVersion: helm.toolkit.fluxcd.io/v2
kind: HelmRelease
metadata: {name: db}
spec: {chartRef: {kind: OCIRepository, name: postgres}}
---
apiVersion: source.toolkit.fluxcd.io/v1
kind: OCIRepository
metadata: {name: postgres}
spec: {ref: {tag: 16.4.0}}
---
apiVersion: argoproj.io/v1alpha1
kind: Application
metadata: {name: web}
spec: {sources: [{chart: nginx, targetRevision: 1.5}]}
---
apiVersion: gateway.networking.k8s.io/v1
kind: HTTPRoute
metadata: {name: web}
spec: {hostnames: [web.example.org]}
---
apiVersion: bitnami.com/v1alpha1
kind: SealedSecret
metadata: {name: web}
").unwrap();
    std::fs::write(dir.join("secret.yaml"), "apiVersion: v1\nkind: Secret\nmetadata: {name: x}\nsops:\n  version: 3.9.0\n").unwrap();
    let out  = opsfetch(&dir, &["gitops", "--json"]);
    let data = &serde_json::from_slice::<Value>(&out.stdout).unwrap()["data"];
    assert_eq!(data["releases"], json!([
        { "name": "db", "chart": "postgres", "version": "16.4.0" },
        { "name": "web", "chart": "nginx", "version": "1.5" },
    ]));
    assert_eq!(data["hosts"], json!(["web.example.org"]));
    assert_eq!(data["secrets"], json!({ "SOPS": 1, "Sealed Secrets": 1 }));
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

/// Run git in a folder, as an invented person.
fn git_as(dir: &Path, name: &str, args: &[&str]) {
    let email = format!("user.email={name}@example.org");
    let status = Command::new("git").arg("-C").arg(dir)
        .args(["-c", &format!("user.name={name}"), "-c", &email, "-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false"])
        .args(args).status().unwrap();
    assert!(status.success());
}

/// A small Rust project by two people, with every kind of change.
fn project(name: &str) -> PathBuf {
    let dir   = temp_dir(name);
    let write = |file: &str, text: &str| std::fs::write(dir.join(file), text).unwrap();
    git_as(&dir, "ann", &["init", "-q", "-b", "trunk"]);
    git_as(&dir, "ann", &["remote", "add", "origin", "https://ann:secret@example.org/team/tool.git"]);
    write("LICENSE", include_str!("../LICENSE"));
    write("Cargo.toml", "[package]\ndescription = \"A tool\"\n[dependencies]\na = \"1\"\nb = \"1\"\n");
    write("main.rs", "fn main() {\n\n}\n");
    write("run.sh", "true\n");
    git_as(&dir, "ann", &["add", "."]);
    git_as(&dir, "ann", &["commit", "-q", "-m", "one"]);
    git_as(&dir, "ann", &["tag", "v0.9.0"]);
    git_as(&dir, "ann", &["tag", "v0.10.0"]);
    // As if the first commit and another one were on the server
    git_as(&dir, "ann", &["checkout", "-q", "-b", "server"]);
    git_as(&dir, "ann", &["commit", "-q", "--allow-empty", "-m", "theirs"]);
    git_as(&dir, "ann", &["update-ref", "refs/remotes/origin/trunk", "HEAD"]);
    git_as(&dir, "ann", &["checkout", "-q", "trunk"]);
    git_as(&dir, "ann", &["config", "branch.trunk.remote", "origin"]);
    git_as(&dir, "ann", &["config", "branch.trunk.merge", "refs/heads/trunk"]);
    git_as(&dir, "ann", &["commit", "-q", "--allow-empty", "-m", "two"]);
    git_as(&dir, "ben", &["commit", "-q", "--allow-empty", "-m", "three"]);
    write("main.rs", "fn main() {\n    run();\n}\n");
    write("staged.py", "pass\n");
    git_as(&dir, "ann", &["add", "staged.py"]);
    std::fs::create_dir(dir.join("new")).unwrap();
    write("new/one.txt", "new\n");
    write("new/two.txt", "new\n");
    // Another worktree inside is no change
    git_as(&dir, "ann", &["worktree", "add", "-q", "trees/other"]);
    dir
}

#[test]
fn repo() {
    let dir = project("repo");
    let out = opsfetch(&dir, &["repo", "--json"]);
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(!text.contains("secret") && !text.contains("ann@example.org"));
    let data = &serde_json::from_str::<Value>(&text).unwrap()["data"];
    assert_eq!(data["name"], "tool");
    assert_eq!(data["branch"], "trunk");
    assert_eq!(data["description"], "A tool");
    assert_eq!(data["upstream"], json!({ "name": "origin/trunk", "ahead": 2, "behind": 1 }));
    assert_eq!(data["history"]["activity"], json!([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3]));
    assert_eq!(data["remote"], "https://example.org/team/tool.git");
    assert_eq!(data["version"], "v0.10.0");
    assert_eq!(data["licenses"], json!(["MIT"]));
    assert_eq!(data["changes"], json!({ "staged": 1, "modified": 1, "untracked": 2 }));
    assert_eq!(data["dependencies"], json!([{ "manager": "Cargo", "count": 2 }]));
    assert_eq!(data["history"]["commit_count"], 3);
    assert_eq!(data["history"]["authors"], json!([{ "name": "ann", "commits": 2 }, { "name": "ben", "commits": 1 }]));
    assert_eq!(data["languages"]["total_loc"], 5);
    assert_eq!(data["languages"]["categories"][0]["name"], "Rust");
}

#[test]
fn repo_without_commits_or_without_git() {
    let dir = temp_dir("unborn");
    git_as(&dir, "ann", &["init", "-q", "-b", "trunk"]);
    let out = opsfetch(&dir, &["repo"]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("trunk (no commits)"));

    // Not below the temp folder of cargo, which lies in the repository of opsfetch
    let out = opsfetch(Path::new("/"), &["repo"]);
    assert!(String::from_utf8_lossy(&out.stdout).contains("Not a git repository"));
}

#[test]
fn os() {
    let data = &json(&["os"])["data"];
    assert!(!data["name"].as_str().unwrap().is_empty());
    assert_eq!(data["arch"], std::env::consts::ARCH);
    for usage in ["memory", "disk"] {
        let (used, total) = (data[usage]["used_mib"].as_u64().unwrap(), data[usage]["total_mib"].as_u64().unwrap());
        assert!(used > 0 && used <= total, "{usage}: {used} of {total}");
    }
    assert!(data["cpu"]["threads"].as_u64().unwrap() > 0);
    assert!(data["uptime_secs"].as_u64().is_some());
}

#[test]
fn pc() {
    let data = &json(&["hw"])["data"];
    let cpu  = &data["processor"];
    assert!(cpu["threads"].as_u64().unwrap() >= cpu["cores"].as_u64().unwrap_or(1));
    assert!(data["memory"]["total_mib"].as_u64().unwrap() > 0);
    assert!(text(&["pc", "--minimal"]).contains("Processor"));
}

#[test]
fn without_an_ops_stack_another_view_is_shown() {
    let dir = project("plain-code");
    let out = opsfetch(&dir, &["--minimal"]);
    assert!(String::from_utf8_lossy(&out.stdout).contains("Languages"));
    // JSON keeps its shape, scripts rely on it
    let out = opsfetch(&dir, &["--json"]);
    assert!(serde_json::from_slice::<Value>(&out.stdout).unwrap()["scan_ms"].is_u64());
    // At home, and in an empty folder outside of every repository
    let home = temp_dir("home");
    let out = Command::new(env!("CARGO_BIN_EXE_opsfetch"))
        .current_dir(&home).env("HOME", &home).arg("--minimal").output().unwrap();
    assert!(String::from_utf8_lossy(&out.stdout).contains("Kernel"));
    // The ops stack comes first where there is one
    assert!(!text(&["--minimal"]).contains("Languages"));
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
    for args in [&[][..], &["k8s"], &["tf"], &["ansible"], &["gha"], &["docker"], &["flux"], &["git"], &["os"], &["pc"], &["repo"]] {
        // A source archive lies in no repository, so that view gets its own
        let dir = if args == ["repo"] { project("piped") } else { PathBuf::from(FIXTURE) };
        let out = String::from_utf8(opsfetch(&dir, args).stdout).unwrap();
        assert!(!out.contains('\x1b'));
        assert!(out.contains('█'), "no logo for {args:?}");
        assert!(out.contains('╭'), "no frame for {args:?}");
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
