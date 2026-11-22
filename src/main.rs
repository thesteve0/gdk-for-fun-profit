use day_trader_tutor::{
    agent_loop::{run_demo, StopReason},
    demo,
    display_control::print_error,
    provider_setup::load_demo_provider,
};
use std::process::ExitCode;

#[tokio::main]
async fn main() -> ExitCode {
    if std::env::args_os().len() != 1 {
        print_error(
            "Demo 1 takes no arguments; it uses the existing default provider configuration.",
        );
        return ExitCode::FAILURE;
    }
    let (provider, model) = match load_demo_provider() {
        Ok(configured) => configured,
        Err(_) => {
            // Provider construction errors can contain configuration/credentials.
            print_error("Could not load the default D1 provider; check its JSON, model list, environment and absence of request_params overrides.");
            return ExitCode::FAILURE;
        }
    };
    demo::start();
    let report = run_demo(
        provider.as_ref(),
        &model,
        tokio::signal::ctrl_c(),
        demo::event,
    )
    .await;
    demo::finish(&report);
    match &report.stop {
        StopReason::Completed => ExitCode::SUCCESS,
        StopReason::Cancelled => ExitCode::from(130),
        StopReason::Failed(reason) => {
            print_error(&format!("Demo 1 failed: {reason}"));
            ExitCode::FAILURE
        }
        _ => ExitCode::FAILURE,
    }
}
