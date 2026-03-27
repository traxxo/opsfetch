use super::AnsibleInfo;
use ignore::WalkBuilder;
use std::collections::HashSet;
use std::path::Path;

pub fn collect(root: &Path) -> Option<AnsibleInfo> {
    let mut found_ansible_indicator = false;
    let mut has_cfg = false;
    let mut role_names: HashSet<String> = HashSet::new();
    let mut playbook_paths: HashSet<std::path::PathBuf> = HashSet::new();
    let mut task_file_count = 0usize;

    let walker = WalkBuilder::new(root)
        .hidden(false)
        .git_ignore(true)
        .follow_links(false)
        .build();

    for entry in walker.flatten() {
        let path = entry.path().to_path_buf();
        let components: Vec<_> = path.components().collect();

        let file_name = match path.file_name().and_then(|n| n.to_str()) {
            Some(n) => n,
            None => continue,
        };

        // ansible.cfg anywhere in the tree is a strong indicator
        if file_name == "ansible.cfg" {
            found_ansible_indicator = true;
            has_cfg = true;
            continue;
        }

        if !path.is_file() {
            continue;
        }

        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        if ext != "yml" && ext != "yaml" {
            continue;
        }

        // Count task files: any .yml/.yaml under a tasks/ directory (non-exclusive)
        if components.iter().any(|c| c.as_os_str() == "tasks") {
            task_file_count += 1;
            found_ansible_indicator = true;
        }

        // roles/<name>/tasks/main.yml  — pattern can appear anywhere in the tree
        if let Some(idx) = components.iter().rposition(|c| c.as_os_str() == "roles") {
            if components.len() > idx + 3 {
                let task_dir = components[idx + 2].as_os_str();
                let file = components[idx + 3].as_os_str();
                if task_dir == "tasks" && (file == "main.yml" || file == "main.yaml") {
                    let role_name = components[idx + 1].as_os_str().to_string_lossy().into_owned();
                    role_names.insert(role_name);
                    found_ansible_indicator = true;
                    continue;
                }
            }
        }

        // site.yml / site.yaml anywhere counts as a playbook
        if file_name == "site.yml" || file_name == "site.yaml" {
            playbook_paths.insert(path.clone());
            found_ansible_indicator = true;
            continue;
        }

        // playbooks/<anything...>/<file>.yml — any depth under a "playbooks" dir
        if components.iter().any(|c| c.as_os_str() == "playbooks") {
            playbook_paths.insert(path.clone());
            found_ansible_indicator = true;
        }
    }

    if !found_ansible_indicator {
        return None;
    }

    let mut sorted_roles: Vec<String> = role_names.into_iter().collect();
    sorted_roles.sort();

    let mut sorted_playbooks: Vec<String> = playbook_paths
        .into_iter()
        .map(|p| {
            p.file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default()
        })
        .collect();
    sorted_playbooks.sort();
    sorted_playbooks.dedup();

    let count_roles    = sorted_roles.len();
    let count_playbooks = sorted_playbooks.len();

    Some(AnsibleInfo {
        role_count:      count_roles,
        playbook_count:  count_playbooks,
        role_names:      sorted_roles,
        playbook_paths:  sorted_playbooks,
        has_cfg,
        task_file_count,
    })
}
