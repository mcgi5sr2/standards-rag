use regex::Regex;

pub struct Chunk {
    pub source: String, // which PDF is the source
    pub section: String, // nearest section heading
    pub text: String, // the chunk content
}

pub fn chunk_text(source: &str, text: &str, chunk_size: usize, overlap: usize) -> Vec<Chunk> {
    let section_re = Regex::new(
        r"(?i)^(\d+[\.\d]*\s+\w|\bsection\b|\bchapter\b|\bappendix\b)"
    ).unwrap();

    let mut chunks: Vec<Chunk> = Vec::new();
    let mut current_section = String::from("preamble");
    let mut words: Vec<&str> = Vec::new();

    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() { continue; }

        if section_re.is_match(trimmed) {
            //flush accumulated words before new section
            if !words.is_empty() {
                chunks.push(make_chunk(source, &current_section, &words));
                let start = words.len().saturating_sub(overlap);
                words = words[start..].to_vec();
            }
            current_section = trimmed.to_string();
        }

        words.extend(trimmed.split_whitespace());

        while words.len() >= chunk_size {
            chunks.push(make_chunk(source, &current_section, &words[..chunk_size]));
            words = words[chunk_size - overlap..].to_vec();
        }
    }

    if !words.is_empty() {
        chunks.push(make_chunk(source, &current_section, &words));
    }

    chunks
}

fn make_chunk(source: &str, section: &str, words: &[&str]) -> Chunk{
    Chunk {
        source: source.to_string(),
        section: section.to_string(),
        text: words.join(" "),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_text_produces_no_chunks() {
        let results = chunk_text("test.pdf", "", 10, 2);
        assert!(results.is_empty());
    }

    #[test]
    fn short_text_is_single_chunk() {
        let result = chunk_text("test.pdf", "hello world", 10, 2);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].text, "hello world");
    }

    #[test]
    fn overlap_carries_words_forward() {
        let text = "a b c d e f g h i j k l m n o p";
        let chunks = chunk_text("test.pdf", text, 8, 2);
        assert!(chunks.len() >= 2);
        let first: Vec<&str> = chunks[0].text.split_whitespace().collect();
        let second: Vec<&str> = chunks[1].text.split_whitespace().collect();
        // last 2 words of chunk 0 should be first 2 words of chunk 1
        assert_eq!(&first[first.len() - 2..], &second[..2]);
    }

    #[test]
    fn section_header_is_captured() {
        let text = "1.1 Introduction\nSome intro text here.\n2.1 Scope\nScope text here.";
        let chunks = chunk_text("test.pdf", text, 100, 5);
        assert!(chunks.iter().any(|c| c.section.contains("1.1")));
    }
}
