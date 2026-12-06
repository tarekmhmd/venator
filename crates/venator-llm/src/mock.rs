//! Deterministic LLM mock used by tests and the UI stub.

use venator_core::config::LlmConfig;
use venator_core::error::Result;
use venator_core::progress::{ProgressEvent, ProgressSink, Stage};
use venator_core::traits::Llm;
use venator_core::Cancel;

/// LLM that echoes the first line of the prompt with a fixed prefix.
#[derive(Debug, Clone)]
pub struct MockLlm {
    /// Prefix prepended to the echoed prompt.
    pub prefix: String,
}

impl Default for MockLlm {
    fn default() -> Self {
        Self {
            prefix: "Mock answer".to_owned(),
        }
    }
}

impl MockLlm {
    /// Create a mock with a custom prefix.
    pub fn new(prefix: impl Into<String>) -> Self {
        Self {
            prefix: prefix.into(),
        }
    }
}

impl Llm for MockLlm {
    fn name(&self) -> &str {
        "mock-llm"
    }

    fn complete(
        &self,
        prompt: &str,
        _config: &LlmConfig,
        progress: &ProgressSink<'_>,
        cancel: &Cancel,
        on_token: &mut dyn FnMut(&str),
    ) -> Result<String> {
        cancel.check()?;
        progress(ProgressEvent::Stage { stage: Stage::Llm });

        let first_line = prompt.lines().next().unwrap_or_default().trim();
        let answer = format!("{}: {first_line}", self.prefix);

        for token in answer.split_inclusive(' ') {
            cancel.check()?;
            on_token(token);
        }

        progress(ProgressEvent::Progress {
            stage: Stage::Llm,
            done: answer.len() as u64,
            total: Some(answer.len() as u64),
        });

        Ok(answer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[test]
    fn streams_the_same_text_it_returns() {
        let streamed = Mutex::new(String::new());
        let answer = MockLlm::default()
            .complete(
                "first line\nsecond line",
                &LlmConfig::default(),
                &venator_core::progress::noop_progress,
                &Cancel::new(),
                &mut |token| {
                    if let Ok(mut guard) = streamed.lock() {
                        guard.push_str(token);
                    }
                },
            )
            .expect("complete");

        assert_eq!(answer, "Mock answer: first line");
        assert_eq!(streamed.lock().expect("lock").as_str(), answer);
    }

    #[test]
    fn reports_progress() {
        let events = Mutex::new(Vec::new());
        let sink = |event: ProgressEvent| {
            if let Ok(mut guard) = events.lock() {
                guard.push(event);
            }
        };
        MockLlm::default()
            .complete(
                "hello",
                &LlmConfig::default(),
                &sink,
                &Cancel::new(),
                &mut |_| {},
            )
            .expect("complete");
        let guard = events.lock().expect("events lock");
        assert_eq!(guard.len(), 2);
        assert!(matches!(
            guard.first(),
            Some(ProgressEvent::Stage { stage: Stage::Llm })
        ));
    }

    #[test]
    fn honours_cancellation() {
        let cancel = Cancel::new();
        cancel.cancel();
        let err = MockLlm::default()
            .complete(
                "hello",
                &LlmConfig::default(),
                &venator_core::progress::noop_progress,
                &cancel,
                &mut |_| {},
            )
            .expect_err("must fail");
        assert!(err.is_cancelled());
    }
}
