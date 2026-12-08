use std::sync::{Arc, Mutex};
use venator_core::config::LlmConfig;
use venator_core::progress::ProgressEvent;
use venator_core::traits::Llm;
use venator_core::Cancel;
use venator_llm::LlamaLlm;

#[test]
#[ignore = "requires local GGUF model"]
fn real_qwen_cancel_stops() {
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
        max_tokens: 256,
        temperature: 0.2,
        context_tokens: 1024,
    };
    let cancel = Cancel::new();
    let cancel2 = cancel.clone();
    let progress: &venator_core::progress::ProgressSink<'_> = &|_e: ProgressEvent| {};
    let count = Arc::new(Mutex::new(0usize));
    let count2 = count.clone();
    let mut on_token = move |_t: &str| {
        let mut c = count2.lock().unwrap();
        *c += 1;
        if *c >= 3 {
            cancel2.cancel();
        }
    };
    let err = llm
        .complete(
            "Write a long story about a dragon.",
            &cfg,
            &progress,
            &cancel,
            &mut on_token,
        )
        .unwrap_err();
    eprintln!("CANCEL_ERR={err}");
    eprintln!("TOKENS_BEFORE_CANCEL={}", *count.lock().unwrap());
    assert!(err.is_cancelled());
}
