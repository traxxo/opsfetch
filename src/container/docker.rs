use super::ContainerInfo;
use ignore::WalkBuilder;
use std::path::Path;
use std::sync::LazyLock;
use regex::Regex;

static FROM_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^FROM\s+([^\s]+)").unwrap()
});

pub fn collect(root: &Path) -> ContainerInfo {
    let mut base_images: Vec<String> = Vec::new();
    let mut has_compose = false;
    let mut compose_image_count = 0usize;

    let walker = WalkBuilder::new(root)
        .hidden(false)
        .git_ignore(true)
        .follow_links(false)
        .build();

    for entry in walker.flatten() {
        let path = entry.path();
        let name = match path.file_name().and_then(|n| n.to_str()) {
            Some(n) => n,
            None => continue,
        };

        // Dockerfile detection
        if name == "Dockerfile" || name.starts_with("Dockerfile.") {
            if let Ok(content) = std::fs::read_to_string(path) {
                for line in content.lines() {
                    let line = line.trim();
                    if let Some(caps) = FROM_RE.captures(line) {
                        let image = caps[1].to_string();
                        // Skip "scratch" and AS aliases
                        if !image.eq_ignore_ascii_case("scratch") {
                            // strip tag/digest to get base name
                            let base = image.split(':').next().unwrap_or(&image);
                            let base = base.split('@').next().unwrap_or(base);
                            // get last component (e.g. "rust" from "docker.io/library/rust")
                            let short = base.split('/').next_back().unwrap_or(base);
                            base_images.push(short.to_string());
                        }
                    }
                }
            }
        }

        // Docker Compose detection
        if name == "docker-compose.yml"
            || name == "docker-compose.yaml"
            || name == "compose.yml"
            || name == "compose.yaml"
        {
            has_compose = true;
            compose_image_count += count_compose_images(path);
        }
    }

    let total_image_count = base_images.len() + compose_image_count;
    ContainerInfo {
        base_images,
        has_compose,
        total_image_count,
    }
}

fn count_compose_images(path: &Path) -> usize {
    use yaml_rust2::YamlLoader;
    let Ok(content) = std::fs::read_to_string(path) else { return 0 };
    let Ok(docs) = YamlLoader::load_from_str(&content) else { return 0 };
    let Some(doc) = docs.first() else { return 0 };

    let mut count = 0;
    if let Some(services) = doc["services"].as_hash() {
        for (_, service) in services {
            if service["image"].as_str().is_some() {
                count += 1;
            }
        }
    }
    count
}
