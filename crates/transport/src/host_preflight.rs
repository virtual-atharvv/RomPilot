use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Minimum staging/working headroom required beyond image byte sizes (`512 MiB`).
pub const STEP5_DISK_HEADROOM_BYTES: u64 = 512 * 1024 * 1024;

/// Disk-space check outcome for Step 5 preflight (`docs/archive/next/05_REAL_FLASH.md`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostDiskCheck {
    pub target_label: String,
    pub available_bytes: u64,
    pub required_bytes: u64,
    pub sufficient: bool,
    pub detail: String,
}

/// Host sleep-prevention / wake-lock preflight status (`docs/archive/next/05_REAL_FLASH.md`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostWakeStatus {
    pub sleep_guarded: bool,
    pub mechanism: String,
    pub on_ac_power: Option<bool>,
    pub detail: String,
}

/// RAII wake-lock handle releasing OS sleep inhibition cleanly when dropped.
#[derive(Debug, Default)]
pub struct HostWakeGuard {
    #[cfg(unix)]
    child: Option<std::process::Child>,
    #[cfg(not(unix))]
    _reserved: (),
}

impl Drop for HostWakeGuard {
    fn drop(&mut self) {
        #[cfg(unix)]
        if let Some(mut child) = self.child.take() {
            drop(child.stdin.take());
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// Injectable OS host environment checker for Step 5 preflight (`disk space`, `host will not sleep`).
pub trait HostEnvironmentProvider {
    fn query_available_disk_bytes(&self, dir: &Path) -> Result<u64, String>;
    fn acquire_sleep_inhibitor(&self) -> (HostWakeStatus, Option<HostWakeGuard>);
}

/// Production host checker using OS utilities resolved strictly from standard system paths.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemHostEnvironment;

/// Deterministic mock host checker for unit & failure-mode tests without OS power side effects.
#[derive(Debug, Clone)]
pub struct MockHostEnvironment {
    pub available_bytes: Result<u64, String>,
    pub wake_status: HostWakeStatus,
}

impl HostEnvironmentProvider for MockHostEnvironment {
    fn query_available_disk_bytes(&self, _dir: &Path) -> Result<u64, String> {
        self.available_bytes.clone()
    }

    fn acquire_sleep_inhibitor(&self) -> (HostWakeStatus, Option<HostWakeGuard>) {
        let guard = self.wake_status.sleep_guarded.then(HostWakeGuard::default);
        (self.wake_status.clone(), guard)
    }
}

/// Evaluates whether `dir` has enough free disk space for `artifact_bytes + STEP5_DISK_HEADROOM_BYTES`.
pub fn check_host_disk_space(
    env: &dyn HostEnvironmentProvider,
    dir: &Path,
    target_label: &str,
    artifact_bytes: u64,
) -> HostDiskCheck {
    let required_bytes = artifact_bytes.saturating_add(STEP5_DISK_HEADROOM_BYTES);
    match env.query_available_disk_bytes(dir) {
        Ok(available_bytes) => {
            let sufficient = available_bytes >= required_bytes;
            let detail = if sufficient {
                format!(
                    "{target_label}: {} available >= {} required (includes 512 MiB headroom).",
                    format_bytes(available_bytes),
                    format_bytes(required_bytes)
                )
            } else {
                format!(
                    "Insufficient disk space on {target_label}: {} available, {} required.",
                    format_bytes(available_bytes),
                    format_bytes(required_bytes)
                )
            };
            HostDiskCheck {
                target_label: target_label.to_string(),
                available_bytes,
                required_bytes,
                sufficient,
                detail,
            }
        }
        Err(reason) => HostDiskCheck {
            target_label: target_label.to_string(),
            available_bytes: 0,
            required_bytes,
            sufficient: false,
            detail: format!("Failed checking host disk space on {target_label}: {reason}"),
        },
    }
}

fn format_bytes(bytes: u64) -> String {
    const MIB: u64 = 1024 * 1024;
    const GIB: u64 = 1024 * 1024 * 1024;
    if bytes >= GIB {
        format!("{:.2} GiB", bytes as f64 / GIB as f64)
    } else if bytes >= MIB {
        format!("{:.1} MiB", bytes as f64 / MIB as f64)
    } else {
        format!("{bytes} B")
    }
}

fn nearest_existing_canonical_dir(dir: &Path) -> Result<PathBuf, String> {
    let mut cur = Some(dir);
    while let Some(candidate) = cur {
        if candidate.exists() {
            return std::fs::canonicalize(candidate)
                .map_err(|err| format!("canonicalize failed: {err}"));
        }
        cur = candidate.parent();
    }
    Err("no existing ancestor directory found for disk check".to_string())
}

#[cfg(unix)]
fn parse_posix_df_available_bytes(stdout: &str) -> Result<u64, String> {
    let data_line = stdout
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty() && !line.trim_start().starts_with("Filesystem"))
        .ok_or_else(|| "df output missing data row".to_string())?;
    let cols: Vec<&str> = data_line.split_whitespace().collect();
    if cols.len() < 4 {
        return Err("df output row has fewer than 4 columns".to_string());
    }
    let blocks_kib: u64 = cols[3]
        .parse()
        .map_err(|err| format!("unparsable df available KiB field '{}': {err}", cols[3]))?;
    Ok(blocks_kib.saturating_mul(1024))
}

#[cfg(target_os = "linux")]
fn read_linux_ac_online() -> Option<bool> {
    let entries = std::fs::read_dir("/sys/class/power_supply").ok()?;
    let mut saw_supply = false;
    for entry in entries.flatten() {
        let base = entry.path();
        let Ok(kind) = std::fs::read_to_string(base.join("type")) else {
            continue;
        };
        if kind.trim() == "Mains" {
            saw_supply = true;
            if std::fs::read_to_string(base.join("online"))
                .map(|v| v.trim() == "1")
                .unwrap_or(false)
            {
                return Some(true);
            }
        }
    }
    saw_supply.then_some(false)
}

#[cfg(unix)]
fn resolve_system_binary(candidates: &[&str]) -> Option<PathBuf> {
    for raw in candidates {
        let p = Path::new(raw);
        if let Ok(meta) = std::fs::metadata(p) {
            if meta.file_type().is_file() {
                if let Ok(canon) = std::fs::canonicalize(p) {
                    return Some(canon);
                }
            }
        }
    }
    None
}

impl HostEnvironmentProvider for SystemHostEnvironment {
    fn query_available_disk_bytes(&self, dir: &Path) -> Result<u64, String> {
        let resolved = nearest_existing_canonical_dir(dir)?;

        #[cfg(unix)]
        {
            use std::process::{Command, Stdio};
            let df_bin = resolve_system_binary(&["/bin/df", "/usr/bin/df"]).ok_or_else(|| {
                "system `df` executable not found in /bin or /usr/bin".to_string()
            })?;
            let out = Command::new(&df_bin)
                .arg("-k")
                .arg("-P")
                .arg(&resolved)
                .stdin(Stdio::null())
                .output()
                .map_err(|err| format!("failed spawning {}: {err}", df_bin.display()))?;
            if !out.status.success() {
                return Err(format!("df exited with status {:?}", out.status.code()));
            }
            let stdout = String::from_utf8_lossy(&out.stdout);
            parse_posix_df_available_bytes(&stdout)
        }

        #[cfg(windows)]
        {
            use std::process::{Command, Stdio};
            let sys_root = std::env::var_os("SystemRoot")
                .filter(|s| !s.is_empty())
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
            let ps_bin = sys_root
                .join("System32")
                .join("WindowsPowerShell")
                .join("v1.0")
                .join("powershell.exe");
            let canon_ps = std::fs::canonicalize(&ps_bin)
                .map_err(|err| format!("Windows PowerShell binary unavailable: {err}"))?;
            let out = Command::new(canon_ps)
                .arg("-NoProfile")
                .arg("-NonInteractive")
                .arg("-Command")
                .arg("[System.IO.DriveInfo]::new((Get-Item -LiteralPath $env:ROMPILOT_DISK_PATH).PSDrive.Name).AvailableFreeSpace")
                .env("ROMPILOT_DISK_PATH", &resolved)
                .stdin(Stdio::null())
                .output()
                .map_err(|err| format!("failed running Windows disk check: {err}"))?;
            if !out.status.success() {
                return Err("Windows disk free-space query failed".to_string());
            }
            let raw = String::from_utf8_lossy(&out.stdout);
            raw.trim()
                .parse::<u64>()
                .map_err(|err| format!("invalid disk byte count '{}': {err}", raw.trim()))
        }
    }

    fn acquire_sleep_inhibitor(&self) -> (HostWakeStatus, Option<HostWakeGuard>) {
        #[cfg(target_os = "linux")]
        {
            use std::process::{Command, Stdio};
            let ac_power = read_linux_ac_online();
            let Some(inhibit_bin) =
                resolve_system_binary(&["/usr/bin/systemd-inhibit", "/bin/systemd-inhibit"])
            else {
                return (
                    HostWakeStatus {
                        sleep_guarded: false,
                        mechanism: "unavailable".to_string(),
                        on_ac_power: ac_power,
                        detail: "systemd-inhibit binary not found; cannot lock host sleep automatically."
                            .to_string(),
                    },
                    None,
                );
            };
            let Some(cat_bin) = resolve_system_binary(&["/bin/cat", "/usr/bin/cat"]) else {
                return (
                    HostWakeStatus {
                        sleep_guarded: false,
                        mechanism: "unavailable".to_string(),
                        on_ac_power: ac_power,
                        detail: "host sleep inhibitor helper (/bin/cat) unavailable.".to_string(),
                    },
                    None,
                );
            };

            let spawn = Command::new(&inhibit_bin)
                .args([
                    "--what=sleep:idle",
                    "--who=RomPilot",
                    "--why=Step5UsbDeviceFlash",
                    "--mode=block",
                ])
                .arg(&cat_bin)
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .spawn();

            match spawn {
                Ok(mut child) => {
                    std::thread::sleep(std::time::Duration::from_millis(25));
                    match child.try_wait() {
                        Ok(None) => (
                            HostWakeStatus {
                                sleep_guarded: true,
                                mechanism: "systemd-inhibit".to_string(),
                                on_ac_power: ac_power,
                                detail:
                                    "Active systemd-inhibit block lock acquired against sleep/idle."
                                        .to_string(),
                            },
                            Some(HostWakeGuard { child: Some(child) }),
                        ),
                        Ok(Some(status)) => {
                            let mut err_txt = String::new();
                            if let Some(mut stderr) = child.stderr.take() {
                                let _ = std::io::Read::read_to_string(&mut stderr, &mut err_txt);
                            }
                            (
                                HostWakeStatus {
                                    sleep_guarded: false,
                                    mechanism: "systemd-inhibit".to_string(),
                                    on_ac_power: ac_power,
                                    detail: format!(
                                        "systemd-inhibit exited ({status:?}): {}",
                                        err_txt.trim()
                                    ),
                                },
                                None,
                            )
                        }
                        Err(err) => {
                            let _ = child.kill();
                            let _ = child.wait();
                            (
                                HostWakeStatus {
                                    sleep_guarded: false,
                                    mechanism: "systemd-inhibit".to_string(),
                                    on_ac_power: ac_power,
                                    detail: format!("Failed checking systemd-inhibit state: {err}"),
                                },
                                None,
                            )
                        }
                    }
                }
                Err(err) => (
                    HostWakeStatus {
                        sleep_guarded: false,
                        mechanism: "systemd-inhibit".to_string(),
                        on_ac_power: ac_power,
                        detail: format!("Could not start systemd-inhibit: {err}"),
                    },
                    None,
                ),
            }
        }

        #[cfg(target_os = "macos")]
        {
            use std::process::{Command, Stdio};
            let Some(caf_bin) = resolve_system_binary(&["/usr/bin/caffeinate"]) else {
                return (
                    HostWakeStatus {
                        sleep_guarded: false,
                        mechanism: "unavailable".to_string(),
                        on_ac_power: None,
                        detail: "/usr/bin/caffeinate not found; host sleep guard unavailable."
                            .to_string(),
                    },
                    None,
                );
            };
            let pid = std::process::id().to_string();
            match Command::new(caf_bin)
                .args(["-d", "-i", "-s", "-w", &pid])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
            {
                Ok(child) => (
                    HostWakeStatus {
                        sleep_guarded: true,
                        mechanism: "caffeinate".to_string(),
                        on_ac_power: None,
                        detail: "Active macOS caffeinate assertion acquired against idle & system sleep.".to_string(),
                    },
                    Some(HostWakeGuard { child: Some(child) }),
                ),
                Err(err) => (
                    HostWakeStatus {
                        sleep_guarded: false,
                        mechanism: "caffeinate".to_string(),
                        on_ac_power: None,
                        detail: format!("Could not start macOS caffeinate: {err}"),
                    },
                    None,
                ),
            }
        }

        #[cfg(windows)]
        {
            use std::process::{Command, Stdio};
            let sys_root = std::env::var_os("SystemRoot")
                .filter(|s| !s.is_empty())
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
            let ps_bin = sys_root
                .join("System32")
                .join("WindowsPowerShell")
                .join("v1.0")
                .join("powershell.exe");
            let on_ac_power = std::fs::canonicalize(&ps_bin).ok().and_then(|canon| {
                let out = Command::new(canon)
                    .args([
                        "-NoProfile",
                        "-NonInteractive",
                        "-Command",
                        "(Get-CimInstance -ClassName Win32_Battery -ErrorAction SilentlyContinue | Select-Object -ExpandProperty BatteryStatus) -contains 2",
                    ])
                    .stdin(Stdio::null())
                    .output()
                    .ok()?;
                let raw = String::from_utf8_lossy(&out.stdout);
                match raw.trim().to_ascii_lowercase().as_str() {
                    "true" => Some(true),
                    "false" => Some(false),
                    _ => None,
                }
            });
            let sleep_guarded = on_ac_power == Some(true);
            let detail = if sleep_guarded {
                "Windows AC mains power detected; keep Windows display/sleep timeouts disabled while flashing.".to_string()
            } else {
                "Host AC power or active Windows sleep-inhibition could not be verified automatically."
                    .to_string()
            };
            (
                HostWakeStatus {
                    sleep_guarded,
                    mechanism: "windows-power-query".to_string(),
                    on_ac_power,
                    detail,
                },
                sleep_guarded.then(HostWakeGuard::default),
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        check_host_disk_space, HostEnvironmentProvider, HostWakeStatus, MockHostEnvironment,
        SystemHostEnvironment, STEP5_DISK_HEADROOM_BYTES,
    };

    #[cfg(unix)]
    #[test]
    fn posix_df_parser_and_live_temp_disk_query_work() {
        use super::parse_posix_df_available_bytes;
        let sample = "\
Filesystem     1024-blocks      Used Available Capacity Mounted on\n\
/dev/nvme0n1p2   490000000 120000000 345678912      26% /\n";
        assert_eq!(
            parse_posix_df_available_bytes(sample).expect("parses df output"),
            345_678_912 * 1024
        );

        let sys = SystemHostEnvironment;
        let bytes = sys
            .query_available_disk_bytes(&std::env::temp_dir())
            .expect("host temp dir has readable disk space");
        assert!(bytes > 0);
    }

    #[test]
    fn disk_space_and_sleep_guards_enforce_headroom_fail_closed() {
        let low = MockHostEnvironment {
            available_bytes: Ok(STEP5_DISK_HEADROOM_BYTES), // Missing room for 100 MiB artifact.
            wake_status: HostWakeStatus {
                sleep_guarded: true,
                mechanism: "mock".to_string(),
                on_ac_power: Some(true),
                detail: "ok".to_string(),
            },
        };
        let chk =
            check_host_disk_space(&low, &std::env::temp_dir(), "stock_dir", 100 * 1024 * 1024);
        assert!(!chk.sufficient);
        assert!(chk.detail.contains("Insufficient disk space"));

        let ok_env = MockHostEnvironment {
            available_bytes: Ok(STEP5_DISK_HEADROOM_BYTES + 200 * 1024 * 1024),
            wake_status: low.wake_status.clone(),
        };
        let chk_ok = check_host_disk_space(
            &ok_env,
            &std::env::temp_dir(),
            "stock_dir",
            100 * 1024 * 1024,
        );
        assert!(chk_ok.sufficient);
        let (wake, guard) = ok_env.acquire_sleep_inhibitor();
        assert!(wake.sleep_guarded);
        assert!(guard.is_some());
    }
}
