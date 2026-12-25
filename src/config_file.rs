use serde::Deserialize;

/// Loaded from ~/.config/opsfetch/config.toml (optional).
/// CLI flags always take precedence.
#[derive(Debug, Deserialize, Default)]
pub struct FileConfig {
    #[serde(default)]
    pub sections: SectionConfig,
    #[serde(default)]
    pub display: DisplayConfig,
}

/// Sections of the full scan. One that is off is not scanned at all.
#[derive(Debug, Deserialize)]
pub struct SectionConfig {
    #[serde(default = "yes")]
    pub kubernetes: bool,
    #[serde(default = "yes")]
    pub iac: bool,
    #[serde(default = "yes")]
    pub cicd: bool,
    #[serde(default = "yes")]
    pub containers: bool,
    #[serde(default = "yes")]
    pub gitops: bool,
    #[serde(default = "yes")]
    pub loc: bool,
}

impl Default for SectionConfig {
    fn default() -> Self {
        Self {
            kubernetes: true,
            iac: true,
            cicd: true,
            containers: true,
            gitops: true,
            loc: true,
        }
    }
}

#[derive(Debug, Deserialize, Default)]
pub struct DisplayConfig {
    #[serde(default)]
    pub minimal: bool,
    #[serde(default)]
    pub no_color: bool,
}

fn yes() -> bool { true }

pub fn load() -> FileConfig {
    let path = config_path();
    let content = match std::fs::read_to_string(&path) {
        Ok(s) => s,
        Err(_) => return FileConfig::default(),
    };
    toml::from_str(&content).unwrap_or_else(|e| {
        eprintln!("opsfetch: config parse error in {}: {}", path.display(), e);
        FileConfig::default()
    })
}

fn config_path() -> std::path::PathBuf {
    let base = std::env::var("XDG_CONFIG_HOME")
        .ok()
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var("HOME")
                .ok()
                .map(|h| std::path::PathBuf::from(h).join(".config"))
        })
        .unwrap_or_else(|| std::path::PathBuf::from(".config"));
    base.join("opsfetch").join("config.toml")
}
