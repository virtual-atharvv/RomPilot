use sources::{
    download_verified_source_build, search_all_sources, search_crdroid, search_eos,
    search_lineageos, to_official_inspect_hash_match, validate_no_telegram_scraping_url,
    ConnectorResult, HttpResponse, MetadataCache, PublisherTrustPolicy, ReqwestSourceHttpClient,
    RomSourceBuild, SignedPublisherManifest, SourceError, SourceHttpClient,
    DEFAULT_SOURCE_DOWNLOAD_HOSTS, DEFAULT_SOURCE_DOWNLOAD_SUFFIXES,
};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use vault::platform_tools::ReqwestBlockingFetcher;
use vault::{DownloadChunk, DownloadFetcher, Sha256, VaultError};

const REAL_SHAPE_LINEAGE_BLUEJAY_JSON: &str = r#"[
  {
    "date": "2026-12-12",
    "datetime": 1797059623,
    "files": [
      {
        "date": "2026-12-12",
        "datetime": 1797059623,
        "filename": "lineage-24.0-20261212-nightly-bluejay-signed.zip",
        "os_patch_level": "2026-12-01",
        "os_sdk_level": 37,
        "sha256": "d28a6cd6a02ea1816ca6b7a80e9fafdb2b0bb914db4ccba77b96f201039d433f",
        "size": 1442246519,
        "type": "nightly",
        "url": "https://mirrorbits.lineageos.org/full/bluejay/20261212/lineage-24.0-20261212-nightly-bluejay-signed.zip"
      },
      {
        "filename": "boot.img",
        "sha256": "fbf23f750c02d0aea355b7d0bce5c0de2e28da9c91e085d1aa62209435318d4e",
        "size": 67108864,
        "url": "https://mirrorbits.lineageos.org/full/bluejay/20261212/boot.img"
      }
    ],
    "version": "24.0"
  }
]"#;

const REAL_SHAPE_CRDROID_PANTHER_JSON: &str = r#"{
  "response": [
    {
      "oem": "Google",
      "device": "Pixel 7",
      "filename": "crDroidAndroid-16.0-20260913-panther-v12.12.zip",
      "download": "https://sourceforge.net/projects/crdroid/files/panther/12.x/crDroidAndroid-16.0-20260913-panther-v12.12.zip/download",
      "timestamp": 1789332007,
      "md5": "5089e8e3aca7fcddf26b312656b8a841",
      "sha256": "2fe833c24151fc745e92a54824f7a6b1b82fc80bd0b2da9852f07f9394abda95",
      "size": 1630144362,
      "version": "12.12",
      "os_sdk_level": 36,
      "buildtype": "Weekly"
    }
  ]
}"#;

const REAL_SHAPE_EOS_BLUEJAY_JSON: &str = r#"{
  "id": null,
  "response": [
    {
      "url": "https://images.ecloud.global/community/bluejay/e-4.5.1-a16-20261118715836-community-bluejay.zip",
      "filename": "e-4.5.1-a16-20261118715836-community-bluejay.zip",
      "version": "4.5.1",
      "android_version": "16",
      "size": 1720098468,
      "datetime": 1794978687,
      "romtype": "community",
      "md5sum": "e59ded8118963ab44703ad68d6299a40"
    }
  ]
}"#;

struct MockHttpClient {
    responses: BTreeMap<String, Result<HttpResponse, SourceError>>,
    calls: Cell<usize>,
}

impl MockHttpClient {
    fn new(responses: BTreeMap<String, Result<HttpResponse, SourceError>>) -> Self {
        Self {
            responses,
            calls: Cell::new(0),
        }
    }
}

impl SourceHttpClient for MockHttpClient {
    fn get_allowed(
        &self,
        url: &str,
        allowed_hosts: &[&str],
        allowed_host_suffixes: &[&str],
        _max_redirects: usize,
        _max_bytes: usize,
    ) -> Result<HttpResponse, SourceError> {
        self.calls.set(self.calls.get() + 1);
        vault::validate_https_allowlisted_url_with_suffixes(
            url,
            allowed_hosts,
            allowed_host_suffixes,
        )?;
        match self.responses.get(url) {
            Some(Ok(r)) => Ok(r.clone()),
            Some(Err(SourceError::RateLimited { retry_after_secs })) => {
                Err(SourceError::RateLimited {
                    retry_after_secs: *retry_after_secs,
                })
            }
            Some(Err(SourceError::Http(msg))) => Err(SourceError::Http(msg.clone())),
            Some(Err(SourceError::OffListRedirect { url: u, reason })) => {
                Err(SourceError::OffListRedirect {
                    url: u.clone(),
                    reason: reason.clone(),
                })
            }
            Some(Err(other)) => Err(SourceError::Http(other.to_string())),
            None => Ok(HttpResponse {
                status: 404,
                headers: BTreeMap::new(),
                body: Vec::new(),
            }),
        }
    }
}

fn ok_json(body: &str) -> Result<HttpResponse, SourceError> {
    Ok(HttpResponse {
        status: 200,
        headers: BTreeMap::new(),
        body: body.as_bytes().to_vec(),
    })
}

fn test_temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rompilot-sources-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create test temp dir");
    dir
}

#[test]
fn connectors_parse_real_schemas_cache_respect_rate_limits_and_show_unavailable_on_error() {
    let eos_sha = "1".repeat(64);
    let mut map = BTreeMap::new();
    map.insert(
        "https://download.lineageos.org/api/v2/devices/bluejay/builds".to_string(),
        ok_json(REAL_SHAPE_LINEAGE_BLUEJAY_JSON),
    );
    map.insert(
        "https://raw.githubusercontent.com/crdroidandroid/android_vendor_crDroidOTA/16.0/bluejay.json"
            .to_string(),
        ok_json(REAL_SHAPE_CRDROID_PANTHER_JSON),
    );
    map.insert(
        "https://images.ecloud.global/api/v1/bluejay/community".to_string(),
        ok_json(REAL_SHAPE_EOS_BLUEJAY_JSON),
    );
    map.insert(
        "https://images.ecloud.global/community/bluejay/e-4.5.1-a16-20261118715836-community-bluejay.zip.sha256sum"
            .to_string(),
        ok_json(&format!("{eos_sha}  e-4.5.1-a16-20261118715836-community-bluejay.zip\n")),
    );

    let client = MockHttpClient::new(map);
    let mut cache = MetadataCache::new(900);
    let report = search_all_sources("bluejay", false, &client, &mut cache, 1_800_000_000);

    // 1. LineageOS + crDroid + /e/OS + GrapheneOS + CalyxOS all reported cleanly in order.
    assert_eq!(report.connectors.len(), 5);
    assert_eq!(report.unavailable_sources, 0);
    assert_eq!(report.total_builds, 3);

    let ConnectorResult::Available {
        source_id,
        builds,
        cached,
        ..
    } = &report.connectors[0]
    else {
        panic!("expected Available for LineageOS");
    };
    assert_eq!(source_id, "lineageos");
    assert!(!cached);
    assert_eq!(builds[0].android.as_deref(), Some("17"));
    assert!(builds[0].signature.as_deref().is_some_and(|sig| sig
        .contains("LineageOS/update_verifier")
        && !sig.contains("verified by Step 3")));
    assert_eq!(builds[0].auxiliary_files.len(), 1);
    assert_eq!(builds[0].auxiliary_files[0].filename, "boot.img");
    let step3_l2_hint = to_official_inspect_hash_match(&builds[0]).expect("valid L2 hint");
    assert_eq!(
        step3_l2_hint.expected_sha256,
        builds[0].sha256.clone().expect("sha")
    );

    // Pixel official installer links without HTML scraping.
    assert!(matches!(
        &report.connectors[3],
        ConnectorResult::OfficialLinkOnly {
            source_id,
            installer_url,
            ..
        } if source_id == "grapheneos" && installer_url.starts_with("https://grapheneos.org/")
    ));

    // Cache hit avoids redundant upstream network requests within TTL.
    let calls_before_cache = client.calls.get();
    let cached_report = search_all_sources("bluejay", false, &client, &mut cache, 1_800_000_100);
    assert_eq!(client.calls.get(), calls_before_cache);
    assert!(matches!(
        &cached_report.connectors[0],
        ConnectorResult::Available { cached: true, .. }
    ));

    // Rate-limited / failing source shows Unavailable (never "no ROM") and honors Retry-After cooldown.
    let mut err_map = BTreeMap::new();
    err_map.insert(
        "https://download.lineageos.org/api/v2/devices/oriole/builds".to_string(),
        Err(SourceError::RateLimited {
            retry_after_secs: 120,
        }),
    );
    let err_client = MockHttpClient::new(err_map);
    let r_fail = search_lineageos("oriole", &err_client, &mut cache, 1_800_000_000);
    assert!(matches!(
        r_fail,
        ConnectorResult::Unavailable {
            retry_after_secs: Some(120),
            ..
        }
    ));
    let calls_after_rl = err_client.calls.get();
    let r_cooldown = search_lineageos("oriole", &err_client, &mut cache, 1_800_000_010);
    assert_eq!(err_client.calls.get(), calls_after_rl);
    assert!(matches!(
        r_cooldown,
        ConnectorResult::Unavailable {
            retry_after_secs: Some(110),
            ..
        }
    ));

    // /e/OS must never confuse md5sum with sha256 if sidecar is invalid or absent, and reports 503 as Unavailable.
    let mut eos_bad_sidecar = BTreeMap::new();
    eos_bad_sidecar.insert(
        "https://images.ecloud.global/api/v1/moto/community".to_string(),
        ok_json(REAL_SHAPE_EOS_BLUEJAY_JSON),
    );
    eos_bad_sidecar.insert(
        "https://images.ecloud.global/api/v1/moto/official".to_string(),
        Ok(HttpResponse {
            status: 404,
            headers: BTreeMap::new(),
            body: Vec::new(),
        }),
    );
    let eos_client = MockHttpClient::new(eos_bad_sidecar);
    let eos_res = search_eos("moto", &eos_client, &mut cache, 1_800_000_000);
    if let ConnectorResult::Available { builds, .. } = eos_res {
        assert!(
            builds[0].sha256.is_none(),
            "md5sum must never become sha256"
        );
        assert!(to_official_inspect_hash_match(&builds[0]).is_none());
    } else {
        panic!("expected Available with sha256: None");
    }

    let mut eos_outage = BTreeMap::new();
    eos_outage.insert(
        "https://images.ecloud.global/api/v1/badhost/official".to_string(),
        Ok(HttpResponse {
            status: 404,
            headers: BTreeMap::new(),
            body: Vec::new(),
        }),
    );
    eos_outage.insert(
        "https://images.ecloud.global/api/v1/badhost/community".to_string(),
        Err(SourceError::Http("HTTP 503".to_string())),
    );
    let eos_outage_res = search_eos(
        "badhost",
        &MockHttpClient::new(eos_outage),
        &mut cache,
        1_800_000_000,
    );
    assert!(matches!(
        eos_outage_res,
        ConnectorResult::Unavailable { .. }
    ));

    // Off-list download host in crDroid JSON is filtered cleanly; 404 across branches yields empty Available; non-Pixel hides Pixel link cards.
    let cr_res = search_crdroid(
        "salami",
        &MockHttpClient::new(BTreeMap::new()),
        &mut cache,
        1_800_000_000,
    );
    assert!(matches!(cr_res, ConnectorResult::Available { builds, .. } if builds.is_empty()));
    let non_pixel_report = search_all_sources(
        "gta7lite",
        false,
        &MockHttpClient::new(BTreeMap::new()),
        &mut cache,
        1_800_000_000,
    );
    assert_eq!(non_pixel_report.connectors.len(), 3);
}

struct TamperableDownloadFetcher {
    payload: Vec<u8>,
}

impl DownloadFetcher for TamperableDownloadFetcher {
    fn fetch_range(&self, _url: &str, offset: u64) -> Result<DownloadChunk, VaultError> {
        let start = usize::try_from(offset).unwrap_or(self.payload.len());
        Ok(DownloadChunk {
            bytes: self.payload.get(start..).unwrap_or(&[]).to_vec(),
            eof: true,
        })
    }
}

#[test]
fn tampered_downloads_and_offlist_redirects_are_rejected() {
    let dir = test_temp_dir("download");
    let valid_bytes = b"VERIFIED_ROM_ARCHIVE_BYTES";
    let valid_sha = Sha256::digest_hex(valid_bytes);

    let build = RomSourceBuild {
        project: "LineageOS".to_string(),
        version: "24.0".to_string(),
        android: Some("17".to_string()),
        url: "https://mirrorbits.lineageos.org/full/bluejay/rom.zip".to_string(),
        size: Some(valid_bytes.len() as u64),
        sha256: Some(valid_sha),
        signature: None,
        published_at: "2026-12-12T00:00:00Z".to_string(),
        official: true,
        filename: "rom.zip".to_string(),
        auxiliary_files: Vec::new(),
        unverified_claim: None,
        provenance_note: "test".to_string(),
    };

    // Tampered payload bytes MUST fail SHA-256 and remove partial artifact cleanly.
    let mut tampered = valid_bytes.to_vec();
    tampered[0] ^= 0xff;
    let dest = dir.join("rom.zip");
    let err = download_verified_source_build(
        &TamperableDownloadFetcher { payload: tampered },
        &build,
        &dest,
        DEFAULT_SOURCE_DOWNLOAD_HOSTS,
        DEFAULT_SOURCE_DOWNLOAD_SUFFIXES,
    )
    .expect_err("tampered download must fail closed");
    assert!(matches!(
        err,
        SourceError::Vault(VaultError::HashMismatch { .. })
    ));
    assert!(!dest.exists());
    assert!(!dir.join("rom.zip.part").exists());

    // Off-list host URL rejected before network access cleanly.
    let off_list = RomSourceBuild {
        url: "https://evil-mirror.example.net/rom.zip".to_string(),
        ..build.clone()
    };
    assert!(matches!(
        download_verified_source_build(
            &TamperableDownloadFetcher {
                payload: valid_bytes.to_vec()
            },
            &off_list,
            &dest,
            DEFAULT_SOURCE_DOWNLOAD_HOSTS,
            DEFAULT_SOURCE_DOWNLOAD_SUFFIXES,
        ),
        Err(SourceError::Vault(VaultError::UntrustedUrl(_)))
    ));

    // HTTP redirect policy rejects off-list / http:// redirects synchronously via Vault redirect resolver.
    let insecure_scheme = format!("{}://", "http");
    let http_client = ReqwestSourceHttpClient::new().expect("client builds");
    assert!(matches!(
        http_client.get_allowed(
            &format!("{insecure_scheme}download.lineageos.org/api/v2/devices/bluejay/builds"),
            sources::DEFAULT_SOURCE_API_HOSTS,
            &[],
            0,
            4096
        ),
        Err(SourceError::Vault(VaultError::UntrustedUrl(_)))
    ));

    // ReqwestBlockingFetcher configured for mirror downloads rejects off-list URLs cleanly too.
    let dl_client = ReqwestBlockingFetcher::new_with_redirects(
        DEFAULT_SOURCE_DOWNLOAD_HOSTS,
        DEFAULT_SOURCE_DOWNLOAD_SUFFIXES,
        5,
        8 * 1024 * 1024,
        true,
    )
    .expect("rom fetcher builds");
    assert!(matches!(
        dl_client.fetch_range("https://evil.example.org/payload.zip", 0),
        Err(VaultError::UntrustedUrl(_))
    ));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn telegram_path_b_json_fails_closed_against_production_policy() {
    let raw = r#"{
      "schema_version": "rompilot.publisher.v1",
      "key_id": "untrusted-tg-k1",
      "publisher_id": "maintainer-x",
      "channel_handle": "@example_channel",
      "manifest_version": 1,
      "issued_at": "2026-12-15T00:00:00Z",
      "expires_at": "2026-12-30T00:00:00Z",
      "payload_json": "{\"codename\":\"bluejay\",\"project\":\"Test\",\"version\":\"1.0\",\"download_url\":\"https://download.lineageos.org/x.zip\",\"sha256\":\"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\",\"bytes\":123,\"published_at\":\"2026-12-15T00:00:00Z\"}",
      "signature_hex": "00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000"
    }"#;
    let parsed = SignedPublisherManifest::from_json(raw).expect("parses JSON wrapper");
    let prod_policy = PublisherTrustPolicy::production_pinned(
        Some("2026-12-16T00:00:00Z".to_string()),
        DEFAULT_SOURCE_DOWNLOAD_HOSTS
            .iter()
            .map(|s| (*s).to_string())
            .collect(),
        DEFAULT_SOURCE_DOWNLOAD_SUFFIXES
            .iter()
            .map(|s| (*s).to_string())
            .collect(),
    );
    assert!(matches!(
        parsed.verify_with_policy(None, &prod_policy, Some("bluejay")),
        Err(SourceError::UntrustedPublisherKey(_))
    ));
}

#[test]
fn telegram_path_b_rejects_unpinned_custom_key_without_dev_override_and_conflicting_pinned_key() {
    use registry::{EphemeralSigningKey, PinnedVerifyingKey};
    use sources::PublisherPayload;

    let pinned_signer = EphemeralSigningKey::from_seed([0x91; 32]);
    let other_signer = EphemeralSigningKey::from_seed([0x92; 32]);
    let pinned_hex = pinned_signer.verifying_key().to_hex();
    let other_hex = other_signer.verifying_key().to_hex();

    let payload = PublisherPayload {
        codename: "bluejay".to_string(),
        project: "LineageOS-Maintainer".to_string(),
        version: "24.0-unofficial".to_string(),
        android: Some("17".to_string()),
        download_url: "https://download.lineageos.org/full/bluejay/rom.zip".to_string(),
        sha256: "d".repeat(64),
        bytes: 1_200_000_000,
        published_at: "2026-12-15T12:00:00Z".to_string(),
        maintainer_claim: None,
    };

    let payload_json = serde_json::to_string(&payload).expect("serialize payload");

    let mut pinned_manifest = SignedPublisherManifest {
        schema_version: sources::PUBLISHER_MANIFEST_SCHEMA_VERSION.to_string(),
        key_id: "pinned-k1".to_string(),
        publisher_id: "maintainer-alice".to_string(),
        channel_handle: "@alice_builds".to_string(),
        manifest_version: 1,
        issued_at: "2026-12-15T12:00:00Z".to_string(),
        expires_at: "2026-12-30T12:00:00Z".to_string(),
        payload_json: payload_json.clone(),
        signature_hex: String::new(),
    };
    pinned_manifest.signature_hex = pinned_signer.sign_hex(&pinned_manifest.signing_payload());

    let mut unpinned_manifest = SignedPublisherManifest {
        schema_version: sources::PUBLISHER_MANIFEST_SCHEMA_VERSION.to_string(),
        key_id: "unpinned-k1".to_string(),
        publisher_id: "maintainer-bob".to_string(),
        channel_handle: "@bob_builds".to_string(),
        manifest_version: 1,
        issued_at: "2026-12-15T12:00:00Z".to_string(),
        expires_at: "2026-12-30T12:00:00Z".to_string(),
        payload_json,
        signature_hex: String::new(),
    };
    unpinned_manifest.signature_hex = other_signer.sign_hex(&unpinned_manifest.signing_payload());

    let policy = PublisherTrustPolicy {
        pinned_keys: vec![PinnedVerifyingKey {
            key_id: "pinned-k1".to_string(),
            verifying_key_hex: pinned_hex,
        }],
        publisher_bindings: Vec::new(),
        revoked_key_ids: Default::default(),
        current_utc: Some("2026-12-16T00:00:00Z".to_string()),
        allow_unpinned_custom_key: true,
        allowed_download_hosts: DEFAULT_SOURCE_DOWNLOAD_HOSTS
            .iter()
            .map(|s| (*s).to_string())
            .collect(),
        allowed_download_host_suffixes: DEFAULT_SOURCE_DOWNLOAD_SUFFIXES
            .iter()
            .map(|s| (*s).to_string())
            .collect(),
    };

    // Conflicting supplied key must fail even when key_id is pinned.
    assert!(matches!(
        pinned_manifest.verify_with_policy(Some(&other_hex), &policy, Some("bluejay")),
        Err(SourceError::UntrustedPublisherKey(ref kid)) if kid == "pinned-k1"
    ));

    // Unpinned key with allow_unpinned_custom_key=true must STILL fail unless `dev-key-override` is enabled.
    let unpinned_res =
        unpinned_manifest.verify_with_policy(Some(&other_hex), &policy, Some("bluejay"));
    #[cfg(not(feature = "dev-key-override"))]
    assert!(matches!(
        unpinned_res,
        Err(SourceError::UntrustedPublisherKey(ref kid)) if kid == "unpinned-k1"
    ));
    #[cfg(feature = "dev-key-override")]
    assert!(matches!(
        unpinned_res,
        Ok(verified) if verified.trust_tier == registry::TrustTier::CustomKeyUnpinned
    ));
}

#[test]
fn crdroid_discovers_branch_17_0_and_maps_sdk_37_to_android_17() {
    let crdroid_17_json = r#"{
      "response": [
        {
          "oem": "Google",
          "device": "Pixel 6a",
          "filename": "crDroidAndroid-17.0-20261220-bluejay-v13.0.zip",
          "download": "https://sourceforge.net/projects/crdroid/files/bluejay/13.x/crDroidAndroid-17.0-20261220-bluejay-v13.0.zip/download",
          "timestamp": 1797724800,
          "sha256": "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee",
          "size": 1700000000,
          "version": "13.0",
          "os_sdk_level": 37,
          "buildtype": "Official"
        },
        {
          "oem": "Google",
          "device": "Pixel 6a",
          "filename": "crDroidAndroid-17.0-20261219-bluejay-v13.0.zip",
          "download": "https://sourceforge.net/projects/crdroid/files/bluejay/13.x/crDroidAndroid-17.0-20261219-bluejay-v13.0.zip/download",
          "timestamp": 1797638400,
          "sha256": "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
          "size": 1700000000,
          "version": "13.0",
          "buildtype": "Official"
        }
      ]
    }"#;

    let mut map = BTreeMap::new();
    map.insert(
        "https://raw.githubusercontent.com/crdroidandroid/android_vendor_crDroidOTA/17.0/bluejay.json"
            .to_string(),
        ok_json(crdroid_17_json),
    );
    let client = MockHttpClient::new(map);
    let mut cache = MetadataCache::new(900);
    let res = search_crdroid("bluejay", &client, &mut cache, 1_800_000_000);
    let ConnectorResult::Available { builds, .. } = res else {
        panic!("expected Available for crDroid 17.0");
    };
    assert_eq!(builds.len(), 2);
    assert_eq!(builds[0].android.as_deref(), Some("17"));
    assert_eq!(builds[1].android.as_deref(), Some("17"));
    assert!(builds[0].provenance_note.contains("branch 17.0"));
}

#[test]
#[ignore = "Requires live network connectivity to download.lineageos.org"]
fn live_lineageos_reference_bluejay_api_matches_real_schema() {
    let client = ReqwestSourceHttpClient::new().expect("client builds");
    let mut cache = MetadataCache::default();
    let res = search_lineageos(
        "bluejay",
        &client,
        &mut cache,
        sources::current_epoch_secs(),
    );
    let ConnectorResult::Available { builds, .. } = res else {
        panic!("expected live Available result for bluejay, got: {res:?}");
    };
    assert!(!builds.is_empty(), "bluejay must return real builds");
    assert_eq!(builds[0].project, "LineageOS");
    assert!(builds[0].official);
    assert!(builds[0].url.starts_with("https://"));
    assert!(builds[0].sha256.is_some());
    assert!(!builds[0].filename.is_empty());
    println!(
        "LIVE_LINEAGEOS_OK count={} latest_version={} android={:?} filename={} size={:?} sha_prefix={}",
        builds.len(),
        builds[0].version,
        builds[0].android,
        builds[0].filename,
        builds[0].size,
        builds[0].sha256.as_deref().and_then(|s| s.get(..12)).unwrap_or("")
    );
}

struct EchoSourceClient {
    body: Vec<u8>,
}

impl SourceHttpClient for EchoSourceClient {
    fn get_allowed(
        &self,
        url: &str,
        allowed_hosts: &[&str],
        allowed_host_suffixes: &[&str],
        _max_redirects: usize,
        _max_bytes: usize,
    ) -> Result<HttpResponse, SourceError> {
        vault::validate_https_allowlisted_url_with_suffixes(
            url,
            allowed_hosts,
            allowed_host_suffixes,
        )?;
        Ok(HttpResponse {
            status: 200,
            headers: BTreeMap::new(),
            body: self.body.clone(),
        })
    }
}

#[test]
fn adversarial_json_urls_and_fuzz_seeds_fail_closed_without_panicking() {
    let prod_policy = PublisherTrustPolicy::production_pinned(
        Some("2026-12-16T00:00:00Z".to_string()),
        DEFAULT_SOURCE_DOWNLOAD_HOSTS
            .iter()
            .map(|s| (*s).to_string())
            .collect(),
        DEFAULT_SOURCE_DOWNLOAD_SUFFIXES
            .iter()
            .map(|s| (*s).to_string())
            .collect(),
    );

    // Every deterministic fuzz seed parses or fails cleanly and can never surface an untrusted URL.
    let corpus_dir =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fuzz/corpus/sources_json");
    let mut seed_count = 0usize;
    for entry in fs::read_dir(&corpus_dir).expect("sources_json fuzz corpus dir") {
        let path = entry.expect("dir entry").path();
        if !path.is_file() {
            continue;
        }
        seed_count += 1;
        let bytes = fs::read(&path).expect("read seed");
        let text = String::from_utf8_lossy(&bytes);
        let _ = validate_no_telegram_scraping_url(text.as_ref());
        if let Ok(manifest) = SignedPublisherManifest::from_json(text.as_ref()) {
            assert!(
                manifest
                    .verify_with_policy(None, &prod_policy, Some("bluejay"))
                    .is_err(),
                "seed {} must not verify under production policy",
                path.display()
            );
        }

        let client = EchoSourceClient {
            body: bytes.clone(),
        };
        let mut cache = MetadataCache::new(900);
        let results = [
            (
                "lineageos",
                search_lineageos("bluejay", &client, &mut cache, 1_800_000_000),
            ),
            (
                "crdroid",
                search_crdroid("bluejay", &client, &mut cache, 1_800_000_000),
            ),
            (
                "eos",
                search_eos("bluejay", &client, &mut cache, 1_800_000_000),
            ),
        ];
        for (name, result) in results {
            if let ConnectorResult::Available { builds, .. } = result {
                for build in builds {
                    assert!(
                        vault::validate_https_allowlisted_url_with_suffixes(
                            &build.url,
                            DEFAULT_SOURCE_DOWNLOAD_HOSTS,
                            DEFAULT_SOURCE_DOWNLOAD_SUFFIXES,
                        )
                        .is_ok(),
                        "seed {} {name} build URL must be allowlisted: {}",
                        path.display(),
                        build.url
                    );
                    assert!(
                        validate_no_telegram_scraping_url(&build.url).is_ok(),
                        "seed {} {name} build URL must not be scraping: {}",
                        path.display(),
                        build.url
                    );
                    for aux in build.auxiliary_files {
                        assert!(vault::validate_https_allowlisted_url_with_suffixes(
                            &aux.url,
                            DEFAULT_SOURCE_DOWNLOAD_HOSTS,
                            DEFAULT_SOURCE_DOWNLOAD_SUFFIXES,
                        )
                        .is_ok());
                    }
                }
            }
        }
    }
    assert!(
        seed_count >= 8,
        "expected >= 8 sources_json fuzz seeds, found {seed_count}"
    );

    // Deeply nested JSON is rejected at serde recursion limit, never stack-overflows.
    let deep = format!("{}0{}", "[".repeat(500), "]".repeat(500));
    let deep_client = EchoSourceClient {
        body: deep.clone().into_bytes(),
    };
    let mut cache = MetadataCache::new(900);
    assert!(matches!(
        search_lineageos("bluejay", &deep_client, &mut cache, 1_800_000_000),
        ConnectorResult::Unavailable { .. }
    ));
    assert!(matches!(
        search_crdroid("bluejay", &deep_client, &mut cache, 1_800_000_000),
        ConnectorResult::Unavailable { .. }
    ));
    assert!(matches!(
        search_eos("bluejay", &deep_client, &mut cache, 1_800_000_000),
        ConnectorResult::Unavailable { .. }
    ));
    assert!(matches!(
        SignedPublisherManifest::from_json(&deep),
        Err(SourceError::InvalidPublisherManifest(_))
    ));

    // Huge numeric fields / malformed URL authority smuggling stay filtered across every connector.
    let malicious_urls = [
        "https://sourceforge.net@evil.example/x.zip",
        "https://user:pass@sourceforge.net/x.zip",
        "https://sourceforge.net\\@evil.example/x.zip",
        "https://sourceforge.net:8443/x.zip",
        "https://sourceforge.net:0443/x.zip",
        "https://sourceforge.net:/x.zip",
        "https://sourceforge.net%40evil.example/x.zip",
        "https://evil.example/?u=https://sourceforge.net/x.zip",
        "https://sourceforge.net.evil.example/x.zip",
        "https://download.lineageos.org@evil.example/x.zip",
        "https://images.ecloud.global@evil.example/x.zip",
        "https://t.me/s/evil_channel/1",
        "http://sourceforge.net/x.zip",
        "https:///x.zip",
    ];
    let crdroid_entries: Vec<serde_json::Value> = malicious_urls
        .iter()
        .enumerate()
        .map(|(idx, url)| {
            serde_json::json!({
                "filename": format!("evil-{idx}.zip"),
                "download": url,
                "sha256": "a".repeat(64),
                "size": 120,
                "timestamp": 1_797_000_000u64,
                "version": "1.0",
                "os_sdk_level": 35,
                "buildtype": "Official"
            })
        })
        .collect();
    let crdroid_body = serde_json::to_vec(&serde_json::json!({"response": crdroid_entries}))
        .expect("serialize crdroid feed");
    let crdroid_client = EchoSourceClient { body: crdroid_body };
    let mut cache = MetadataCache::new(900);
    let res = search_crdroid("bluejay", &crdroid_client, &mut cache, 1_800_000_000);
    match res {
        ConnectorResult::Available { builds, .. } => assert!(builds.is_empty()),
        other => panic!("unexpected crdroid result {other:?}"),
    }

    let lineage_entries: Vec<serde_json::Value> = malicious_urls
        .iter()
        .enumerate()
        .map(|(idx, url)| {
            serde_json::json!({
                "date": "2026-12-20",
                "datetime": 1_797_000_000u64,
                "version": "24.0",
                "files": [{
                    "filename": format!("lineage-24.0-evil-{idx}.zip"),
                    "url": url,
                    "sha256": "b".repeat(64),
                    "size": 120,
                    "os_sdk_level": 36,
                    "type": "nightly"
                }]
            })
        })
        .collect();
    let lineage_body = serde_json::to_vec(&lineage_entries).expect("serialize lineage feed");
    let lineage_client = EchoSourceClient { body: lineage_body };
    let mut cache = MetadataCache::new(900);
    let res = search_lineageos("bluejay", &lineage_client, &mut cache, 1_800_000_000);
    match res {
        ConnectorResult::Available { builds, .. } => assert!(builds.is_empty()),
        other => panic!("unexpected lineage result {other:?}"),
    }

    let eos_entries: Vec<serde_json::Value> = malicious_urls
        .iter()
        .enumerate()
        .map(|(idx, url)| {
            serde_json::json!({
                "filename": format!("e-evil-{idx}.zip"),
                "url": url,
                "version": "1.0",
                "android_version": "16",
                "size": 120,
                "datetime": 1_797_000_000u64,
                "romtype": "community"
            })
        })
        .collect();
    let eos_body = serde_json::to_vec(&serde_json::json!({"response": eos_entries}))
        .expect("serialize eos feed");
    let eos_client = EchoSourceClient { body: eos_body };
    let mut cache = MetadataCache::new(900);
    let res = search_eos("bluejay", &eos_client, &mut cache, 1_800_000_000);
    match res {
        ConnectorResult::Available { builds, .. } => assert!(builds.is_empty()),
        other => panic!("unexpected eos result {other:?}"),
    }

    // Huge numeric fields in otherwise-shaped feeds are parse errors, not panics or wrong hashes.
    let huge_feed = br#"{"response":[{"filename":"huge.zip","download":"https://sourceforge.net/x.zip","sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","size":999999999999999999999999999999999999,"timestamp":9999999999999999999999999999999999,"version":"1.0"}]}"#;
    let huge_client = EchoSourceClient {
        body: huge_feed.to_vec(),
    };
    let mut cache = MetadataCache::new(900);
    assert!(matches!(
        search_crdroid("bluejay", &huge_client, &mut cache, 1_800_000_000),
        ConnectorResult::Unavailable { .. }
    ));
}
