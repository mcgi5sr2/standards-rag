# standards-rag

A command-line RAG (Retrieval-Augmented Generation) tool for querying engineering codes and standards PDFs using local models — no cloud required.

Built with Rust as a learning project.

---

## How it works

1. **Ingest** — PDFs are extracted, split into overlapping section-aware chunks, embedded with a local ONNX model (fastembed), and stored in a Qdrant vector database.
2. **Query** — your question is embedded with the same model, the top-5 most semantically similar chunks are retrieved from Qdrant, and the question + context is sent to a local Ollama LLM which returns a grounded answer.

```
PDFs → extract text → chunk → embed → Qdrant
                                          ↑
question → embed ──────────────→ search ──┘ → Ollama → answer
```

---

## Prerequisites

### Qdrant (vector database)
```bash
docker run -p 6333:6333 -p 6334:6334 qdrant/qdrant
```

### Ollama (local LLM)
Install from [ollama.com](https://ollama.com), then:
```bash
ollama pull mistral
ollama serve
```

### Rust
Install from [rustup.rs](https://rustup.rs).

---

## Setup

```bash
git clone <repo>
cd standards-rag
```

Edit `config.toml` if needed (defaults shown):
```toml
pdf_dir          = "pdfs"
qdrant_url       = "http://localhost:6334"
collection_name  = "standards"
ollama_url       = "http://localhost:11434"
ollama_model     = "mistral"

# Optional overrides
# chunk_size    = 512
# chunk_overlap = 64
```

Drop your PDF files into the `pdfs/` directory.

---

## Usage

```bash
# Ingest all PDFs in pdfs/ into Qdrant
cargo run -- ingest

# Ask a question
cargo run -- query "what is the minimum rebar spacing for a concrete slab?"

# Use a different config file
cargo run -- --config /path/to/config.toml ingest
```

The first run will download the embedding model (~25 MB) and cache it locally.

---

## Project structure

```
src/
├── main.rs        — CLI entry point (clap: ingest / query subcommands)
├── config.rs      — Loads config.toml via serde
├── pdf.rs         — Walks pdf_dir, extracts text with pdf-extract
├── chunker.rs     — Section-aware sliding window chunker (with tests)
├── embeddings.rs  — Local embeddings via fastembed (AllMiniLML6V2, 384-dim)
├── store.rs       — Qdrant client: create collection, upsert, search
├── ollama.rs      — HTTP client for Ollama /api/generate
├── ingest.rs      — Ingest pipeline with progress bar
└── query.rs       — Query pipeline: embed → search → ask → print
```

---

## Key dependencies

| Crate | Purpose |
|---|---|
| `tokio` | Async runtime |
| `clap` | CLI argument parsing |
| `anyhow` | Ergonomic error handling |
| `serde` / `toml` | Config file parsing |
| `pdf-extract` | Pure-Rust PDF text extraction |
| `walkdir` | Recursive directory traversal |
| `fastembed` | Local ONNX embedding model |
| `qdrant-client` | Vector database client |
| `reqwest` | HTTP client for Ollama |
| `indicatif` | Progress bar |
