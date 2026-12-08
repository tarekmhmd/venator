use std::sync::{Arc, Mutex};

use venator_core::config::LlmConfig;
use venator_core::progress::ProgressEvent;
use venator_core::traits::Llm;
use venator_core::Cancel;
use venator_llm::LlamaLlm;

#[test]
#[ignore = "requires local GGUF model"]
fn real_qwen_generates_text() {
    let model = std::env::var("VENATOR_QWEN_MODEL").unwrap_or_else(|_| {
        r"G:\My Drive\VENATOR\07_MODEL_CACHE\qwen2.5-1.5b-instruct-q4_0.gguf".to_string()
    });
    if !std::path::Path::new(&model).exists() {
        eprintln!("skip: model missing");
        return;
    }
    let llm = LlamaLlm::new(model).with_n_ctx(1024);
    let cfg = LlmConfig {
        model_path: None,
        enabled: true,
        max_tokens: 64,
        temperature: 0.2,
        context_tokens: 1024,
    };
    let cancel = Cancel::new();
    let progress: &venator_core::progress::ProgressSink<'_> = &|_e: ProgressEvent| {};
    let tokens: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let tokens2 = tokens.clone();
    let mut on_token = |t: &str| {
        tokens2.lock().unwrap().push(t.to_string());
    };
    let out = llm
        .complete(
            "Say hello in one short sentence.",
            &cfg,
            &progress,
            &cancel,
            &mut on_token,
        )
        .expect("inference");
    let streamed = tokens.lock().unwrap().join("");
    eprintln!("STREAMED_CHARS={}", streamed.chars().count());
    eprintln!("OUT={out}");
    assert!(!out.trim().is_empty());
    assert!(!tokens.lock().unwrap().is_empty());
}
