//! Shared offline fixtures: scripted provider replies and disposable learner records.

use std::{
    collections::VecDeque,
    fs,
    path::PathBuf,
    sync::{
        atomic::{AtomicU64, Ordering},
        Mutex,
    },
    time::{SystemTime, UNIX_EPOCH},
};

use async_trait::async_trait;
use oi_kit_provider_types::{
    base::{stream_from_single_message, MessageStream, Provider},
    conversation::{
        message::Message,
        token_usage::{ProviderUsage, Usage},
    },
    errors::ProviderError,
    model::ModelConfig,
};
use rmcp::model::Tool;

#[derive(Clone)]
pub struct CapturedRequest {
    pub system: String,
    pub messages: Vec<Message>,
    pub tools: Vec<Tool>,
}

pub(crate) struct StubProvider {
    pub requests: Mutex<Vec<CapturedRequest>>,
    responses: Mutex<VecDeque<(Message, Option<&'static str>)>>,
}

impl StubProvider {
    pub(crate) fn new(responses: Vec<(Message, Option<&'static str>)>) -> Self {
        Self {
            requests: Mutex::new(Vec::new()),
            responses: Mutex::new(responses.into()),
        }
    }
}

#[async_trait]
impl Provider for StubProvider {
    fn get_name(&self) -> &str {
        "offline-fixture"
    }

    async fn stream(
        &self,
        _model: &ModelConfig,
        system: &str,
        messages: &[Message],
        tools: &[Tool],
    ) -> Result<MessageStream, ProviderError> {
        self.requests
            .lock()
            .expect("request lock")
            .push(CapturedRequest {
                system: system.to_owned(),
                messages: messages.to_vec(),
                tools: tools.to_vec(),
            });
        let (message, finish) = self
            .responses
            .lock()
            .expect("response lock")
            .pop_front()
            .expect("unexpected inference: no fixture response remains");
        let mut usage = ProviderUsage::new(self.get_name().to_owned(), Usage::default());
        if let Some(reason) = finish {
            usage = usage.with_finish_reasons(vec![reason.to_owned()]);
        }
        Ok(stream_from_single_message(message, usage))
    }
}

static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(0);

pub struct Fixture {
    directory: PathBuf,
    pub path: PathBuf,
}

impl Fixture {
    pub(crate) fn new(initial: Option<&str>) -> Self {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("fixture clock");
        let directory = std::env::temp_dir().join(format!(
            "day-trader-d4-shared-{}-{}-{}",
            std::process::id(),
            stamp.as_nanos(),
            NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed),
        ));
        fs::create_dir(&directory).expect("isolated fixture directory");
        let path = directory.join("learner-record.md");
        if let Some(text) = initial {
            fs::write(&path, text).expect("fixture learner record");
        }
        Self { directory, path }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.directory).expect("remove isolated fixture directory");
    }
}
