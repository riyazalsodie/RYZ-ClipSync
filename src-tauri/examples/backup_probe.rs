use std::collections::BTreeMap;

use ryz_clipsync_lib::backup;
use ryz_clipsync_lib::model::{ClipItem, Settings};

fn main() {
    let mut args = std::env::args().skip(1);
    let command = args.next().unwrap_or_default();

    if command == "decrypt" {
        let path = args.next().expect("path");
        let password = args.next().unwrap_or_default();
        let raw = std::fs::read_to_string(path).expect("read container");
        match backup::read_payload(&raw, &password) {
            Ok(payload) => println!(
                "RUST DECRYPT OK items={} images={} first={:?}",
                payload.history.len(),
                payload.images.len(),
                payload.history.first().and_then(|item| item.text.clone())
            ),
            Err(error) => {
                eprintln!("RUST DECRYPT FAIL {error}");
                std::process::exit(1);
            }
        }
        return;
    }

    let path = command;
    let history = vec![ClipItem {
        kind: "text".to_string(),
        text: Some("rust says hello".to_string()),
        timestamp: 1_700_000_000_000,
        ..Default::default()
    }];
    let container = backup::build_container(
        &history,
        &Settings::default(),
        BTreeMap::new(),
        true,
        "interop-pass",
    )
    .expect("container");
    std::fs::write(path, serde_json::to_string_pretty(&container).unwrap()).expect("write");
    println!("RUST ENCRYPT OK");
}
