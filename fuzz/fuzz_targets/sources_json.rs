#![no_main]

use libfuzzer_sys::fuzz_target;
use registry::TrustTier;
use sources::connectors::{search_crdroid, search_eos, search_lineageos};
use sources::{
    validate_no_telegram_scraping_url, HttpResponse, MetadataCache, PublisherTrustPolicy,
    SignedPublisherManifest, SourceError, SourceHttpClient, DEFAULT_SOURCE_DOWNLOAD_HOSTS,
    DEFAULT_SOURCE_DOWNLOAD_SUFFIXES, MAX_FEED_RESPONSE_BYTES,
};
use std::collections::BTreeMap;

struct MockSourceClient<'a> {
    body: &'a [u8],
}

impl SourceHttpClient for MockSourceClient<'_> {
    fn get_allowed(
        &self,
        _url: &str,
        _allowed_hosts: &[&str],
        _allowed_host_suffixes: &[&str],
        _max_redirects: usize,
        max_bytes: usize,
    ) -> Result<HttpResponse, SourceError> {
        let len = self.body.len().min(max_bytes);
        Ok(HttpResponse {
            status: 200,
            headers: BTreeMap::new(),
            body: self.body[..len].to_vec(),
        })
    }
}

fuzz_target!(|data: &[u8]| {
    if data.is_empty() || data.len() > MAX_FEED_RESPONSE_BYTES {
        return;
    }

    let text = String::from_utf8_lossy(data);
    let _ = validate_no_telegram_scraping_url(text.as_ref());

    if let Ok(manifest) = SignedPublisherManifest::from_json(text.as_ref()) {
        let policy = PublisherTrustPolicy::production_pinned(
            Some("2026-12-18T00:00:00Z".to_string()),
            DEFAULT_SOURCE_DOWNLOAD_HOSTS
                .iter()
                .map(|s| (*s).to_string())
                .collect(),
            DEFAULT_SOURCE_DOWNLOAD_SUFFIXES
                .iter()
                .map(|s| (*s).to_string())
                .collect(),
        );
        if let Ok(verified) = manifest.verify_with_policy(None, &policy, Some("bluejay")) {
            assert_eq!(verified.trust_tier, TrustTier::PinnedProductionKey);
        }
    }

    let client = MockSourceClient { body: data };
    let mut cache = MetadataCache::default();
    let _ = search_lineageos("bluejay", &client, &mut cache, 1_766_000_000);
    let mut cache = MetadataCache::default();
    let _ = search_crdroid("bluejay", &client, &mut cache, 1_766_000_000);
    let mut cache = MetadataCache::default();
    let _ = search_eos("bluejay", &client, &mut cache, 1_766_000_000);
});
