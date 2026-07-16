use locked_mode_core::{
    ActivityEvent, AppIdentity, AppTarget, BlockProfile, Engine, EngineStatus, Schedule, Session,
    Store,
};
use std::{
    collections::HashSet,
    env,
    path::{Path, PathBuf},
    process::Command,
    sync::Mutex,
};
use sysinfo::{ProcessesToUpdate, System};
use tauri::{Manager, State};
use uuid::Uuid;

struct AppState {
    engine: Mutex<Engine>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct AppData {
    status: EngineStatus,
    profiles: Vec<BlockProfile>,
    schedules: Vec<Schedule>,
    activity: Vec<ActivityEvent>,
    apps: Vec<AppTarget>,
    browser_domains: Vec<String>,
}

#[tauri::command]
fn load_app_data(owner_sid: String, state: State<'_, AppState>) -> Result<AppData, String> {
    let engine = state.engine.lock().map_err(|_| "engine lock poisoned")?;
    let mut status = engine.status(&owner_sid).map_err(message)?;
    status.service_healthy = service_is_running();
    if !status.service_healthy {
        status.warnings.push("The Windows enforcement service is not running. Install it before starting a strict session.".into());
    }
    Ok(AppData {
        status,
        profiles: engine.profiles(&owner_sid).map_err(message)?,
        schedules: engine.schedules(&owner_sid).map_err(message)?,
        activity: engine.activity(&owner_sid).map_err(message)?,
        apps: discover_apps_impl(),
        browser_domains: browser_domains(),
    })
}

#[tauri::command]
fn save_profile(
    owner_sid: String,
    profile: BlockProfile,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state
        .engine
        .lock()
        .map_err(|_| "engine lock poisoned")?
        .save_profile(&owner_sid, &profile)
        .map_err(message)
}

#[tauri::command]
fn save_schedule(schedule: Schedule, state: State<'_, AppState>) -> Result<(), String> {
    state
        .engine
        .lock()
        .map_err(|_| "engine lock poisoned")?
        .save_schedule(&schedule)
        .map_err(message)
}

#[tauri::command]
fn delete_schedule(
    owner_sid: String,
    schedule_id: Uuid,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state
        .engine
        .lock()
        .map_err(|_| "engine lock poisoned")?
        .delete_future_schedule(&owner_sid, schedule_id)
        .map(|_| ())
        .map_err(message)
}

#[tauri::command]
fn start_session(session: Session, state: State<'_, AppState>) -> Result<(), String> {
    if !service_is_running() {
        return Err(
            "The Windows enforcement service is not running. Strict session was not started."
                .into(),
        );
    }
    state
        .engine
        .lock()
        .map_err(|_| "engine lock poisoned")?
        .start_session(&session)
        .map_err(message)?;
    enforce_once(&session.targets.apps);
    Ok(())
}

#[tauri::command]
fn discover_apps() -> Vec<AppTarget> {
    discover_apps_impl()
}

#[tauri::command]
fn install_engine(app: tauri::AppHandle) -> Result<(), String> {
    let desktop_exe = env::current_exe().map_err(message)?;
    let app_directory = desktop_exe
        .parent()
        .ok_or_else(|| "Cannot locate the application directory".to_string())?;
    let mut candidates = vec![app_directory.join("locked-mode-service.exe")];
    if let Ok(resource_directory) = app.path().resource_dir() {
        candidates.push(
            resource_directory
                .join("resources")
                .join("locked-mode-service.exe"),
        );
        candidates.push(resource_directory.join("locked-mode-service.exe"));
    }
    let service_exe = candidates
        .into_iter()
        .find(|candidate| candidate.exists())
        .ok_or_else(|| {
            "The enforcement service binary is missing. Reinstall Locked Mode or start development with `pnpm native:dev`.".to_string()
        })?;
    let escaped_path = service_exe.to_string_lossy().replace('\'', "''");
    // Do not use `-Wait` here. Waiting for the elevated child keeps a synchronous
    // Tauri command open and can make the webview appear frozen while Windows is
    // showing (or waiting to show) the UAC prompt.
    let script =
        format!("Start-Process -FilePath '{escaped_path}' -ArgumentList 'install' -Verb RunAs");
    let status = Command::new("powershell.exe")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
        .status()
        .map_err(message)?;
    if !status.success() {
        return Err("Windows did not install the enforcement service. The administrator prompt may have been cancelled.".into());
    }
    Ok(())
}

fn discover_apps_impl() -> Vec<AppTarget> {
    let mut system = System::new();
    system.refresh_processes(ProcessesToUpdate::All, true);
    let mut paths = HashSet::new();
    let mut apps = Vec::new();
    for process in system.processes().values() {
        let Some(path) = process.exe() else { continue };
        if protected(path) || !paths.insert(path.to_path_buf()) {
            continue;
        }
        let Some(filename) = path
            .file_stem()
            .map(|name| name.to_string_lossy().into_owned())
        else {
            continue;
        };
        if filename.is_empty() {
            continue;
        }
        let canonical_path = path.to_string_lossy().into_owned();
        apps.push(AppTarget {
            id: Uuid::new_v4(),
            display_name: title_case(&filename),
            identity: AppIdentity::Unsigned {
                canonical_path: canonical_path.clone(),
                // Discovery must stay fast because it is part of the UI snapshot.
                // The canonical path is sufficient for immediate enforcement; a
                // later identity-enrichment pass can add a hash without repeatedly
                // reading every running executable on each status refresh.
                sha256: String::new(),
            },
            executable_path: Some(canonical_path),
            icon_data_url: None,
        });
    }
    apps.sort_by(|a, b| {
        a.display_name
            .to_lowercase()
            .cmp(&b.display_name.to_lowercase())
    });
    apps.truncate(80);
    apps
}

fn enforce_once(targets: &[AppTarget]) {
    let paths: Vec<&str> = targets
        .iter()
        .filter_map(|target| match &target.identity {
            AppIdentity::Unsigned { canonical_path, .. } => Some(canonical_path.as_str()),
            _ => None,
        })
        .collect();
    let mut system = System::new();
    system.refresh_processes(ProcessesToUpdate::All, true);
    for process in system.processes().values() {
        let Some(path) = process.exe() else { continue };
        if !protected(path)
            && paths
                .iter()
                .any(|target| path.to_string_lossy().eq_ignore_ascii_case(target))
        {
            let _ = process.kill();
        }
    }
}

fn protected(path: &Path) -> bool {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    matches!(
        name.as_str(),
        "locked-mode-desktop.exe"
            | "locked-mode-service.exe"
            | "locked-mode-bridge.exe"
            | "explorer.exe"
            | "winlogon.exe"
            | "csrss.exe"
            | "lsass.exe"
            | "services.exe"
            | "svchost.exe"
            | "dwm.exe"
            | "smss.exe"
            | "wininit.exe"
            | "securityhealthservice.exe"
            | "narrator.exe"
            | "magnify.exe"
            | "osk.exe"
    )
}

fn title_case(value: &str) -> String {
    value
        .split(['-', '_'])
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            chars
                .next()
                .map(|first| first.to_uppercase().collect::<String>() + chars.as_str())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn database_path() -> PathBuf {
    let program_data = env::var_os("PROGRAMDATA")
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir);
    program_data.join("LockedMode").join("locked-mode.db")
}

fn service_is_running() -> bool {
    Command::new("sc.exe")
        .args(["query", "LockedModeEngine"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .is_some_and(|output| String::from_utf8_lossy(&output.stdout).contains("RUNNING"))
}

fn browser_domains() -> Vec<String> {
    let path = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir)
        .join("LockedMode")
        .join("browser-selection.json");
    std::fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Vec<String>>(&bytes).ok())
        .unwrap_or_default()
}

fn message(error: impl std::fmt::Display) -> String {
    error.to_string()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let engine = Engine::new(Store::open(database_path()).expect("open Locked Mode database"));
    tauri::Builder::default()
        .manage(AppState {
            engine: Mutex::new(engine),
        })
        .invoke_handler(tauri::generate_handler![
            load_app_data,
            save_profile,
            save_schedule,
            delete_schedule,
            start_session,
            discover_apps,
            install_engine
        ])
        .run(tauri::generate_context!())
        .expect("error while running Locked Mode");
}
