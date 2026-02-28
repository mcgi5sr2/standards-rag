mod config;
mod pdf;
mod chunker;
mod embeddings;
mod store;
mod ollama;
mod ingest;
mod query;

use anyhow::Result;
use clap::{Parser, Subcommand};

// RAG tool for querying engineering codes and standards
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    // config file path
    #[arg(short, long, default_value = "config.toml")]
    config: String,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// pdfs into Qdrant
    Ingest,

    /// Query the vector store, retrieve return from Ollama
    Query {
        question: String,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let cfg = config::load(&cli.config)?;

    match cli.command {
        Command::Ingest => ingest::run(&cfg).await?,
        Command::Query { question} => query::run(&cfg, &question).await?,
    }

    Ok(())
}