use database_drivers::worker;
use kosh_driver_clickhouse::open;

#[tokio::main(flavor = "current_thread")]
async fn main() -> anyhow::Result<()> {
    worker::serve(|profile| Box::pin(open(profile)), None).await
}
