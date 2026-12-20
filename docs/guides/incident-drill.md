# Incident Drill (tabletop, no hardware required)

A quarterly / pre-release tabletop exercise for Prompt 2's parallel **Security** track. It
rehearses decisions and document paths only — no devices, no keys, no live traffic. Record the
outcome (date, participants by role, gaps found, follow-ups) in the release issue or
`docs/audit/`; a drill that finds no gaps is a drill that was too easy.

**Roles (fill per drill, no names stored here):** incident lead (owner), scribe (timestamps +
decisions), comms (drafts only — nothing posts during a drill).

**Universal first five minutes (all scenarios):**

1. Freeze: stop write testing and stop distributing the implicated artifact/bundle.
2. Start the log: UTC timestamps, reporter, app version, bundle `key_id`/`bundle_version`,
   device codename/model — **redacted only** (no serials, IMEI, MACs, IPs, home paths).
3. P0 rules from the incident playbook: never relock the bootloader (S7), recover only via the
   verified stock image on disk or official vendor rescue.
4. Decide: is anyone's device at risk **now**? If yes, the recall/advisory path (below) starts
   before root-cause analysis.

## Scenario cards

### 1. Brick report from a test-build user

- Freeze all test builds; preserve the redacted Step 5 journal + dry-run preview the user ran.
- Walk the Lifeline recovery path in [`v0.5-lifeline-recovery.md`](./v0.5-lifeline-recovery.md)
  as a paper exercise: would the guide alone have recovered this device? Note every ambiguous step.
- Stop rule: any unrecovered brick pauses write testing (Prompt 2 §7) until root cause is found.
- Exit drill when: freeze + evidence list + guide gaps are written down, with owners per gap.

### 2. Suspected registry/update key compromise

- Assume compromise until disproven. Owner starts revocation-first sequence in
  [`registry-recall-runbook.md`](./registry-recall-runbook.md) §B (new key → ship → revoke old).
- Draft (do not publish in drill discussion beyond the room) the Security Advisory skeleton:
  affected versions, action for users (update immediately, do not flash from older bundles).
- Check the offline backups exist per key-ceremony §5 — location known to owner, never written here.

### 3. Bad recipe hash discovered in a signed bundle

- Walk recall runbook §A end-to-end on paper, including the floor-raising app PR (A5) and the
  clean-machine verification pair (new bundle accepted / verdict not `Supported`; old bundle rejected).
- Confirm the compromised-device set: which codenames/SHAs, which bundle versions, which channels carried it.

### 4. Update-manifest signature failures in the field

- Triage: expired manifest vs revoked key vs clock error vs genuine tamper (updater error kinds).
- Verify the app fails closed (`UpdateUntrustedKey`/`UpdateSignatureInvalid` paths) and never
  installs; draft the user-facing explanation with the exact error string users should report.

## Drill record template

| Field | Entry |
|---|---|
| Date (UTC) / scenario | |
| Participants (roles) | |
| Decisions taken + timestamps | |
| Document gaps found (file:line) | |
| Follow-up issues/PRs created | |
| Open items carried to next drill | |
