use anyhow::{Context, Result};
use std::path::Path;
use walkdir::WalkDir;

pub struct PdfFile {
    pub path: String,
    pub text: String,
}

pub fn extract_all(pdf_dir: &Path) -> Result<Vec<PdfFile>> {
    let mut results = Vec::new();

    for entry in WalkDir::new(pdf_dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("pdf"))
        {
            let path = entry.path();
            let text = pdf_extract::extract_text(path)
                .with_context(|| format!("failed to extract text from {}", path.display()))?;

            results.push(PdfFile {
                path: path.display().to_string(),
                text,
            });
        }

        Ok(results)
}