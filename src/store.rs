use anyhow::Result;
use std::collections::HashMap;
use uuid::Uuid;
use qdrant_client::Qdrant;
use qdrant_client::qdrant::{
    CreateCollectionBuilder, Distance, UpsertPointsBuilder,
    PointStruct, SearchPointsBuilder, Value, VectorParamsBuilder,
    value::Kind,
};

use crate::chunker::Chunk;
use crate::embeddings::EMBEDDING_DIM;

pub struct VectorStore {
    client: Qdrant,
    collection: String,
}

pub struct SearchResult {
    pub text: String,
    pub source: String,
    pub section: String,
    pub score: f32,
}

impl VectorStore {
    pub async fn new(url: &str, collection: &str) -> Result<Self> {
        let client = Qdrant::from_url(url).build()?;

        if !client.collection_exists(collection).await? {
            client.create_collection(
                CreateCollectionBuilder::new(collection)
                    .vectors_config(VectorParamsBuilder::new(
                        EMBEDDING_DIM as u64,
                        Distance::Cosine,
                    ))
            ).await?;
        }

        Ok(Self { client, collection: collection.to_string() })
    }

    pub async fn upsert(&self, chunks: &[Chunk], vectors: Vec<Vec<f32>>) -> Result<()> {
        let points: Vec<PointStruct> = chunks
        .iter()
        .zip(vectors)
        .map(|(chunk, vec)| {
            let mut payload: HashMap<String, Value> = HashMap::new();
            payload.insert("text".into(), str_val(&chunk.text));
            payload.insert("source".into(), str_val(&chunk.source));
            payload.insert("section".into(), str_val(&chunk.section));
            PointStruct::new(Uuid::new_v4().to_string(), vec, payload)
        })
        .collect();

    self.client.upsert_points(
        UpsertPointsBuilder::new(&self.collection, points)
    ).await?;

    Ok(())
    }

    pub async fn search(&self, query_vector: Vec<f32>, top_k: u64) -> Result<Vec<SearchResult>> {
        let response = self.client.search_points(
            SearchPointsBuilder::new(&self.collection, query_vector, top_k)
                .with_payload(true)
        ).await?;

        let results = response.result.into_iter().map(|hit| {
            SearchResult {
                text: get_str(&hit.payload, "text"),
                source: get_str(&hit.payload, "source"),
                section: get_str(&hit.payload, "section"),
                score: hit.score,
            }
        }).collect();

        Ok(results)
    }
}

fn str_val(s: &str) -> Value {
    Value { kind: Some(Kind::StringValue(s.to_string())) }
}

fn get_str(payload: &HashMap<String, Value>, key: &str) -> String {
    payload.get(key)
        .and_then(|v| match &v.kind {
            Some(Kind::StringValue(s)) => Some(s.as_str()),
            _ => None,
        })
        .unwrap_or("")
        .to_string()
}