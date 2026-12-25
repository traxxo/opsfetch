pub mod docker;

use serde::Serialize;
use std::path::Path;

#[derive(Debug, Default, Serialize)]
pub struct ContainerInfo {
    pub dockerfile_count: usize,
    /// One entry per `FROM`, so an image can be listed more than once
    pub base_images: Vec<String>,
    pub has_compose: bool,
    /// Unique images in the compose files
    pub compose_image_count: usize,
    pub total_image_count: usize,
}

pub fn collect(root: &Path) -> ContainerInfo {
    docker::collect(root)
}
