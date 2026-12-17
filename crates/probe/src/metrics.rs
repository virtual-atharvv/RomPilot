use crate::diagnostics::scrub_diagnostic_text;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

pub const LOCAL_METRICS_SCHEMA_VERSION: &str = "rompilot.local_metrics.v1";
const MAX_LOCAL_METRICS_BYTES: u64 = 512 * 1024;
const MAX_DISTINCT_CODENAMES: usize = 200;
const MAX_REFUSAL_BUCKETS: usize = 50;
static METRICS_TMP_COUNTER: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckedTrustTier {
    L3Verified,
    L2SourceMatched,
    L1FitsUnknownOrigin,
    L0Refused,
}

/// Strictly local, non-identifying startup & Drop-and-Check readiness metrics (`06_STARTUP_PLAN.md`).
/// Never uploaded over the network; contains zero device serials, host paths, or file names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalCheckMetrics {
    pub schema_version: String,
    pub offline_only: bool,
    pub auto_upload: bool,
    pub files_checked_total: u64,
    pub l3_count: u64,
    pub l2_count: u64,
    pub l1_count: u64,
    pub l0_refused_count: u64,
    pub scans_completed_total: u64,
    #[serde(default)]
    pub distinct_codenames: Vec<String>,
    #[serde(default)]
    pub refusal_reasons: BTreeMap<String, u64>,
    pub summary: String,
}

impl Default for LocalCheckMetrics {
    fn default() -> Self {
        let mut out = Self {
            schema_version: LOCAL_METRICS_SCHEMA_VERSION.to_string(),
            offline_only: true,
            auto_upload: false,
            files_checked_total: 0,
            l3_count: 0,
            l2_count: 0,
            l1_count: 0,
            l0_refused_count: 0,
            scans_completed_total: 0,
            distinct_codenames: Vec::new(),
            refusal_reasons: BTreeMap::new(),
            summary: String::new(),
        };
        out.refresh_summary();
        out
    }
}

impl LocalCheckMetrics {
    pub fn record_scan(&mut self, codename: &str) {
        self.scans_completed_total = self.scans_completed_total.saturating_add(1);
        let clean = normalize_codename(codename);
        if !clean.is_empty()
            && self.distinct_codenames.len() < MAX_DISTINCT_CODENAMES
            && !self.distinct_codenames.iter().any(|item| item == &clean)
        {
            self.distinct_codenames.push(clean);
        }
        self.refresh_summary();
    }

    pub fn record_file_check(&mut self, tier: CheckedTrustTier, refusal_reason: Option<&str>) {
        self.files_checked_total = self.files_checked_total.saturating_add(1);
        match tier {
            CheckedTrustTier::L3Verified => {
                self.l3_count = self.l3_count.saturating_add(1);
            }
            CheckedTrustTier::L2SourceMatched => {
                self.l2_count = self.l2_count.saturating_add(1);
            }
            CheckedTrustTier::L1FitsUnknownOrigin => {
                self.l1_count = self.l1_count.saturating_add(1);
            }
            CheckedTrustTier::L0Refused => {
                self.l0_refused_count = self.l0_refused_count.saturating_add(1);
                let bucket = sanitize_refusal_bucket(refusal_reason.unwrap_or("Refused"));
                if self.refusal_reasons.contains_key(&bucket)
                    || self.refusal_reasons.len() < MAX_REFUSAL_BUCKETS
                {
                    let count = self.refusal_reasons.entry(bucket).or_insert(0);
                    *count = count.saturating_add(1);
                }
            }
        }
        self.refresh_summary();
    }

    pub fn reset_all(&mut self) {
        *self = Self::default();
    }

    fn refresh_summary(&mut self) {
        self.offline_only = true;
        self.auto_upload = false;
        self.schema_version = LOCAL_METRICS_SCHEMA_VERSION.to_string();
        self.summary = format!(
            "Local offline counters: {} artifact check(s) (L3={}, L2={}, L1={}, L0={}), {} scan(s) across {} codename(s). Never uploaded.",
            self.files_checked_total,
            self.l3_count,
            self.l2_count,
            self.l1_count,
            self.l0_refused_count,
            self.scans_completed_total,
            self.distinct_codenames.len()
        );
    }

    pub fn read_raw_file(path: &Path) -> Result<Option<String>, String> {
        match fs::symlink_metadata(path) {
            Ok(link_meta) => {
                if link_meta.file_type().is_symlink() || !link_meta.file_type().is_file() {
                    return Err("Refusing symlink or non-regular metrics file.".to_string());
                }
                let file = File::open(path).map_err(|err| err.to_string())?;
                let open_meta = file.metadata().map_err(|err| err.to_string())?;
                if !open_meta.file_type().is_file() || open_meta.len() > MAX_LOCAL_METRICS_BYTES {
                    return Err("Refusing oversized or unsafe metrics file.".to_string());
                }
                #[cfg(unix)]
                {
                    use std::os::unix::fs::MetadataExt;
                    if link_meta.dev() != open_meta.dev() || link_meta.ino() != open_meta.ino() {
                        return Err("Metrics file changed during open.".to_string());
                    }
                }
                let mut raw = String::new();
                file.take(MAX_LOCAL_METRICS_BYTES + 1)
                    .read_to_string(&mut raw)
                    .map_err(|err| err.to_string())?;
                if raw.len() as u64 > MAX_LOCAL_METRICS_BYTES {
                    return Err("Metrics file exceeded size bound.".to_string());
                }
                Ok(Some(raw))
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(err.to_string()),
        }
    }

    pub fn normalize(mut self) -> Self {
        self.refresh_summary();
        self
    }

    pub fn write_raw_file_atomic(path: &Path, json: &str) -> Result<(), String> {
        if json.len() as u64 > MAX_LOCAL_METRICS_BYTES {
            return Err("Metrics payload exceeded maximum allowed size.".to_string());
        }
        match fs::symlink_metadata(path) {
            Ok(meta) => {
                if meta.file_type().is_symlink() || !meta.file_type().is_file() {
                    return Err("Refusing symlink or non-regular metrics target.".to_string());
                }
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => return Err(err.to_string()),
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|err| err.to_string())?;
        }
        let tmp = temp_metrics_path(path);
        let write_result: Result<(), String> = (|| {
            let mut opts = OpenOptions::new();
            opts.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                opts.mode(0o600);
            }
            let mut file = opts.open(&tmp).map_err(|err| err.to_string())?;
            file.write_all(json.as_bytes())
                .map_err(|err| err.to_string())?;
            file.sync_all().map_err(|err| err.to_string())?;
            Ok(())
        })();
        if let Err(err) = write_result {
            let _ = fs::remove_file(&tmp);
            return Err(err);
        }
        fs::rename(&tmp, path).map_err(|err| err.to_string())?;
        Ok(())
    }
}

fn temp_metrics_path(path: &Path) -> PathBuf {
    let seq = METRICS_TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("local_metrics.json");
    path.with_file_name(format!(".{name}.tmp.{}.{seq}", std::process::id()))
}

fn normalize_codename(raw: &str) -> String {
    let cleaned = scrub_diagnostic_text(raw.trim(), &[]);
    cleaned
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || *ch == '-' || *ch == '_')
        .take(48)
        .collect::<String>()
        .to_ascii_lowercase()
}

fn sanitize_refusal_bucket(raw: &str) -> String {
    let scrubbed = scrub_diagnostic_text(raw, &[]);
    let trimmed = scrubbed.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut short: String = trimmed.chars().take(120).collect();
    if short.is_empty() {
        short = "Refused".to_string();
    }
    short
}

#[cfg(test)]
mod tests {
    use super::{CheckedTrustTier, LocalCheckMetrics, LOCAL_METRICS_SCHEMA_VERSION};
    use std::fs;
    use std::path::PathBuf;

    fn tmp_metrics_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("rp-metrics-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create dir");
        dir
    }

    #[test]
    fn local_metrics_persists_atomically_and_scrubs_refusal_reasons() {
        let dir = tmp_metrics_dir("basic");
        let path = dir.join("local_check_metrics.json");

        let mut metrics = match LocalCheckMetrics::read_raw_file(&path).expect("read missing") {
            Some(raw) => serde_json::from_str::<LocalCheckMetrics>(&raw)
                .expect("parse")
                .normalize(),
            None => LocalCheckMetrics::default(),
        };
        assert_eq!(metrics.schema_version, LOCAL_METRICS_SCHEMA_VERSION);
        assert!(metrics.offline_only);
        assert!(!metrics.auto_upload);
        assert_eq!(metrics.files_checked_total, 0);

        metrics.record_scan("bluejay");
        metrics.record_scan("bluejay");
        metrics.record_scan("beryllium");
        metrics.record_file_check(CheckedTrustTier::L2SourceMatched, None);
        metrics.record_file_check(
            CheckedTrustTier::L0Refused,
            Some("Wrong device for /home/alice/roms/bad.zip from 192.168.1.50"),
        );

        let raw_save = serde_json::to_string_pretty(&metrics).expect("serialize");
        LocalCheckMetrics::write_raw_file_atomic(&path, &raw_save).expect("save atomic");
        let reloaded_raw = LocalCheckMetrics::read_raw_file(&path)
            .expect("reload")
            .expect("exists");
        let reloaded: LocalCheckMetrics = serde_json::from_str(&reloaded_raw).expect("parse");
        assert_eq!(reloaded.scans_completed_total, 3);
        assert_eq!(reloaded.files_checked_total, 2);
        assert_eq!(reloaded.l2_count, 1);
        assert_eq!(reloaded.l0_refused_count, 1);
        assert_eq!(reloaded.distinct_codenames, vec!["bluejay", "beryllium"]);
        let key = reloaded.refusal_reasons.keys().next().expect("bucket key");
        assert!(!key.contains("/home/alice"));
        assert!(!key.contains("192.168.1.50"));
        assert!(key.contains("<HOME>"));
        assert!(key.contains("[IP_REDACTED]"));

        metrics.reset_all();
        let reset_json = serde_json::to_string_pretty(&metrics).expect("serialize");
        LocalCheckMetrics::write_raw_file_atomic(&path, &reset_json).expect("save reset");
        let reset_raw = LocalCheckMetrics::read_raw_file(&path)
            .expect("reload after reset")
            .expect("exists");
        let reset_reloaded: LocalCheckMetrics = serde_json::from_str(&reset_raw).expect("parse");
        assert_eq!(reset_reloaded.files_checked_total, 0);
        assert_eq!(reset_reloaded.scans_completed_total, 0);
        assert!(reset_reloaded.refusal_reasons.is_empty());

        let _ = fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn local_metrics_refuses_symlinks() {
        use std::os::unix::fs::symlink;
        let dir = tmp_metrics_dir("symlink");
        let target = dir.join("real.json");
        fs::write(&target, "{}").expect("write real");
        let link = dir.join("link.json");
        symlink(&target, &link).expect("symlink");

        assert!(LocalCheckMetrics::write_raw_file_atomic(&link, "{}").is_err());
        assert!(LocalCheckMetrics::read_raw_file(&link).is_err());
        let _ = fs::remove_dir_all(&dir);
    }
}
