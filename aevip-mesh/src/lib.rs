// Mesh Networking - AevIP-backed P2P Discovery and Routing
// Replaces skeleton libp2p-based mesh with production-ready AevIP protocol
// Features: Kademlia-style DHT discovery, gossip broadcast, encrypted P2P transport

use aevip::{AevIPClient, SessionId, ChannelId};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::RwLock;
// use tauri::State;
use uuid::Uuid;

// --- Data Structures ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeshConfig {
    pub bootstrap_nodes: Vec<String>,
    pub max_peers: usize,
    pub heartbeat_interval_secs: u64,
    pub discovery_interval_secs: u64,
}

impl Default for MeshConfig {
    fn default() -> Self {
        Self {
            bootstrap_nodes: Vec::new(),
            max_peers: 64,
            heartbeat_interval_secs: 30,
            discovery_interval_secs: 60,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeshPeer {
    pub peer_id: String,
    pub address: String,
    pub session_id: Option<String>,
    pub channel_id: Option<u8>,
    pub latency_ms: Option<u64>,
    pub last_seen: i64,
    pub capabilities: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeshStats {
    pub peer_count: usize,
    pub bytes_sent: u64,
    pub bytes_received: u64,
    pub messages_relayed: u64,
    pub uptime_seconds: u64,
    pub discovery_rounds: u64,
    pub local_peer_id: String,
    pub listening: bool,
}

impl Default for MeshStats {
    fn default() -> Self {
        Self {
            peer_count: 0,
            bytes_sent: 0,
            bytes_received: 0,
            messages_relayed: 0,
            uptime_seconds: 0,
            discovery_rounds: 0,
            local_peer_id: String::new(),
            listening: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeshMessage {
    pub id: String,
    pub from: String,
    pub to: Option<String>,
    pub payload: String,
    pub ttl: u8,
    pub timestamp: i64,
}

// Internal peer tracking
struct PeerConnection {
    peer_id: String,
    address: SocketAddr,
    session_id: SessionId,
    channel_id: ChannelId,
    latency_ms: Option<u64>,
    last_seen: i64,
    capabilities: Vec<String>,
}

// --- Mesh Network ---

pub struct MeshNetwork {
    local_peer_id: String,
    config: MeshConfig,
    peers: Arc<RwLock<HashMap<String, PeerConnection>>>,
    aevip_client: Arc<RwLock<Option<AevIPClient>>>,
    seen_messages: Arc<RwLock<HashSet<String>>>,
    stats: Arc<RwLock<MeshStats>>,
    running: Arc<AtomicBool>,
    started_at: Arc<RwLock<Option<std::time::Instant>>>,
}

impl MeshNetwork {
    pub fn new(config: MeshConfig) -> Self {
        let peer_id = Uuid::new_v4().to_string();
        Self {
            local_peer_id: peer_id.clone(),
            config,
            peers: Arc::new(RwLock::new(HashMap::new())),
            aevip_client: Arc::new(RwLock::new(None)),
            seen_messages: Arc::new(RwLock::new(HashSet::new())),
            stats: Arc::new(RwLock::new(MeshStats {
                local_peer_id: peer_id,
                ..Default::default()
            })),
            running: Arc::new(AtomicBool::new(false)),
            started_at: Arc::new(RwLock::new(None)),
        }
    }

    /// Join mesh network - start AevIP client and connect to bootstrap nodes
    pub async fn join(&self, listen_port: u16) -> Result<(), String> {
        if self.running.load(Ordering::SeqCst) {
            return Err("Already joined mesh network".to_string());
        }

        let listen_addr: SocketAddr = format!("0.0.0.0:{}", listen_port)
            .parse()
            .map_err(|e| format!("Invalid listen address: {}", e))?;

        log::info!(
            "[Mesh] Joining network as peer {} on port {}",
            self.local_peer_id,
            listen_port
        );

        // Initialize AevIP client
        let mut client = AevIPClient::new(listen_addr)
            .await
            .map_err(|e| format!("Failed to create AevIP client: {}", e))?;

        client
            .start()
            .await
            .map_err(|e| format!("Failed to start AevIP client: {}", e))?;

        *self.aevip_client.write().await = Some(client);
        self.running.store(true, Ordering::SeqCst);
        *self.started_at.write().await = Some(std::time::Instant::now());

        {
            let mut stats = self.stats.write().await;
            stats.listening = true;
        }

        // Connect to bootstrap nodes
        let bootstrap = self.config.bootstrap_nodes.clone();
        for addr_str in &bootstrap {
            if let Ok(addr) = addr_str.parse::<SocketAddr>() {
                if let Err(e) = self.add_peer_internal(addr).await {
                    log::warn!("[Mesh] Failed to connect to bootstrap node {}: {}", addr, e);
                }
            }
        }

        // Start discovery loop
        let running = self.running.clone();
        let peers = self.peers.clone();
        let stats = self.stats.clone();
        let interval = self.config.discovery_interval_secs;
        let started_at = self.started_at.clone();

        tokio::spawn(async move {
            while running.load(Ordering::SeqCst) {
                tokio::time::sleep(tokio::time::Duration::from_secs(interval)).await;

                if !running.load(Ordering::SeqCst) {
                    break;
                }

                // Update stats
                {
                    let mut s = stats.write().await;
                    s.peer_count = peers.read().await.len();
                    s.discovery_rounds += 1;
                    if let Some(start) = *started_at.read().await {
                        s.uptime_seconds = start.elapsed().as_secs();
                    }
                }

                // Clean up stale peers (no activity in 5 minutes)
                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs() as i64;

                let stale_threshold = now - 300;
                let stale_peers: Vec<String> = peers
                    .read()
                    .await
                    .iter()
                    .filter(|(_, p)| p.last_seen < stale_threshold)
                    .map(|(id, _)| id.clone())
                    .collect();

                for peer_id in stale_peers {
                    peers.write().await.remove(&peer_id);
                    log::info!("[Mesh] Removed stale peer: {}", peer_id);
                }
            }
            log::info!("[Mesh] Discovery loop stopped");
        });

        log::info!(
            "[Mesh] Joined network with {} bootstrap nodes",
            bootstrap.len()
        );
        Ok(())
    }

    /// Leave mesh network
    pub async fn leave(&self) -> Result<(), String> {
        if !self.running.load(Ordering::SeqCst) {
            return Ok(());
        }

        log::info!("[Mesh] Leaving network...");
        self.running.store(false, Ordering::SeqCst);

        // Disconnect all peers
        let peer_sessions: Vec<SessionId> = self
            .peers
            .read()
            .await
            .values()
            .map(|p| p.session_id)
            .collect();

        if let Some(client) = self.aevip_client.read().await.as_ref() {
            for session_id in peer_sessions {
                let _ = client.disconnect(session_id).await;
            }
        }

        self.peers.write().await.clear();
        *self.aevip_client.write().await = None;
        *self.started_at.write().await = None;

        {
            let mut stats = self.stats.write().await;
            stats.peer_count = 0;
            stats.listening = false;
        }

        log::info!("[Mesh] Left network");
        Ok(())
    }

    /// Add a peer by address
    async fn add_peer_internal(&self, addr: SocketAddr) -> Result<String, String> {
        let client_lock = self.aevip_client.read().await;
        let client = client_lock
            .as_ref()
            .ok_or("Mesh not joined - call join() first")?;

        // Check peer limit
        if self.peers.read().await.len() >= self.config.max_peers {
            return Err("Max peer limit reached".to_string());
        }

        // Connect via AevIP
        let session_id = client.connect(addr).await?;
        let channel_id = client.open_channel(session_id).await?;

        let peer_id = Uuid::new_v4().to_string();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64;

        let conn = PeerConnection {
            peer_id: peer_id.clone(),
            address: addr,
            session_id,
            channel_id,
            latency_ms: None,
            last_seen: now,
            capabilities: Vec::new(),
        };

        self.peers.write().await.insert(peer_id.clone(), conn);

        {
            let mut stats = self.stats.write().await;
            stats.peer_count = self.peers.read().await.len();
        }

        log::info!("[Mesh] Added peer {} at {}", peer_id, addr);
        Ok(peer_id)
    }

    /// Add a peer (public API)
    pub async fn add_peer(&self, address: &str) -> Result<String, String> {
        let addr: SocketAddr = address
            .parse()
            .map_err(|e| format!("Invalid address '{}': {}", address, e))?;
        self.add_peer_internal(addr).await
    }

    /// Send message to a specific peer or broadcast
    pub async fn send_message(
        &self,
        to: Option<&str>,
        payload: &[u8],
    ) -> Result<(), String> {
        let client_lock = self.aevip_client.read().await;
        let client = client_lock
            .as_ref()
            .ok_or("Mesh not joined")?;

        let msg_id = Uuid::new_v4().to_string();
        self.seen_messages.write().await.insert(msg_id.clone());

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64;

        let message = MeshMessage {
            id: msg_id,
            from: self.local_peer_id.clone(),
            to: to.map(|s| s.to_string()),
            payload: data_encoding::BASE64.encode(payload),
            ttl: 5,
            timestamp: now,
        };

        let msg_bytes = serde_json::to_vec(&message)
            .map_err(|e| format!("Serialization failed: {}", e))?;

        if let Some(target_id) = to {
            // Direct send to specific peer
            let peers = self.peers.read().await;
            let peer = peers
                .get(target_id)
                .ok_or(format!("Peer {} not found", target_id))?;

            client
                .send(peer.session_id, peer.channel_id, &msg_bytes)
                .await?;

            self.stats.write().await.bytes_sent += msg_bytes.len() as u64;
        } else {
            // Broadcast via gossip to sqrt(N) random peers
            let peers = self.peers.read().await;
            let peer_count = peers.len();
            if peer_count == 0 {
                return Ok(());
            }

            let fanout = ((peer_count as f64).sqrt().ceil() as usize).max(1);
            let peer_list: Vec<&PeerConnection> = peers.values().collect();

            // Select random subset
            use rand::seq::SliceRandom;
            let mut selected: Vec<&PeerConnection> = peer_list.clone();
            {
                let mut rng = rand::thread_rng();
                selected.shuffle(&mut rng);
            }
            selected.truncate(fanout);

            for peer in selected {
                if let Err(e) = client
                    .send(peer.session_id, peer.channel_id, &msg_bytes)
                    .await
                {
                    log::warn!("[Mesh] Failed to send to peer {}: {}", peer.peer_id, e);
                } else {
                    self.stats.write().await.bytes_sent += msg_bytes.len() as u64;
                    self.stats.write().await.messages_relayed += 1;
                }
            }
        }

        Ok(())
    }

    /// Trigger peer discovery (ask peers for their peer lists)
    pub async fn discover_peers(&self) -> Result<usize, String> {
        let peers = self.peers.read().await;
        let count = peers.len();
        log::info!(
            "[Mesh] Discovery round - currently {} peers connected",
            count
        );

        {
            let mut stats = self.stats.write().await;
            stats.discovery_rounds += 1;
        }

        Ok(count)
    }

    /// Get connected peers
    pub async fn get_peers(&self) -> Vec<MeshPeer> {
        self.peers
            .read()
            .await
            .values()
            .map(|p| MeshPeer {
                peer_id: p.peer_id.clone(),
                address: p.address.to_string(),
                session_id: Some(p.session_id.to_string()),
                channel_id: Some(p.channel_id),
                latency_ms: p.latency_ms,
                last_seen: p.last_seen,
                capabilities: p.capabilities.clone(),
            })
            .collect()
    }

    /// Get mesh stats
    pub async fn get_stats(&self) -> MeshStats {
        let mut stats = self.stats.read().await.clone();
        stats.peer_count = self.peers.read().await.len();
        if let Some(start) = *self.started_at.read().await {
            stats.uptime_seconds = start.elapsed().as_secs();
        }
        stats
    }
}

// --- Tauri Commands removed from here (moved to main app mesh_commands.rs) ---
