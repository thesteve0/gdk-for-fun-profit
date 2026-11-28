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

/// Load .env beside the provider JSON, preserving exported environment values.
/// TUTOR_URL and TUTOR_MODEL override the endpoint and first declared model.
/// The default JSON and .env paths are both rooted at this package's manifest.
///
/// Construction does not request model discovery or inference. The caller owns
/// whether and when to make requests; this is a library parameter, not a base CLI.
pub fn load_provider(config_path: &Path) -> anyhow::Result<(Box<dyn Provider>, ModelConfig)> {
    // The default provider path is manifest-rooted, so .env is too, regardless of cwd.
    match dotenvy::from_path(config_path.with_file_name(".env")) {
        Ok(()) => {}
        Err(error) if error.not_found() => {}
        // Dotenv parse errors can contain credentials; report without echoing the line.
        Err(_) => anyhow::bail!("could not load .env beside provider configuration"),
    }
    let provider_json = fs::read_to_string(config_path)?;
    provider_from_json(
        &provider_json,
        std::env::var("TUTOR_URL").ok().as_deref(),
        std::env::var("TUTOR_MODEL").ok().as_deref(),
    )
}

fn provider_from_json(
    provider_json: &str,
    tutor_url: Option<&str>,
    tutor_model: Option<&str>,
) -> anyhow::Result<(Box<dyn Provider>, ModelConfig)> {
    // Let the pinned SDK validate its own declarative configuration schema.
    let mut config = deserialize_provider_config(provider_json)?;
    if let Some(url) = tutor_url {
        config.base_url = url.to_owned();
    }
    let first_model = match config.models.first_mut() {
        Some(model) => model,
        None => {
            return Err(anyhow::anyhow!(
                "provider JSON declares no configured models"
            ))
        }
    };
    if let Some(name) = tutor_model {
        first_model.name = name.to_owned();
    }
    let model = ModelConfig::new(&first_model.name);
    let provider = from_json(
        &serde_json::to_string(&config)?,
        None,
        EnvKeyResolver::new(),
    )?;
    Ok((provider, model))
}

#[cfg(test)]
mod tests;
