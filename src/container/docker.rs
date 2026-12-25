use super::ContainerInfo;
use std::collections::BTreeSet;
use std::path::Path;
use yaml_rust2::YamlLoader;

pub fn collect(root: &Path) -> ContainerInfo {
    let mut info = ContainerInfo::default();
    let mut compose_images: BTreeSet<String> = BTreeSet::new();

    for file in crate::walk::files(root) {
        if file.is_dockerfile() {
            info.dockerfile_count += 1;
            info.base_images.extend(file.read().map(|c| base_images(&c)).unwrap_or_default());
        } else if file.is_compose() {
            info.has_compose = true;
            compose_images.extend(file.read().map(|c| service_images(&c)).unwrap_or_default());
        }
    }

    info.compose_image_count = compose_images.len();
    info.total_image_count   = info.base_images.len() + info.compose_image_count;
    info
}

/// Short names of the images a Dockerfile builds on, without its own build stages.
fn base_images(content: &str) -> Vec<String> {
    let mut stages: Vec<String> = Vec::new();
    let mut images = Vec::new();

    for line in content.lines() {
        let mut words = line.split_whitespace();
        if !words.next().is_some_and(|w| w.eq_ignore_ascii_case("FROM")) {
            continue;
        }
        // Options such as --platform come before the image
        let mut words = words.skip_while(|w| w.starts_with("--"));
        let Some(image) = words.next() else { continue };
        let is_stage = stages.iter().any(|s| s.eq_ignore_ascii_case(image));

        if words.next().is_some_and(|w| w.eq_ignore_ascii_case("AS")) {
            stages.extend(words.next().map(String::from));
        }
        if is_stage || image.eq_ignore_ascii_case("scratch") {
            continue;
        }
        // "docker.io/library/rust:1.80@sha256:..." → "rust"
        let short = image.rsplit('/').next().unwrap_or(image);
        let short = short.split([':', '@']).next().unwrap_or(short);
        // The whole name can be a build argument, then it is not known here
        if !short.is_empty() && !short.contains('$') {
            images.push(short.to_string());
        }
    }
    images
}

fn service_images(content: &str) -> Vec<String> {
    let docs = YamlLoader::load_from_str(content).unwrap_or_default();
    let Some(services) = docs.first().and_then(|doc| doc["services"].as_hash()) else {
        return Vec::new();
    };
    services.values().filter_map(|service| service["image"].as_str()).map(String::from).collect()
}

#[cfg(test)]
mod tests {
    use super::base_images;

    #[test]
    fn stages_options_and_arguments() {
        let dockerfile = "ARG BASE=x\nFROM --platform=$BUILDPLATFORM docker.io/library/node:22 AS build\n\
                          from build as test\nFROM localhost:5000/nginx@sha256:abc\nFROM scratch\nFROM ${BASE}\n";
        assert_eq!(base_images(dockerfile), ["node", "nginx"]);
    }
}
