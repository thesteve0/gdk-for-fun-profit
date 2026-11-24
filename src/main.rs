use day_trader_tutor::provider_setup::{default_provider_path, load_provider};

mod d1;

#[tokio::main(flavor = "current_thread")]
async fn main() -> anyhow::Result<()> {
    let (provider, model) = load_provider(&default_provider_path())?;
    d1::agent_loop::run(provider.as_ref(), model).await
}
