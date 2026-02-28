use anyhow::Result;
use indicatif::{ProgressBar, ProgressStyle};
use crate::config::Config;
use crate::{chunker, embeddings, pdf, store};

pub async fn run(cfg: &Config) -> Result<()> {
    // 1. Extract text from all PDFs
    println!("Scanning {} for PDFs...", cfg.pdf_dir.display());
    let pdf_files = pdf::extract_all(&cfg.pdf_dir)?;
    println!("Found {} PDFs", pdf_files.len());

    // 2. Chunk every PDF
    let mut all_chunks = Vec::new();
    for pdf_file in &pdf_files {
        let chunks = chunker::chunk_text(
            &pdf_file.path,
            &pdf_file.text,
            cfg.chunk_size,
            cfg.chunk_overlap,
        );
        all_chunks.extend(chunks);
    }
    println!("Created {} chunks", all_chunks.len());

    // 3. Initialise embedder and vector store
    let mut embedder = embeddings::Embedder::new()?;
    let store = store::VectorStore::new(&cfg.qdrant_url, &cfg.collection_name).await?;

    // 4. Embed and upsert in batches, showing a progress bar
    let batch_size = 64;
    let pb = ProgressBar::new(all_chunks.len() as u64);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{msg} [{bar:40}] {pos}/{len}")?
            .progress_chars("=> "),
    );
    pb.set_message("Ingesting");

    for batch in all_chunks.chunks(batch_size) {
        let texts: Vec<String> = batch.iter().map(|c| c.text.clone()).collect();
        let vectors = embedder.embed(texts)?;
        store.upsert(batch, vectors).await?;
        pb.inc(batch.len() as u64);
    }

    pb.finish_with_message("Done");
    println!("Ingested {} chunks into '{}'", all_chunks.len(), cfg.collection_name);
    Ok(())
}
