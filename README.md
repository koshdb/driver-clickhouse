# ClickHouse for Kosh

[Adapter source](src/clickhouse_driver.rs) · [Shared driver SDK](https://github.com/koshdb/drivers/tree/8c46a0adecee861d50efb14f82a1d0bc1b1739ca) · [Registry](https://github.com/koshdb/registry)

This repository builds the ClickHouse adapter as a Rust library and a standalone executable. The HTTP driver requests bounded previews. Use an explicit limit on expensive aggregation queries.

## Build and test

Use stable Rust with edition 2024 support and a native toolchain. Tests run without production credentials.

~~~sh
cargo test --locked
cargo build --release --locked
printf '%s\n' '{"id":17,"method":"Ping"}' | target/release/kosh-driver-clickhouse
~~~

The process reads one JSON request per line on standard input. The sample returns request ID 17 with an error asking you to connect first. It never opens a database.

## Change the adapter

Edit [clickhouse_driver.rs](src/clickhouse_driver.rs) and add a test with a local fixture. The [entry point](src/lib.rs) selects the expected engine and the [worker](src/main.rs) uses the protocol pinned in Cargo.toml. Keep stdout reserved for replies. Exclude credentials, SQL text and customer data from logs.

The integration workspace imports reviewed revisions of the adapter module. The desktop accepts official executables by exact platform, version, size and SHA-256 digest from its release. Building locally or registering a source never changes a running application. To submit a separate driver, use your own GitHub namespace and follow the [registration guide](https://github.com/koshdb/registry/blob/main/CONTRIBUTING.md). A native program runs with your user permissions and receives the selected profile.

[Apache 2.0](LICENSE)
