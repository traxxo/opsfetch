//! Splits YAML files into Kubernetes resources.

use yaml_rust2::{Yaml, YamlLoader};

/// One Kubernetes resource: a YAML document with `apiVersion` and `kind`.
pub struct Resource {
    pub api_version: String,
    pub kind:        String,
    /// The parsed document, or `BadValue` if it is a template that is not valid YAML
    pub body:        Yaml,
}

impl Resource {
    /// The API group, e.g. `apps`. Empty for the core group.
    pub fn group(&self) -> &str {
        self.api_version.split_once('/').map_or("", |(group, _)| group)
    }
}

/// All resources in a file. `List` objects are unpacked.
pub fn resources(content: &str) -> Vec<Resource> {
    let mut found = Vec::new();
    if !content.contains("apiVersion") {
        return found;
    }
    for doc in split_documents(content) {
        match YamlLoader::load_from_str(&doc) {
            Ok(parsed) => parsed.into_iter().for_each(|yaml| push_resource(yaml, &mut found)),
            Err(_)     => found.extend(read_template(&doc)),
        }
    }
    found
}

fn push_resource(yaml: Yaml, found: &mut Vec<Resource>) {
    let (Some(api_version), Some(kind)) = (yaml["apiVersion"].as_str(), yaml["kind"].as_str()) else {
        return;
    };
    if kind == "List" {
        for item in yaml["items"].as_vec().cloned().unwrap_or_default() {
            push_resource(item, found);
        }
        return;
    }
    found.push(Resource { api_version: api_version.to_string(), kind: kind.to_string(), body: yaml });
}

/// Split at `---` lines, so that one broken document does not hide the others.
fn split_documents(content: &str) -> Vec<String> {
    let mut docs = vec![String::new()];
    for line in content.lines() {
        if line.trim_end() == "---" || line.starts_with("--- ") {
            docs.push(String::new());
        } else if let Some(doc) = docs.last_mut() {
            doc.push_str(line);
            doc.push('\n');
        }
    }
    docs
}

/// Helm templates are often not valid YAML. Their type still stands at the start of a line.
fn read_template(doc: &str) -> Option<Resource> {
    let field = |key: &str| {
        doc.lines()
            .find_map(|line| line.strip_prefix(key)?.strip_prefix(':'))
            .map(|v| v.split(" #").next().unwrap_or(v).trim().trim_matches(['"', '\'']).to_string())
            .filter(|v| !v.is_empty() && !v.contains("{{"))
    };
    Some(Resource { api_version: field("apiVersion")?, kind: field("kind")?, body: Yaml::BadValue })
}

/// Text of a scalar, however it was written (`1`, `0.5`, `500m`).
pub fn scalar(yaml: &Yaml) -> Option<String> {
    match yaml {
        Yaml::String(s) | Yaml::Real(s) => Some(s.clone()),
        Yaml::Integer(i)                => Some(i.to_string()),
        _                               => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(content: &str) -> Vec<String> {
        resources(content).into_iter().map(|r| r.kind).collect()
    }

    #[test]
    fn nested_kinds_do_not_replace_the_real_one() {
        let yaml = "apiVersion: kustomize.toolkit.fluxcd.io/v1\nkind: Kustomization\nspec:\n  sourceRef:\n    kind: GitRepository\n";
        assert_eq!(kinds(yaml), ["Kustomization"]);
    }

    #[test]
    fn lists_are_unpacked_and_broken_documents_skipped() {
        let yaml = "---\napiVersion: v1\nkind: List\nitems:\n  - {apiVersion: v1, kind: Service}\n  - {apiVersion: v1, kind: Secret}\n---\napiVersion: v1\nkind: [\n---\napiVersion: v1\nkind: Pod\n";
        let found = kinds(yaml);
        assert!(found.starts_with(&["Service".into(), "Secret".into()]) && found.ends_with(&["Pod".into()]));
    }

    #[test]
    fn templates_are_recognised() {
        let yaml = "{{- if .Values.on }}\napiVersion: apps/v1 # stable\nkind: \"Deployment\"\nspec: {{ toYaml .Values.x }}\n{{- end }}\n";
        let found = resources(yaml);
        assert_eq!((found[0].kind.as_str(), found[0].group()), ("Deployment", "apps"));
    }
}
