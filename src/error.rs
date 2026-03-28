use thiserror::Error;

#[derive(Error, Debug)]
pub enum OpsfetchError {
    #[error("K8s error: {0}")]
    Kubernetes(#[from] kube::Error),
    #[error("Git error: {0}")]
    Git(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("YAML parse error: {0}")]
    Yaml(String),
}

pub type Result<T> = std::result::Result<T, OpsfetchError>;
