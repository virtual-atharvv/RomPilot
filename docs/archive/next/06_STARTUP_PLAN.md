# Startup plan

Hard truth: there is a lot of code and no evidence yet that anyone wants it. A one-click flasher alone is unlikely to be a venture-scale company: vendors keep restricting unlocking and official projects ship their own installers. It can still be a respected open-source product.

## Hypothesis
People who get ROMs from community channels cannot tell whether a file is right for their exact variant, and fear bricking. **"Drop it in, know before you flash."** Untested.

## Status on `main`
- **Software & prep kit merged (`main`):** Shareable `<FILE>`/`[IP_REDACTED]` check & scout reports, per-codename Public Device Readiness Page generator (`VerdictScreen`, `crates/probe::report`), offline strictly non-uploading `LocalCheckMetrics` (`crates/probe::metrics`, resettable in UI), `"Signed by <publisher> — NOT vouched safe"` maintainer badge copy (`SourcesScreen`), and [`docs/validation/`](../../validation/interview-script.md) prep kit.

## Open validation sprint (before adding new roadmap features)
- `[VALIDATION]` Talk to `15` people who recently flashed or bricked a phone using [`docs/validation/interview-script.md`](../../validation/interview-script.md) (ask about their last flash, never whether they like RomPilot; success bar: `>= 8/15` describe a real wrong-file problem).
- `[VALIDATION]` Hand-check `30` real user-supplied ROM files with `Drop & Check` and record verdict, missing evidence, and returning-user counts in [`docs/validation/file-check-tracker.csv`](../../validation/file-check-tracker.csv) (success bar: `>= 5` return with a second file).
- `[VALIDATION]` Ask `3` ROM maintainers if they would publish a signed `rompilot.json` using [`docs/validation/outreach-templates.md`](../../validation/outreach-templates.md) (success bar: `>= 1` maintainer `"yes"`, feeding `[EXTERNAL]` Path B onboarding in Step 4).
- `[VALIDATION]` Request group-admin permission and share outreach posts strictly in compliant Android communities per [`docs/validation/outreach-templates.md`](../../validation/outreach-templates.md).

## Metrics
North star: **files checked per week by returning users**. Track locally (`LocalCheckMetrics` + field sprint tracker): share refused with a reason, wrong "fits" results (target `0`), scans per new device, install success per recipe, and unrecovered bricks (target `0`).

## Moat and money
The moat is real-device fixtures, reviewed recipes and maintainer relationships, not code. Start with sponsorship. Test a paid tool for refurbishers reviving old phones. Never sell a verdict or a ranking.
