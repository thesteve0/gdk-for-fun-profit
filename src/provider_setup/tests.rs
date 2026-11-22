use super::*;
use serde_json::{json, Value};

fn provider_fixture() -> Value {
    json!({
        "name": "foundation-test",
        "display_name": "Foundation test",
        "engine": "openai",
        "base_url": "http://127.0.0.1:1",
        "requires_auth": false,
        "dynamic_models": false,
        "models": [{"name": "first-model"}, {"name": "second-model"}]
    })
}

#[test]
fn construction_selects_first_model_without_contacting_an_endpoint() -> anyhow::Result<()> {
    // Port 1 is deliberately not a test server. No request method is called.
    let fixture = provider_fixture().to_string();
    let (provider, model) = provider_from_json(&fixture)?;
    assert_eq!(provider.get_name(), "foundation-test");
    assert_eq!(model.model_name, "first-model");
    Ok(())
}

#[test]
fn empty_model_list_is_rejected_before_construction() {
    let mut fixture = provider_fixture();
    fixture["models"] = json!([]);
    let result = provider_from_json(&fixture.to_string());
    let error = match result {
        Ok(_) => panic!("empty model list must be rejected"),
        Err(error) => error,
    };
    assert!(error.to_string().contains("no configured models"));
}

#[test]
fn malformed_or_incomplete_configuration_is_rejected() {
    for fixture in ["not JSON", "{}", r#"{"engine":"unknown"}"#] {
        assert!(provider_from_json(fixture).is_err());
    }
    for key in ["models", "base_url", "engine"] {
        let mut fixture = provider_fixture();
        fixture
            .as_object_mut()
            .expect("fixture is an object")
            .remove(key);
        assert!(provider_from_json(&fixture.to_string()).is_err());
    }
}

#[test]
fn bundled_configuration_constructs_without_a_model_request() -> anyhow::Result<()> {
    let bundled = include_str!("../../custom_aa_llama_qwen3_6-35b.json");
    let expected: Value = serde_json::from_str(bundled)?;
    let (_provider, model) = provider_from_json(bundled)?;
    assert_eq!(model.model_name, expected["models"][0]["name"]);
    Ok(())
}

#[test]
fn default_path_is_anchored_to_this_package() {
    let expected = Path::new(env!("CARGO_MANIFEST_DIR")).join(DEFAULT_PROVIDER_CONFIG);
    assert!(expected.is_absolute());
    assert_eq!(default_provider_path(), expected);
    assert!(expected.is_file());
}

#[test]
fn public_loader_reads_dotenv_and_files_in_an_isolated_process() -> anyhow::Result<()> {
    use std::{env, process::Command};

    const CHILD: &str = "DAY_TRADER_TUTOR_LOADER_TEST_CHILD";
    const KEY: &str = "DAY_TRADER_TUTOR_TEST_API_KEY";
    if env::var_os(CHILD).is_some() {
        assert!(env::var_os(KEY).is_none());
        let (provider, model) = load_provider(Path::new("provider.json"))?;
        assert_eq!(env::var(KEY)?, "offline-fixture-not-a-secret");
        assert_eq!(provider.get_name(), "foundation-test");
        assert_eq!(model.model_name, "first-model");
        assert!(load_provider(Path::new("missing.json")).is_err());
        return Ok(());
    }

    // The child owns its environment and reads only this synthetic fixture.
    let directory = env::temp_dir().join(format!("day-trader-tutor-loader-{}", std::process::id()));
    fs::create_dir(&directory)?;
    let mut fixture = provider_fixture();
    fixture["requires_auth"] = json!(true);
    fixture["api_key_env"] = json!(KEY);
    fs::write(directory.join("provider.json"), fixture.to_string())?;
    fs::write(
        directory.join(".env"),
        format!("{}=offline-fixture-not-a-secret\n", KEY),
    )?;
    let child_result = Command::new(env::current_exe()?)
        .args([
            "--exact",
            "provider_setup::tests::public_loader_reads_dotenv_and_files_in_an_isolated_process",
            "--nocapture",
        ])
        .env(CHILD, "1")
        .env_remove(KEY)
        .current_dir(&directory)
        .output();
    fs::remove_dir_all(directory)?;
    let child = child_result?;
    assert!(
        child.status.success(),
        "isolated loader test failed: {}{}",
        String::from_utf8_lossy(&child.stdout),
        String::from_utf8_lossy(&child.stderr)
    );
    Ok(())
}

#[test]
fn d1_rejects_declarative_overrides_that_could_defeat_output_cap() -> anyhow::Result<()> {
    let fixture = provider_fixture();
    let (_, model) = demo_provider_from_json(&fixture.to_string())?;
    assert!(model.request_params.is_none());
    let mut fixture = fixture;
    fixture["models"][0]["request_params"] = json!({"max_tokens":999999});
    let error = match demo_provider_from_json(&fixture.to_string()) {
        Ok(_) => panic!("declarative override must not bypass the D1 cap"),
        Err(error) => error,
    };
    assert!(error.to_string().contains("request_params"));
    let bundled = include_str!("../../custom_aa_llama_qwen3_6-35b.json");
    assert!(demo_provider_from_json(bundled).is_ok());
    Ok(())
}
