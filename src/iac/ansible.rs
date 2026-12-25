use super::AnsibleInfo;
use std::collections::BTreeSet;
use std::path::Path;
use yaml_rust2::YamlLoader;

pub fn collect(root: &Path) -> Option<AnsibleInfo> {
    let mut has_cfg = false;
    let mut roles: BTreeSet<String> = BTreeSet::new();
    let mut playbooks: Vec<String> = Vec::new();
    let mut task_file_count = 0usize;

    for file in crate::walk::files(root) {
        if file.name == "ansible.cfg" {
            has_cfg = true;
            continue;
        }
        if !file.is_yaml() {
            continue;
        }

        let dirs = file.dirs();
        if dirs.contains(&"tasks") {
            task_file_count += 1;
        }

        // roles/<name>/tasks/main.yml, anywhere in the tree
        if let Some(idx) = dirs.iter().rposition(|d| *d == "roles") {
            if let [name, "tasks"] = dirs[idx + 1..] {
                if file.name == "main.yml" || file.name == "main.yaml" {
                    roles.insert(name.to_string());
                }
            }
            continue;
        }

        if file.read().is_some_and(|c| is_playbook(&c)) {
            playbooks.push(file.rel);
        }
    }

    // A tasks/ folder alone proves nothing, other tools use that name as well
    if !has_cfg && roles.is_empty() && playbooks.is_empty() {
        return None;
    }

    Some(AnsibleInfo {
        role_count:     roles.len(),
        playbook_count: playbooks.len(),
        role_names:     roles.into_iter().collect(),
        playbook_paths: playbooks,
        has_cfg,
        task_file_count,
    })
}

/// A playbook is a list of plays: each names its `hosts` or imports another playbook.
fn is_playbook(content: &str) -> bool {
    // Cheap check first, most YAML files are something else
    if !content.contains("hosts:") && !content.contains("import_playbook:") {
        return false;
    }
    let Ok(docs) = YamlLoader::load_from_str(content) else { return false };
    docs.first().and_then(|doc| doc.as_vec()).is_some_and(|plays| {
        plays.iter().any(|play| {
            ["hosts", "import_playbook", "ansible.builtin.import_playbook"]
                .iter()
                .any(|key| !play[*key].is_badvalue())
        })
    })
}

#[cfg(test)]
mod tests {
    use super::is_playbook;

    #[test]
    fn playbooks_are_lists_of_plays() {
        assert!(is_playbook("- name: Setup\n  hosts: all\n  roles: [base]\n"));
        assert!(is_playbook("---\n- import_playbook: web.yml\n"));
        assert!(!is_playbook("spec:\n  tls:\n    - hosts: [a.example]\n"));
        assert!(!is_playbook("- name: Copy hosts: file\n  copy: {src: a, dest: b}\n"));
    }
}
