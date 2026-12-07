//! SigmaOS-tools-fivetran — connector batch-sync validation CLI.
//!
//! Commands:
//!   sync --table T --require f1,f2 <records.json>
//!        records.json: [{"id":"...","fields":{"k":"v",...}}, ...]
//!        prints synced/rejected counts via the real sync_batch()

use serde::Deserialize;
use std::collections::HashMap;
use std::process::ExitCode;
use SigmaOS_tools_fivetran::{FivetranConnector, FivetranRecord};

#[derive(Deserialize)]
struct InRecord {
    id: String,
    #[serde(default)]
    fields: HashMap<String, String>,
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) != Some("sync") || args.len() < 2 {
        eprintln!("usage: fivetran sync --table T --require f1,f2 <records.json>");
        return ExitCode::from(2);
    }
    let mut table = None;
    let mut required: Vec<String> = Vec::new();
    let mut file = None;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--table" => {
                table = args.get(i + 1).cloned();
                i += 1;
            }
            "--require" => {
                if let Some(r) = args.get(i + 1) {
                    required = r.split(',').map(|s| s.trim().to_string()).collect();
                }
                i += 1;
            }
            other if !other.starts_with('-') => file = Some(other.to_string()),
            other => {
                eprintln!("unexpected arg: {other}");
                return ExitCode::from(2);
            }
        }
        i += 1;
    }
    let (Some(table), Some(file)) = (table, file) else {
        eprintln!("sync needs --table T and a records.json file");
        return ExitCode::from(2);
    };
    let text = match std::fs::read_to_string(&file) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error reading {file}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let input: Vec<InRecord> = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("bad JSON: {e}");
            return ExitCode::FAILURE;
        }
    };
    let req_refs: Vec<&str> = required.iter().map(String::as_str).collect();
    let connector = FivetranConnector::new(&table, req_refs);
    let records: Vec<FivetranRecord> = input
        .into_iter()
        .map(|r| FivetranRecord {
            id: r.id,
            fields: r.fields,
        })
        .collect();
    let result = connector.sync_batch(records);
    println!(
        "table={} synced={} rejected={}",
        connector.destination_table, result.synced_count, result.rejected_count
    );
    ExitCode::SUCCESS
}
