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
    let (provider, model) = provider_from_json(&fixture, None, None)?;
    assert_eq!(provider.get_name(), "foundation-test");
    assert_eq!(model.model_name, "first-model");
    Ok(())
}

#[test]
fn empty_model_list_is_rejected_before_construction() {
    let mut fixture = provider_fixture();
    fixture["models"] = json!([]);
    let result = provider_from_json(&fixture.to_string(), None, None);
    let error = match result {
        Ok(_) => panic!("empty model list must be rejected"),
        Err(error) => error,
    };
    assert!(error.to_string().contains("no configured models"));
}

#[test]
fn malformed_or_incomplete_configuration_is_rejected() {
    for fixture in ["not JSON", "{}", r#"{"engine":"unknown"}"#] {
        assert!(provider_from_json(fixture, None, None).is_err());
    }
    for key in ["models", "base_url", "engine"] {
        let mut fixture = provider_fixture();
        fixture
            .as_object_mut()
            .expect("fixture is an object")
            .remove(key);
        assert!(provider_from_json(&fixture.to_string(), None, None).is_err());
    }
}

#[test]
fn bundled_configuration_constructs_without_a_model_request() -> anyhow::Result<()> {
    let bundled = include_str!("../../custom_aa_llama_qwen3_6-35b.json");
    let expected: Value = serde_json::from_str(bundled)?;
    let (_provider, model) = provider_from_json(bundled, None, None)?;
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
fn explicit_tutor_settings_override_the_provider_defaults_without_requests() -> anyhow::Result<()> {
    let fixture = provider_fixture().to_string();
    let (provider, model) = provider_from_json(
        &fixture,
        Some("http://127.0.0.1:2"),
        Some("another-local-model"),
    )?;
    assert_eq!(provider.get_name(), "foundation-test");
    assert_eq!(model.model_name, "another-local-model");
    // An invalid override fails construction, demonstrating it replaces base_url.
    assert!(provider_from_json(&fixture, Some("http://["), None).is_err());
    Ok(())
}

#[test]
fn public_loader_reads_dotenv_and_files_in_an_isolated_process() -> anyhow::Result<()> {
    use std::{env, process::Command};

    const CHILD: &str = "DAY_TRADER_TUTOR_LOADER_TEST_CHILD";
    const MODE: &str = "DAY_TRADER_TUTOR_LOADER_TEST_MODE";
    const KEY: &str = "DAY_TRADER_TUTOR_TEST_API_KEY";
    if let Some(directory) = env::var_os(CHILD) {
        let path = Path::new(&directory).join("provider.json");
        let mode = env::var(MODE)?;
        if mode == "malformed" || mode == "unreadable" {
            let error = load_provider(&path)
                .err()
                .expect("unreadable/malformed dotenv fails");
            assert!(error.to_string().contains("could not load .env"));
            assert!(!format!("{error:#}").contains("synthetic-private-value"));
            return Ok(());
        }
        let (provider, model) = load_provider(&path)?;
        assert_eq!(provider.get_name(), "foundation-test");
        match mode.as_str() {
            "dotenv" => {
                assert_eq!(env::var(KEY)?, "offline-fixture-not-a-secret");
                assert_eq!(model.model_name, "dotenv-model");
                assert_eq!(env::var("TUTOR_URL")?, "http://127.0.0.1:1");
            }
            "shell" => {
                assert_eq!(env::var(KEY)?, "shell-fixture-not-a-secret");
                assert_eq!(model.model_name, "shell-model");
                assert_eq!(env::var("TUTOR_URL")?, "http://127.0.0.1:2");
            }
            "missing" => {
                assert!(env::var_os(KEY).is_none());
                assert_eq!(model.model_name, "first-model");
                assert!(env::var_os("RETRIEVAL_DATABASE_URL").is_none());
            }
            _ => panic!("unknown fixture mode"),
        }
        if mode != "missing" {
            assert_eq!(env::var("HARRIER_URL")?, "http://127.0.0.1:3");
            assert_eq!(
                env::var("RETRIEVAL_DATABASE_URL")?,
                "host=fixture dbname=synthetic"
            );
        }
        assert!(load_provider(&path.with_file_name("missing.json")).is_err());
        return Ok(());
    }

    // Absolute config path; the unrelated working directory has a decoy .env.
    // Neither the real root .env nor any service is used by these child processes.
    let directory = env::temp_dir().join(format!("day-trader-tutor-loader-{}", std::process::id()));
    fs::create_dir(&directory)?;
    let elsewhere = directory.join("elsewhere");
    fs::create_dir(&elsewhere)?;
    fs::write(
        elsewhere.join(".env"),
        format!("{KEY}=wrong-file\nTUTOR_MODEL=wrong-file\n"),
    )?;
    for mode in ["dotenv", "shell", "missing", "malformed", "unreadable"] {
        let mut fixture = provider_fixture();
        fixture["requires_auth"] = json!(mode != "missing");
        fixture["api_key_env"] = json!(KEY);
        fs::write(directory.join("provider.json"), fixture.to_string())?;
        let dotenv = directory.join(".env");
        if mode == "missing" {
            fs::remove_file(&dotenv)?;
        } else if mode == "malformed" {
            fs::write(&dotenv, "invalid line synthetic-private-value\n")?;
        } else if mode == "unreadable" {
            fs::remove_file(&dotenv)?;
            fs::create_dir(&dotenv)?;
        } else {
            fs::write(&dotenv, format!(
                "{KEY}=offline-fixture-not-a-secret\nTUTOR_URL=http://127.0.0.1:1\nTUTOR_MODEL=dotenv-model\nHARRIER_URL=http://127.0.0.1:3\nRETRIEVAL_DATABASE_URL='host=fixture dbname=synthetic'\n"
            ))?;
        }
        let mut child = Command::new(env::current_exe()?);
        child.args([
            "--exact",
            "provider_setup::tests::public_loader_reads_dotenv_and_files_in_an_isolated_process",
            "--nocapture",
        ])
        .env(CHILD, &directory)
        .env(MODE, mode)
        .current_dir(&elsewhere);
        for key in [
            KEY,
            "TUTOR_URL",
            "TUTOR_MODEL",
            "HARRIER_URL",
            "RETRIEVAL_DATABASE_URL",
        ] {
            child.env_remove(key);
        }
        if mode == "shell" {
            child
                .env(KEY, "shell-fixture-not-a-secret")
                .env("TUTOR_MODEL", "shell-model")
                .env("TUTOR_URL", "http://127.0.0.1:2");
        }
        let output = child.output()?;
        assert!(
            output.status.success(),
            "isolated loader test ({mode}) failed: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
    fs::remove_dir_all(directory)?;
    Ok(())
}
