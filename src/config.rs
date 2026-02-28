use anyhow::{Context, Result};
use serde::Deserialize;
use std::path::PathBuf;

/// Shape of config.tml file
/// `Deserialize` is derived - serde will auto-generate the parsing code
#[derive(Debug, Deserialize)]
pub struct Config {
    pub pdf_dir: PathBuf,
    pub qdrant_url: String,
    pub collection_name: String,
    pub ollama_url: String,
    pub ollama_model: String,

    #[serde(default = "default_chunk_size")]
    pub chunk_size: usize,
    
    #[serde(default = "default_overlap")]
    pub chunk_overlap: usize,
}

fn default_chunk_size() -> usize {512}
fn default_overlap() -> usize {64}

pub fn load(path: &str) -> Result<Config> {
    let raw = std::fs::read_to_string(path)
        .with_context(|| format!("Could not read config file: {path}"))?;

    let config: Config = toml::from_str(&raw)
        .with_context(|| format!("could not parse config file: {path}"))?;

    Ok(config)
}