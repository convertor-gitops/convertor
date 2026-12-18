//! 用 `cargo run -q -p convertor-model --example capabilities` 查看当前三端原生能力。
use convertor_model::client::ClientType;
use serde_json::json;
use std::io::{self, Write};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let catalog = ClientType::ALL.map(|client| {
        json!({
            "client": client,
            "platforms": client.platforms(),
            "protocols": client.capabilities(),
        })
    });
    let mut out = io::stdout().lock();
    serde_json::to_writer_pretty(&mut out, &catalog)?;
    writeln!(out)?;
    Ok(())
}
