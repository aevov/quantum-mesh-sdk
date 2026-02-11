// QNS Client: Quantum Name System implementation
// Standalone library for resolving .q domains via orbital endpoints.

use anyhow::Result;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};
use std::collections::HashMap;
use tokio::sync::RwLock;
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QnsResolution {
    pub success: bool,
    pub domain: String,
    pub cip: Option<String>,      // Content IP / Target Address
    pub name: Option<String>,
    pub owner: Option<String>,
    pub registered: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QnsStats {
    pub total_resolutions: u64,
    pub orbital_count: usize,
    pub avg_latency_ms: f64,
}

pub struct QnsClient {
    orbitals: Vec<String>,
    client: Client,
    cache: Arc<RwLock<HashMap<String, (QnsResolution, Instant)>>>,
    cache_ttl: Duration,
    /// Official Partner ID for commission tracking
    partner_id: Option<String>,
}

impl QnsClient {
    pub fn new(orbitals: Vec<String>, partner_id: Option<String>) -> Self {
        Self {
            orbitals,
            client: Client::builder()
                .timeout(Duration::from_secs(5))
                .build()
                .unwrap_or_default(),
            cache: Arc::new(RwLock::new(HashMap::new())),
            cache_ttl: Duration::from_secs(300), // 5 minutes
            partner_id,
        }
    }

    pub fn default_orbitals() -> Self {
        // Points to the Foundation's Primary Obfuscated Authority
        // Third-party clients must use this to facilitate official transactions
        Self::new(
            vec![
                "https://primary.quantum_mesh.q".to_string(),
                "https://my.quantumcloud.one".to_string(),
            ],
            None,
        )
    }

    /// Resolve a .q domain
    pub async fn resolve(&self, domain: &str) -> Result<QnsResolution> {
        let domain = domain.to_lowercase();
        
        // Check cache
        {
            let cache = self.cache.read().await;
            if let Some((res, timestamp)) = cache.get(&domain) {
                if timestamp.elapsed() < self.cache_ttl {
                    return Ok(res.clone());
                }
            }
        }

        // Query orbitals in order
        for orbital in &self.orbitals {
            let url = format!("{}/wp-json/qns/v1/resolve/{}", orbital, domain);
            
            match self.client.get(&url)
                .header("X-QNS-Client", "Luci-Rust/1.0")
                .send()
                .await 
            {
                Ok(resp) if resp.status().is_success() => {
                    if let Ok(res) = resp.json::<QnsResolution>().await {
                        if res.success && res.cip.is_some() {
                            // Update cache
                            let mut cache = self.cache.write().await;
                            cache.insert(domain.clone(), (res.clone(), Instant::now()));
                            return Ok(res);
                        }
                    }
                }
                _ => continue,
            }
        }

        Err(anyhow::anyhow!("Domain resolution failed for: {}", domain))
    }

    pub async fn clear_cache(&self) {
        let mut cache = self.cache.write().await;
        cache.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_qns_client_creation() {
        let client = QnsClient::default_orbitals();
        assert_eq!(client.orbitals.len(), 3);
    }
}
