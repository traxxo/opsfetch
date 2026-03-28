pub mod docker;

use serde::Serialize;
use std::path::Path;

#[derive(Debug, Default, Serialize)]
pub struct ContainerInfo {
    pub base_images: Vec<String>,
    pub has_compose: bool,
    pub total_image_count: usize,
}

pub fn collect(root: &Path) -> ContainerInfo {
    docker::collect(root)
}
