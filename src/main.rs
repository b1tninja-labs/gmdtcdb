//! Command-line entry point for `gmdtcdb`: a read-only query over the DTC database.
//!
//! Every sub-command prints from the embedded dataset or converts a display code to/from its two
//! on-wire bytes. Nothing here opens a bus, sends a frame, or touches a vehicle.

use std::process::ExitCode;

use gmdtcdb::Database;
use gmdtcdb::cli;
use gmdtcdb::model::{self, Category};

const USAGE: &str = "\
usage: gmdtcdb <command> [args]
  get <CODE>              look up one DTC by display code (e.g. P0A7F)
  list [--category C]     list codes; C is powertrain|chassis|body|network
       [--in-17obdg01]    keep only codes documented in 17OBDG01
  counts                  dataset and source aggregate counts
  encode <CODE>           pack a display code to its two on-wire bytes (unverified format)
  decode <HEX>            unpack two on-wire bytes to a display code (e.g. 0a7f)";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

/// Dispatch one invocation, returning the text to print or an error message.
fn run(args: &[String]) -> Result<String, String> {
    let (command, rest) = args.split_first().ok_or_else(|| USAGE.to_owned())?;
    match command.as_str() {
        "get" => cmd_get(rest),
        "list" => cmd_list(rest),
        "counts" => Ok(cli::format_counts(&Database::load())),
        "encode" => cmd_encode(rest),
        "decode" => cmd_decode(rest),
        other => Err(format!("unknown command: {other:?}\n{USAGE}")),
    }
}

fn cmd_get(rest: &[String]) -> Result<String, String> {
    let code = rest.first().ok_or("get needs a DTC display code")?;
    let db = Database::load();
    if let Some(record) = db.get(code) {
        return Ok(cli::format_record(record));
    }
    match model::category_of(code) {
        Ok(category) => Ok(format!(
            "{}: not in the app DTC-name table ({category})",
            code.to_ascii_uppercase()
        )),
        Err(err) => Err(err.to_string()),
    }
}

fn cmd_list(rest: &[String]) -> Result<String, String> {
    let mut category: Option<Category> = None;
    let mut only_obdg01 = false;
    let mut i = 0;
    while i < rest.len() {
        match rest[i].as_str() {
            "--in-17obdg01" => only_obdg01 = true,
            "--category" => {
                let value = rest.get(i + 1).ok_or("--category needs a value")?;
                category = Some(parse_category(value)?);
                i += 1;
            }
            other => return Err(format!("unknown list option: {other:?}")),
        }
        i += 1;
    }
    Ok(cli::format_list(&Database::load(), category, only_obdg01))
}

fn parse_category(value: &str) -> Result<Category, String> {
    match value {
        "powertrain" => Ok(Category::Powertrain),
        "chassis" => Ok(Category::Chassis),
        "body" => Ok(Category::Body),
        "network" => Ok(Category::Network),
        other => Err(format!(
            "unknown category: {other:?} (powertrain|chassis|body|network)"
        )),
    }
}

fn cmd_encode(rest: &[String]) -> Result<String, String> {
    let code = rest.first().ok_or("encode needs a DTC display code")?;
    let bytes = model::encode(code).map_err(|e| e.to_string())?;
    Ok(format!("{:02x}{:02x}", bytes[0], bytes[1]))
}

fn cmd_decode(rest: &[String]) -> Result<String, String> {
    let hex = rest.first().ok_or("decode needs two hex bytes")?;
    let raw = decode_hex(hex)?;
    model::decode(&raw).map_err(|e| e.to_string())
}

fn decode_hex(hex: &str) -> Result<Vec<u8>, String> {
    let cleaned: String = hex.chars().filter(|c| !c.is_whitespace()).collect();
    if cleaned.len() % 2 != 0 {
        return Err(format!("not an even number of hex digits: {hex:?}"));
    }
    (0..cleaned.len())
        .step_by(2)
        .map(|i| {
            u8::from_str_radix(&cleaned[i..i + 2], 16).map_err(|_| format!("not hex: {hex:?}"))
        })
        .collect()
}
