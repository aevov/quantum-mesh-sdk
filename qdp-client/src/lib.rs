// QDP Client: Quantum Data Protocol implementation
// Formally extracted from Q3 Storage for open-source modularity.

use anyhow::{Context, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::path::Path;
use tokio::fs;

/// QDP Storage client for quantum mesh
#[derive(Debug, Clone)]
pub struct QdpClient {
    orbital_url: String,
    api_key: String,
    client: Client,
}

/// QDP upload response (formerly Q3UploadResponse)
#[derive(Debug, Deserialize, Serialize)]
pub struct QdpUploadResponse {
    pub success: bool,
    pub cid: String,           // IPFS CID
    pub vault_id: String,      // QDP Vault ID (formerly vault_id)
    pub orbital: String,       // Which orbital stored it
    pub chunk_count: i32,      // Number of chunks
    pub total_size: u64,
    pub quantum_signature: String,
}

/// QDP metadata (formerly Q3Metadata)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QdpMetadata {
    pub cid: String,
    pub vault_id: String,
    pub uploaded_at: i64,
    pub uploader: String,
    pub mime_type: String,
    pub size_bytes: u64,
    pub orbital_replicas: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QdpMeshStats {
    pub total_files: u64,
    pub total_size_gb: f64,
    pub active_orbitals: u32,
    pub replication_factor: f32,
    pub avg_latency_ms: f32,
}

impl QdpClient {
    pub fn new(orbital_url: String, api_key: String) -> Self {
        Self {
            orbital_url,
            api_key,
            client: Client::new(),
        }
    }

    pub fn default_orbital() -> Self {
        Self::new(
            std::env::var("QDP_ORBITAL_ENDPOINT")
                .or_else(|_| std::env::var("Q3_ORBITAL_ENDPOINT"))
                .unwrap_or_else(|_| "https://primary.quantum_mesh.q".to_string()),
            std::env::var("QDP_API_KEY")
                .or_else(|_| std::env::var("Q3_API_KEY"))
                .unwrap_or_default(),
        )
    }

    pub async fn upload_file(&self, file_path: &Path) -> Result<QdpUploadResponse> {
        let file_bytes = fs::read(file_path).await
            .context("Failed to read file")?;
        
        let filename = file_path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown");

        self.upload_bytes(&file_bytes, filename).await
    }

    pub async fn upload_bytes(&self, data: &[u8], filename: &str) -> Result<QdpUploadResponse> {
        let url = format!("{}/wp-json/q3/v1/upload", self.orbital_url);
        
        let form = reqwest::multipart::Form::new()
            .part("file", reqwest::multipart::Part::bytes(data.to_vec())
                .file_name(filename.to_string()))
            .text("api_key", self.api_key.clone())
            .text("replicas", "3")
            .text("quantum_encrypt", "true");

        let response = self.client
            .post(&url)
            .multipart(form)
            .send()
            .await
            .context("Failed to upload via QDP")?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".into());
            return Err(anyhow::anyhow!("QDP upload failed: {}", error_text));
        }

        response.json::<QdpUploadResponse>().await
            .context("Failed to parse QDP response")
    }

    pub async fn download(&self, vault_id: &str) -> Result<Vec<u8>> {
        let url = format!("{}/wp-json/q3/v1/download/{}", self.orbital_url, vault_id);
        
        let response = self.client
            .get(&url)
            .header("X-Q3-API-Key", &self.api_key)
            .send()
            .await
            .context("Failed to fetch via QDP")?;

        if !response.status().is_success() {
            return Err(anyhow::anyhow!("QDP download failed"));
        }

        response.bytes().await
            .map(|b| b.to_vec())
            .context("Failed to read QDP content")
    }

    pub async fn get_metadata(&self, vault_id: &str) -> Result<QdpMetadata> {
        let url = format!("{}/wp-json/q3/v1/metadata/{}", self.orbital_url, vault_id);
        
        let response = self.client
            .get(&url)
            .header("X-Q3-API-Key", &self.api_key)
            .send()
            .await
            .context("Failed to get QDP metadata")?;

        response.json().await
            .context("Failed to parse metadata")
    }

    pub async fn delete(&self, vault_id: &str) -> Result<()> {
        let url = format!("{}/wp-json/q3/v1/delete/{}", self.orbital_url, vault_id);
        
        self.client
            .delete(&url)
            .header("X-Q3-API-Key", &self.api_key)
            .send()
            .await
            .context("Failed to delete via QDP")?;

        Ok(())
    }

    pub async fn list_files(&self, user_id: &str) -> Result<Vec<QdpMetadata>> {
        let url = format!("{}/wp-json/q3/v1/list/{}", self.orbital_url, user_id);
        
        let response = self.client
            .get(&url)
            .header("X-Q3-API-Key", &self.api_key)
            .send()
            .await
            .context("Failed to list QDP files")?;

        response.json().await
            .context("Failed to parse file list")
    }

    pub async fn get_mesh_stats(&self) -> Result<QdpMeshStats> {
        let url = format!("{}/wp-json/q3/v1/stats", self.orbital_url);
        
        let response = self.client
            .get(&url)
            .header("X-Q3-API-Key", &self.api_key)
            .send()
            .await
            .context("Failed to get QDP mesh stats")?;

        response.json().await
            .context("Failed to parse stats")
    }

    pub fn cdn_url(&self, vault_id: &str) -> String {
        format!("{}/q3-cdn/{}", self.orbital_url, vault_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_qdp_client_creation() {
        let client = QdpClient::new("https://test.q".to_string(), "key".to_string());
        assert_eq!(client.orbital_url, "https://test.q");
    }

    #[test]
    fn test_cdn_url() {
        let client = QdpClient::new("https://test.q".to_string(), "key".to_string());
        assert_eq!(client.cdn_url("123"), "https://test.q/q3-cdn/123");
    }
}
