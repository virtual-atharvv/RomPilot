# Community & Maintainer Outreach Templates ([`06_STARTUP_PLAN.md`](../archive/next/06_STARTUP_PLAN.md))

> [!IMPORTANT]
> **Prep copy only (`[VALIDATION]`):** Do not contact anyone from automated sessions or post links in groups without explicit moderator/admin approval (`"Post only where group admins allow it"`). Respect every Telegram group, XDA thread, subreddit, and Discord server rule on self-promotion and off-topic links.

---

## 1. Admin / Moderator Permission Request (Send FIRST Before Any Group Post)

> Hi [Admin/Mod Name],
>
> I'm building an open-source, read-only desktop & Android inspection tool (GPL-3.0, still pre-alpha — flashing stays disabled) focused on checking ROM ZIP/image compatibility (`pre-device`, partition headers, firmware/rollback notes, SHA-256 origin) before someone flashes.
>
> I want to talk with ~15 people who recently flashed or ran into a wrong-file/bootloop issue to understand where current checks fail, and optionally run free offline file checks by hand without collecting personal identifiers.
>
> Would a short research post asking people about their last flash experience be okay under this group's rules? Totally fine if not — thanks either way!

---

## 2. Group-Rule-Compliant Community Post (Use ONLY After Admin Approval)

> **Research question for anyone who flashed a ROM or firmware recently (or hit a soft-brick)**
>
> I'm collecting real-world failure stories for an open-source compatibility checker (**not** a flasher yet, nothing runs on your phone's bootloader):
>
> 1. On your **last flash or brick**, which phone variant did you have and where did the file come from?
> 2. What was the hardest detail to verify before flashing (variant SKU like US/EU/T-Mobile, Android firmware version prerequisite, extra `dtbo`/`vendor_boot` images, or official checksums)?
> 3. *(Optional)* If you have an OTA/fastboot ZIP or `.img` file you're unsure about, drop the filename/hash or official link in a reply or DM (after permission) and I'll run a read-only check by hand and share what matches and what **cannot** be proved (malware cannot be ruled out on unverified builds).
>
> *No ads, no telemetry, no exploit/unlock-bypass tools.*

---

## 3. Direct Outreach to 3 Custom ROM Maintainers (Telegram Path B Inquiry)

> Hi [Maintainer Name],
>
> Appreciate your work maintaining [ROM/Device]. I'm building RomPilot (GPL-3.0, Rust + Tauri) to stop users from flashing wrong-variant Telegram/forum zips by verifying codename, partition metadata, and hashes offline.
>
> Instead of scraping `t.me/s/` channels (which breaks privacy & Telegram rules), RomPilot supports an **opt-in offline-signed `rompilot.json` manifest** pointing to your official download URL + SHA-256 (`crates/signer` runs locally on your machine; only your public key would be pinned). We explicitly display the badge **`"Signed by <publisher> — NOT vouched safe"`** and mark test notes as maintainer claims, not guarantees.
>
> We're validating whether maintainers actually find this useful before locking our publisher flow (`06_STARTUP_PLAN.md`). If you have 5 minutes, would you consider publishing a signed `rompilot.json` for one test build — or tell me honestly why this wouldn't fit your workflow?
>
> Docs if curious: `docs/publishers/README.md` (zero obligation).
