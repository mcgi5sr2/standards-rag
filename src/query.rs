use anyhow::Result;
use crate::config::Config;
use crate::{embeddings, ollama, store};

pub async fn run(cfg: &Config, question: &str) -> Result<()> {
    // 1. Embed the question using the same model used at ingest time
    let mut embedder = embeddings::Embedder::new()?;
    let mut query_vectors = embedder.embed(vec![question.to_string()])?;
    let query_vector = query_vectors.remove(0);

    // 2. Search Qdrant for the top-5 most relevant chunks
    let store = store::VectorStore::new(&cfg.qdrant_url, &cfg.collection_name).await?;
    let results = store.search(query_vector, 5).await?;

    if results.is_empty() {
        println!("No relevant context found. Try ingesting some PDFs first.");
        return Ok(());
    }

    // 3. Send context + question to Ollama and print the answer
    println!("Asking {} ...\n", cfg.ollama_model);
    let answer = ollama::ask(
        &cfg.ollama_url,
        &cfg.ollama_model,
        question,
        &results,
    ).await?;

    println!("{answer}");

    // 4. Print sources so the user can verify
    println!("\n--- Sources ---");
    for r in &results {
        println!("  [{:.2}] {} — {}", r.score, r.source, r.section);
    }

    Ok(())
}
