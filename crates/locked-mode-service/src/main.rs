use anyhow::{bail, Context, Result};
use locked_mode_core::{AppIdentity, Engine, Store};
use sha2::{Digest, Sha256};
use std::{
    env,
    ffi::OsString,
    path::{Path, PathBuf},
    process::Command,
    sync::mpsc,
    time::{Duration, Instant},
};
use sysinfo::{ProcessesToUpdate, System};
use tracing::{error, info, warn};
use windows_service::{
    define_windows_service,
    service::{
        ServiceControl, ServiceControlAccept, ServiceExitCode, ServiceState, ServiceStatus,
        ServiceType,
    },
    service_control_handler::{self, ServiceControlHandlerResult},
    service_dispatcher,
};

const SERVICE_NAME: &str = "LockedModeEngine";
const DISPLAY_NAME: &str = "Locked Mode enforcement engine";

define_windows_service!(ffi_service_main, service_main);

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter("locked_mode_service=info")
        .init();
    match env::args().nth(1).as_deref() {
        Some("run") => run_engine(None),
        Some("install") => install(),
        Some("uninstall") => uninstall(),
        Some("status") => status(),
        _ => service_dispatcher::start(SERVICE_NAME, ffi_service_main)
            .context("start Windows service dispatcher"),
    }
}

fn service_main(_arguments: Vec<OsString>) {
    let (shutdown_tx, shutdown_rx) = mpsc::channel();
    let handler = move |control| match control {
        ServiceControl::Stop | ServiceControl::Shutdown => {
            let _ = shutdown_tx.send(());
            ServiceControlHandlerResult::NoError
        }
        ServiceControl::Interrogate => ServiceControlHandlerResult::NoError,
        _ => ServiceControlHandlerResult::NotImplemented,
    };

    let Ok(handle) = service_control_handler::register(SERVICE_NAME, handler) else {
        return;
    };
    let _ = handle.set_service_status(ServiceStatus {
        service_type: ServiceType::OWN_PROCESS,
        current_state: ServiceState::Running,
        controls_accepted: ServiceControlAccept::STOP | ServiceControlAccept::SHUTDOWN,
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: Duration::ZERO,
        process_id: None,
    });

    if let Err(error) = run_engine(Some(shutdown_rx)) {
        error!(?error, "engine stopped")
    }
    let _ = handle.set_service_status(ServiceStatus {
        service_type: ServiceType::OWN_PROCESS,
        current_state: ServiceState::Stopped,
        controls_accepted: ServiceControlAccept::empty(),
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: Duration::ZERO,
        process_id: None,
    });
}

fn run_engine(shutdown: Option<mpsc::Receiver<()>>) -> Result<()> {
    let engine = Engine::new(Store::open(database_path())?);
    let mut system = System::new();
    info!(database = %database_path().display(), "enforcement engine started");
    loop {
        if shutdown.as_ref().is_some_and(|rx| rx.try_recv().is_ok()) {
            break;
        }
        if let Err(error) = engine.materialize_due_schedules() {
            error!(?error, "could not activate due schedules");
        }
        let sessions = match engine.all_active_sessions() {
            Ok(value) => value,
            Err(error) => {
                error!(?error, "authoritative state unavailable; failing open");
                std::thread::sleep(Duration::from_secs(2));
                continue;
            }
        };
        if !sessions.is_empty() {
            system.refresh_processes(ProcessesToUpdate::All, true);
            for (pid, process) in system.processes() {
                let Some(path) = process.exe() else { continue };
                if protected_process(path) {
                    continue;
                }
                if sessions
                    .iter()
                    .flat_map(|session| &session.targets.apps)
                    .any(|target| identity_matches(&target.identity, path))
                {
                    warn!(process = %process.name().to_string_lossy(), %pid, "terminating blocked application");
                    let _ = process.kill();
                }
            }
        }
        std::thread::sleep(Duration::from_millis(750));
    }
    Ok(())
}

fn identity_matches(identity: &AppIdentity, path: &Path) -> bool {
    match identity {
        AppIdentity::Unsigned {
            canonical_path,
            sha256,
        } => {
            if path.to_string_lossy().eq_ignore_ascii_case(canonical_path) {
                return true;
            }
            // A hash fallback is only useful for another version/location of the
            // same executable. Hashing every process image on every 750 ms pass
            // can starve enforcement before it reaches the actual target.
            let same_filename = Path::new(canonical_path)
                .file_name()
                .zip(path.file_name())
                .is_some_and(|(expected, actual)| {
                    expected
                        .to_string_lossy()
                        .eq_ignore_ascii_case(&actual.to_string_lossy())
                });
            same_filename
                && !sha256.is_empty()
                && hash_file(path).is_some_and(|actual| actual.eq_ignore_ascii_case(sha256))
        }
        AppIdentity::Signed {
            original_filename, ..
        } => path.file_name().is_some_and(|name| {
            name.to_string_lossy()
                .eq_ignore_ascii_case(original_filename)
        }),
        AppIdentity::Package { .. } => false,
    }
}

fn hash_file(path: &Path) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    Some(format!("{:x}", Sha256::digest(bytes)))
}

fn protected_process(path: &Path) -> bool {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    matches!(
        name.as_str(),
        "locked-mode-service.exe"
            | "locked-mode.exe"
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

fn database_path() -> PathBuf {
    let base = env::var_os("PROGRAMDATA")
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir);
    base.join("LockedMode").join("locked-mode.db")
}

fn install() -> Result<()> {
    let exe = env::current_exe()?;
    let executable = exe.to_string_lossy();
    if service_exists() {
        let engine = Engine::new(Store::open(database_path())?);
        if !engine.all_active_sessions()?.is_empty() {
            bail!("cannot replace the enforcement service while a strict session is active");
        }
        if service_is_running() {
            run_sc(["stop", SERVICE_NAME])?;
            wait_for_service_stop()?;
        }
        run_sc([
            "config",
            SERVICE_NAME,
            "binPath=",
            &executable,
            "start=",
            "auto",
            "obj=",
            "LocalSystem",
        ])?;
    } else {
        run_sc([
            "create",
            SERVICE_NAME,
            "binPath=",
            &executable,
            "start=",
            "auto",
            "obj=",
            "LocalSystem",
        ])?;
    }
    run_sc(["description", SERVICE_NAME, DISPLAY_NAME])?;
    run_sc([
        "failure",
        SERVICE_NAME,
        "reset=",
        "86400",
        "actions=",
        "restart/5000/restart/15000/restart/30000",
    ])?;
    run_sc(["start", SERVICE_NAME])?;
    Ok(())
}

fn service_exists() -> bool {
    Command::new("sc.exe")
        .args(["query", SERVICE_NAME])
        .output()
        .ok()
        .is_some_and(|output| service_query_contains_name(&String::from_utf8_lossy(&output.stdout)))
}

fn service_query_contains_name(stdout: &str) -> bool {
    stdout.contains("SERVICE_NAME:") && stdout.contains(SERVICE_NAME)
}

fn service_is_running() -> bool {
    Command::new("sc.exe")
        .args(["query", SERVICE_NAME])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .is_some_and(|output| String::from_utf8_lossy(&output.stdout).contains("RUNNING"))
}

fn wait_for_service_stop() -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(15);
    while Instant::now() < deadline {
        if service_is_stopped() {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    bail!("timed out waiting for the existing enforcement service to stop")
}

fn wait_for_service_absent() -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(15);
    while Instant::now() < deadline {
        if !service_exists() {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    bail!("timed out waiting for enforcement service deletion")
}

fn service_is_stopped() -> bool {
    Command::new("sc.exe")
        .args(["query", SERVICE_NAME])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .is_some_and(|output| String::from_utf8_lossy(&output.stdout).contains("STOPPED"))
}

fn uninstall() -> Result<()> {
    let engine = Engine::new(Store::open(database_path())?);
    if !engine.all_active_sessions()?.is_empty() {
        bail!("cannot uninstall while a strict session is active");
    }
    if !service_exists() {
        return Ok(());
    }
    if service_is_running() {
        run_sc(["stop", SERVICE_NAME])?;
        wait_for_service_stop()?;
    }
    run_sc(["delete", SERVICE_NAME])?;
    wait_for_service_absent()
}

fn status() -> Result<()> {
    run_sc(["query", SERVICE_NAME])
}

fn run_sc<const N: usize>(args: [&str; N]) -> Result<()> {
    let output = Command::new("sc.exe").args(args).output()?;
    if !output.status.success() {
        bail!("sc.exe failed: {}", String::from_utf8_lossy(&output.stderr));
    }
    print!("{}", String::from_utf8_lossy(&output.stdout));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn system_components_are_protected() {
        assert!(protected_process(Path::new(r"C:\Windows\explorer.exe")));
        assert!(!protected_process(Path::new(r"C:\Apps\Discord.exe")));
    }

    #[test]
    fn exact_discord_path_matches_case_insensitively() {
        let identity = AppIdentity::Unsigned {
            canonical_path: r"C:\Users\Jay\AppData\Local\Discord\app-1.0.9248\Discord.exe".into(),
            sha256: String::new(),
        };
        assert!(identity_matches(
            &identity,
            Path::new(r"c:\users\jay\appdata\local\discord\app-1.0.9248\discord.exe")
        ));
    }

    #[test]
    fn empty_hash_does_not_match_an_unrelated_executable() {
        let identity = AppIdentity::Unsigned {
            canonical_path: r"C:\Users\Jay\AppData\Local\Discord\Discord.exe".into(),
            sha256: String::new(),
        };
        assert!(!identity_matches(
            &identity,
            Path::new(r"C:\Program Files\Example\example.exe")
        ));
    }

    #[test]
    fn missing_service_query_is_not_treated_as_installed() {
        assert!(!service_query_contains_name(""));
        assert!(!service_query_contains_name(
            "[SC] EnumQueryServicesStatus:OpenService FAILED 1060"
        ));
        assert!(service_query_contains_name(
            "SERVICE_NAME: LockedModeEngine\r\nSTATE: 4 RUNNING"
        ));
    }
}
