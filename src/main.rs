use day_trader_tutor::provider_setup::{default_provider_path, load_provider};

mod d2;

#[tokio::main(flavor = "current_thread")]
async fn main() -> anyhow::Result<()> {
    let (provider, model) = load_provider(&default_provider_path())?;
    d2::state_machine::run(provider.into(), model).await
}
