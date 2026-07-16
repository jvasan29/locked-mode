use anyhow::{Context, Result};
use locked_mode_core::{Engine, Store};
use serde::{Deserialize, Serialize};
use std::{
    env,
    io::{Read, Write},
    path::PathBuf,
};

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
enum Request {
    GetActiveRules { owner_sid: Option<String> },
    SelectDomains { domains: Vec<String> },
    Ping,
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
enum Response {
    Pong,
    Saved,
    ActiveRules {
        sessions: Vec<locked_mode_core::Session>,
    },
    Error {
        message: String,
    },
}

fn main() -> Result<()> {
    let mut input = std::io::stdin().lock();
    let mut output = std::io::stdout().lock();
    loop {
        let mut size_bytes = [0_u8; 4];
        if input.read_exact(&mut size_bytes).is_err() {
            break;
        }
        let size = u32::from_le_bytes(size_bytes) as usize;
        if size > 1024 * 1024 {
            break;
        }
        let mut message = vec![0_u8; size];
        input.read_exact(&mut message)?;
        let response = match serde_json::from_slice::<Request>(&message) {
            Ok(Request::Ping) => Response::Pong,
            Ok(Request::GetActiveRules { owner_sid }) => {
                match active_rules(owner_sid.unwrap_or_else(owner_key)) {
                    Ok(sessions) => Response::ActiveRules { sessions },
                    Err(error) => Response::Error {
                        message: error.to_string(),
                    },
                }
            }
            Ok(Request::SelectDomains { domains }) => match save_domains(&domains) {
                Ok(()) => Response::Saved,
                Err(error) => Response::Error {
                    message: error.to_string(),
                },
            },
            Err(error) => Response::Error {
                message: error.to_string(),
            },
        };
        let encoded = serde_json::to_vec(&response)?;
        output.write_all(&(encoded.len() as u32).to_le_bytes())?;
        output.write_all(&encoded)?;
        output.flush()?;
    }
    Ok(())
}

fn save_domains(domains: &[String]) -> Result<()> {
    let path = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir)
        .join("LockedMode")
        .join("browser-selection.json");
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, serde_json::to_vec(domains)?)?;
    Ok(())
}

fn active_rules(owner_sid: String) -> Result<Vec<locked_mode_core::Session>> {
    let engine = Engine::new(Store::open(database_path()).context("open engine database")?);
    Ok(engine.active_sessions(&owner_sid)?)
}

fn database_path() -> PathBuf {
    env::var_os("PROGRAMDATA")
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir)
        .join("LockedMode")
        .join("locked-mode.db")
}

fn owner_key() -> String {
    env::var("LOCKED_MODE_OWNER_SID")
        .or_else(|_| env::var("USERNAME").map(|name| format!("user:{name}")))
        .unwrap_or_else(|_| "user:default".into())
}
