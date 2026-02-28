use anyhow::Result;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use crate::store::SearchResult;

#[derive(Serialize)]
struct OllamaRequest<'a> {
    model: &'a str,
    prompt: String,
    stream: bool,
}

#[derive(Deserialize)]
struct OllamaResponse {
    response: String,
}

pub async fn ask(
    url: &str,
    model: &str,
    question: &str,
    context: &[SearchResult],
) -> Result<String> {
    let context_text: String = context
        .iter()
        .map(|r| format!("[{}] {}\n{}", r.source, r.section, r.text))
        .collect::<Vec<_>>()
        .join("\n\n---\n\n");

    let prompt = format!(
        "You are an expert in engineering codes and standards.\n\
         Answer the following question using only the provided context.\n\
         If the answer is not in the context, say so.\n\n\
         Context:\n{context_text}\n\n\
         Question: {question}"
    );

    let response = Client::new()
        .post(format!("{url}/api/generate"))
        .json(&OllamaRequest { model, prompt, stream: false })
        .send()
        .await?
        .json::<OllamaResponse>()
        .await?;

    Ok(response.response)
}
