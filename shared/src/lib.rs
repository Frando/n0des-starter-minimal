use anyhow::Result;
use iroh::{protocol::Router, Endpoint, NodeId};

pub struct Node {
    router: Router,
}

impl Node {
    /// Spawns a new node with a random node_id
    pub async fn spawn() -> Result<Self> {
        let endpoint = iroh::endpoint::Endpoint::builder()
            .discovery_n0()
            .bind()
            .await?;

        Self::spawn_router(endpoint).await
    }

    async fn spawn_router(endpoint: Endpoint) -> Result<Self> {
        let router = Router::builder(endpoint).spawn();

        Ok(Self { router })
    }

    pub fn node_id(&self) -> NodeId {
        self.router.endpoint().node_id()
    }
}

#[cfg(feature = "n0des")]
pub mod n0des {
    pub use crate::Node as N0de;

    impl iroh_n0des::N0de for N0de {
        async fn spawn(endpoint: iroh::Endpoint) -> anyhow::Result<Self> {
            Self::spawn_router(endpoint).await
        }

        async fn shutdown(&mut self) -> anyhow::Result<()> {
            Ok(())
        }
    }
}
