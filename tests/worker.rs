use database_domain::{ConnectionProfile, EngineKind};
use kosh_driver_clickhouse::open;
use std::{
    io::Write,
    process::{Command, Stdio},
};

#[tokio::test]
async fn rejects_foreign_profiles() {
    let profile = ConnectionProfile::new("foreign", EngineKind::External("unrelated".into()));
    assert!(open(&profile).await.is_err());
}

#[test]
fn one_reply_per_request_before_login() -> anyhow::Result<()> {
    let mut worker = Command::new(env!("CARGO_BIN_EXE_kosh-driver-clickhouse"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut input = worker.stdin.take().unwrap();
    input.write_all(b"{\"id\":17,\"method\":\"Ping\"}\n")?;
    drop(input);
    let out = worker.wait_with_output()?;
    assert!(out.status.success());
    assert!(out.stdout.len() < 1024);
    let reply: serde_json::Value = serde_json::from_slice(&out.stdout)?;
    assert_eq!(reply["id"], 17);
    assert_eq!(reply["ok"], false);
    assert_eq!(reply["error"], "Connect first");
    Ok(())
}
