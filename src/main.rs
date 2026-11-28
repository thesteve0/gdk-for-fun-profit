use day_trader_tutor::provider_setup::{default_provider_path, load_provider};

mod d2;
mod d3;
mod d4;
mod d5;

#[tokio::main(flavor = "current_thread")]
async fn main() -> anyhow::Result<()> {
    let (provider, model) = load_provider(&default_provider_path())?;
    d3::tutor::run(provider.into(), model).await
}
