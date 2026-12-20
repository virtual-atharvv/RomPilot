# 15-Person User Validation Interview Script ([`06_STARTUP_PLAN.md`](../archive/next/06_STARTUP_PLAN.md))

> [!IMPORTANT]
> **Prep kit only (`[VALIDATION]`):** Do not pitch features, show mocks upfront, or ask *"Would you use RomPilot?"*. Ask only about **concrete past events** ("last time you flashed or bricked a phone"). Record anonymized IDs (`P01`–`P15`) with **zero** personal names, emails, handles, IMEIs, or serial numbers.

---

## Success Criteria (before writing more roadmap features)
- Complete **15** interviews with people who flashed a custom ROM, updated stock manually, or soft-bricked/bricked a phone recently.
- Also log **30** real files checked by hand in [`file-check-tracker.csv`](./file-check-tracker.csv).
- Target signal to continue (`06_STARTUP_PLAN.md`): **>= 8 of 15** describe a real wrong-file or variant-mismatch problem, **>= 5** return with a second file to check, and **>= 1** ROM maintainer agrees to sign `rompilot.json`.

---

## Interview Flow (15–20 Minutes)

### 1. Consent & Context (2 min)
1. *"Thanks for taking 15 minutes. I'm researching how people verify Android ROM/firmware files before flashing. I won't collect your name or device serial — only notes on the workflow. Is that okay?"*
2. *"Which phone brand, model number, and region/carrier variant did you flash or try to flash most recently?"*

### 2. Reconstruct the Last Flash or Brick (5 min)
3. *"Walk me through the last time you downloaded a ROM, stock firmware, or recovery image — where did you find the link?"* (Official site, Telegram channel, XDA, random mirror?)
4. *"How did you decide that exact `.zip` or `.img` matched your variant and firmware level before running `fastboot` or sideload?"*
5. *"What happened step by step once you started unlocking or flashing?"*

### 3. Friction, Wrong Files & Fear of Bricking (5 min)
6. *"Did you hit a mismatch, error, bootloop, anti-rollback scare, or missing partition (for example `dtbo`/`vendor_boot`/`vbmeta`/carrier variant) on that try or an earlier phone?"*
7. *"What turned out to be the detail you couldn't tell just by looking at the filename or Telegram post?"*
8. *"How did you recover (stock firmware, MSM/Odin/flash tool, second phone, repair shop), and how long did it take?"*

### 4. File-Check Wedge Behavior (3 min — observe behavior, do not sell)
9. *"Next time someone posts a ZIP in Telegram or a forum, what would you check before trusting it against your phone?"*
10. *"If you want a sanity check on a ROM ZIP or stock image you already downloaded, you can send/show me the `metadata` / hash / link and I'll run an offline structural check by hand and tell you what matches and what can't be proved."* *(Observe whether they actually bring a file — and later whether they return with a 2nd file.)*

---

## Anonymized Tally Sheet (`P01`–`P15`)

| Participant ID | Brand / Variant Discussed | Source Used | Described Wrong-File / Mismatch Problem? (Y/N) | Returned With >= 2nd File? (Y/N) | Key Unknown Detail Missed Before Flash |
|---|---|---|---|---|---|
| P01 | | | | | |
| P02 | | | | | |
| P03 | | | | | |
| P04 | | | | | |
| P05 | | | | | |
| P06 | | | | | |
| P07 | | | | | |
| P08 | | | | | |
| P09 | | | | | |
| P10 | | | | | |
| P11 | | | | | |
| P12 | | | | | |
| P13 | | | | | |
| P14 | | | | | |
| P15 | | | | | |
