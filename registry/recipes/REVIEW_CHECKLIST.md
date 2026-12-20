# Device Recipe Review Checklist

Every pull request adding or modifying a recipe in `registry/recipes/` or a brand policy in `registry/brands/` MUST pass every check below and clear `python3 -B scripts/validate_registry.py --self-test && python3 -B scripts/validate_registry.py` before review.

## 1. Layout & Naming

- [ ] **One file per device (`registry/recipes/<codename>.json`):** Filename matches `codename` (regex `^[A-Za-z0-9._-]+$`).
- [ ] **Strict `1.x.y` schema compliance:** Passes [`../recipe.schema.json`](../recipe.schema.json) (`format_version: "1.0.0"`, `"additionalProperties": false`).
- [ ] **Brand-wide policies separated (`registry/brands/<brand>.json`):** Brand-level unlock lockdowns or approval quotas live under [`../brands/`](../brands/) matching [`../brand-policy.schema.json`](../brand-policy.schema.json) (ADR [`0012`](../../docs/adr/0012-brand-unlock-policy-and-provenance-schema.md)), never stuffed into fake device recipes.

## 2. Exact Identity & Variant Constraints (S1, S2, S10)

- [ ] **Codename & model exact match:** `codename` matches Android (`ro.product.device` / `ro.build.product`) and fastboot (`product`), and `models` (`minItems: 1`) lists exact vendor model identifiers.
- [ ] **SKUs & carrier exclusions explicit:** `skus` lists supported hardware SKUs (when applicable), and `variant_constraints` (`blocked_carriers`, `allowed_regions`, `blocked_project_ids`) excludes locked carrier SKUs (e.g., Verizon `GB62Z`, T-Mobile `KB2007`).
- [ ] **`unlock_policy` aligned with Rust Serde:** `unlock_policy.kind = "allowed"` omits `reason`; `"requires_vendor_approval"` and `"blocked"` include a clear, non-empty `reason`.

## 3. Primary-Source Provenance & Digests (S3, S4, S6, D-014)

- [ ] **Primary `https://` URL + UTC `YYYY-MM-DD` date on every fact:** Every claimed codename, model/SKU split, firmware prerequisite, anti-rollback rule, ROM SHA-256/byte count, and stock-restore entry cites a primary vendor spec, official install doc, or build API (e.g., `download.lineageos.org/api/v2/devices/<codename>/builds`) with retrieval date (`YYYY-MM-DD` UTC) in `hardware_attestation.notes`.
- [ ] **No bulk wiki vendoring & no forum scraping:** Follow ADR [`0014`](../../docs/adr/0014-lineage-wiki-licence-and-scout-distribution.md) — never copy bulk `lineage_wiki` prose or unverified forum posts, and never invent SHA-256 hashes or byte lengths when an upstream mirror omits them (omit optional `stock_restore` / note the omission honestly).
- [ ] **Valid SHA-256 & positive sizes:** Every `roms[]` entry, `boot_partitions[]` item, and `stock_restore` image specifies lowercase 64-char hex `sha256` and positive integer byte counts, with safe basenames only (`archive_filename`, `image_filename` free of `..`, `/`, `\`).

## 4. S8 Critical-Partition Gate

- [ ] **S8 critical partitions require explicit flag:** Partitions in `CRITICAL_PARTITIONS_S8` (`bootloader`, `radio`, `modem`, `xbl`, `xbl_config`, `abl`, `tz`, `hyp`, `devcfg`, `pmic`, `aop`, `keymaster`, `qupfw`, `uefisecapp`, `shrm`, `cpucp`, `featenabler`, `imagefv`, `multiimgoem`, `multiimgqti`, `frp`, `persist`, `devinfo`, `modemst1`, `modemst2`, `fsg`, `fsc`, `efs`, `nvram`, `sbl1`, `rpm`, `preloader`, `lk`, `pvmfw`, `super`, including `_a`/`_b` slot suffixes) MUST NOT be listed unless the reviewed recipe explicitly sets `"allow_critical_partition": true` with primary-source justification in `hardware_attestation.notes`.
- [ ] **Standard partitions stay `false`:** Normal partitions (`boot`, `dtbo`, `vendor_boot`, `vbmeta`, `recovery`) set `"allow_critical_partition": false`.

## 5. Zero Shell Injection Tokens & Typed Actions (S11)

- [ ] **Typed `actions` only:** `actions` (`minItems: 1`) uses solely `UnlockGuidance`, `RebootBootloader`, `FlashPartition`, `VerifyBoot`.
- [ ] **Zero shell command strings:** Rejects `&&`, `||`, `$(`, `${`, `| bash`, `| sh`, `#!/`, `; rm`, `; sh`, `flash_all.sh`, `flash-all.bat`, `powershell`, or path traversal tokens anywhere in recipe or brand JSON fields.

## 6. `experimental: true` Default & Offline Signature Flow

- [ ] **Unattested drafts MUST remain experimental:** Until physically attested on real hardware, every recipe MUST keep `"experimental": true`, `"hardware_attested": false`, `"tested_units": 0`, and `"unsigned: owner signs offline"` in `hardware_attestation.notes`.
- [ ] **Hardware attestation bar:** Flipping `"hardware_attested": true` (`experimental: false`, `tested_units >= 1`) requires attached redacted Scan/Lifeline/Install logs from physical hardware testing ([`02_FIRST_REAL_PHONE.md`](../../docs/archive/next/02_FIRST_REAL_PHONE.md) / [`05_REAL_FLASH.md`](../../docs/archive/next/05_REAL_FLASH.md)).
- [ ] **Offline owner signature flow (`crates/signer`):** Pull requests commit unsigned JSON drafts only — never commit private keys or test-key bundles. After PR review and hardware attestation, the owner wraps selected recipes into a JSON array (`jq -s '.' registry/recipes/<codename>.json > /tmp/recipes.json`) and signs offline per [`docs/security/key-ceremony.md`](../../docs/security/key-ceremony.md) (`rompilot-signer sign-registry ...` followed by `rompilot-signer verify --kind registry ...`).
