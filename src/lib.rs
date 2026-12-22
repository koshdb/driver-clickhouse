//! ClickHouse sessions for the Kosh driver protocol.
use anyhow::{Result, ensure};
use database_domain::{ConnectionProfile, EngineKind};
pub use database_drivers::{
    DatabaseSession, sample_playground_datasets, session_manager, spatial_and_type_codecs,
};
use std::sync::Arc;

pub mod clickhouse_driver;

/// Reject unrelated profiles before opening a file or contacting a server.
pub async fn open(profile: &ConnectionProfile) -> Result<Arc<dyn DatabaseSession>> {
    ensure!(
        matches!(profile.engine, EngineKind::ClickHouse),
        "Expected a ClickHouse profile"
    );
    session_manager::ensure_tls_crypto_provider();
    session_manager::open_with_idle(profile, |p| Box::pin(connect(p))).await
}

async fn connect(profile: &ConnectionProfile) -> Result<Arc<dyn DatabaseSession>> {
    let session = clickhouse_driver::ClickHouseSession::connect(profile).await?;
    Ok(Arc::new(session))
}
