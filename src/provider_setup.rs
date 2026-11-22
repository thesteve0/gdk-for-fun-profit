//! Callable provider support, kept separate from agent execution.
//!
//! Provider definitions are trusted configuration: they choose endpoints and may
//! configure credential-fetching commands. The base binary does not load them.

use oi_kit_provider_types::{base::Provider, model::ModelConfig};
use oi_kit_providers::declarative::{deserialize_provider_config, from_json, EnvKeyResolver};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub const DEFAULT_PROVIDER_CONFIG: &str = "custom_aa_llama_qwen3_6-35b.json";

/// Resolve the supplied default independently of the caller's working directory.
pub fn default_provider_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(DEFAULT_PROVIDER_CONFIG)
}

/// Load dotenv before constructing a provider and choose its first declared model.
///
/// Construction does not request model discovery or inference. The caller owns
/// whether and when to make requests; this is a library parameter, not a base CLI.
pub fn load_provider(config_path: &Path) -> anyhow::Result<(Box<dyn Provider>, ModelConfig)> {
    dotenvy::dotenv().ok();
    let provider_json = fs::read_to_string(config_path)?;
    provider_from_json(&provider_json)
}

/// D1 startup uses only the existing default, with no declarative overrides
/// that could supersede the application's output-token setting in alpha.15.
pub fn load_demo_provider() -> anyhow::Result<(Box<dyn Provider>, ModelConfig)> {
    dotenvy::dotenv().ok();
    let provider_json = fs::read_to_string(default_provider_path())?;
    demo_provider_from_json(&provider_json)
}

fn demo_provider_from_json(
    provider_json: &str,
) -> anyhow::Result<(Box<dyn Provider>, ModelConfig)> {
    let config = deserialize_provider_config(provider_json)?;
    if config
        .models
        .first()
        .and_then(|model| model.request_params.as_ref())
        .is_some_and(|params| !params.is_empty())
    {
        anyhow::bail!("D1 does not accept declarative model request_params overrides");
    }
    provider_from_json(provider_json)
}

fn provider_from_json(provider_json: &str) -> anyhow::Result<(Box<dyn Provider>, ModelConfig)> {
    // Let the pinned SDK validate its own declarative configuration schema.
    let config = deserialize_provider_config(provider_json)?;
    let first_model = match config.models.first() {
        Some(model) => model,
        None => {
            return Err(anyhow::anyhow!(
                "provider JSON declares no configured models"
            ))
        }
    };
    let model = ModelConfig::new(&first_model.name);
    let provider = from_json(provider_json, None, EnvKeyResolver::new())?;
    Ok((provider, model))
}

#[cfg(test)]
mod tests;
