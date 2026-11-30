//! D6 adds scoped, acknowledged tracing without changing the inherited tutor.
mod telemetry;

pub(crate) use telemetry::{messages, record, request, scope, Trace};

mod storage;
pub(crate) use storage::record_path;

#[cfg(test)]
mod integration_tests;
