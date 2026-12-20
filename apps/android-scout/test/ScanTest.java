// SPDX-License-Identifier: GPL-3.0-only
package dev.rompilot.scout;

import java.io.ByteArrayOutputStream;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.List;
import java.util.Map;

/** Run with test.sh. Plain asserts, no test framework. */
public final class ScanTest {
    public static void main(String[] args) throws Exception {
        Map<String, String> p = Scan.parseGetprop("[ro.product.device]: [beryllium]\n"
                + "[ro.serialno]: [SECRET]\n"
                + "[ro.boot.serialno]: [BOOT-SERIAL]\n"
                + "[persist.sys.serialno]: [PERSIST-SERIAL]\n"
                + "[ro.gsm.imei]: [356938035643809]\n"
                + "[persist.radio.imei]: [867530901234567]\n"
                + "[ro.product.imei]: [490154203237518]\n"
                + "[persist.sys.account]: [user@example.com]\n"
                + "garbage without brackets\n"
                + "[ro.product.model]: [POCO F1]\n"
                + "[ro.product.manufacturer]: [Xiaomi]\n"
                + "[ro.boot.flash.locked]: []\n");
        assert p.size() == 3 : p;
        for (String rejected : new String[] {"ro.serialno", "ro.boot.serialno", "persist.sys.serialno",
                "ro.gsm.imei", "persist.radio.imei", "ro.product.imei", "persist.sys.account"}) {
            assert !p.containsKey(rejected) : rejected;
        }
        for (String secret : new String[] {"SECRET", "BOOT-SERIAL", "PERSIST-SERIAL", "356938035643809",
                "867530901234567", "490154203237518", "user@example.com"}) {
            assert !p.containsValue(secret) : secret;
        }

        assert Boolean.TRUE.equals(Scan.attestedUnlocked(attestation(1, false)));
        assert Boolean.FALSE.equals(Scan.attestedUnlocked(attestation(2, true)));
        assert Scan.attestedUnlocked(attestation(0, false)) == null : "software attestation must not count";
        assert Scan.attestedUnlocked(attestation(1, false, false)) == null : "missing rootOfTrust";
        assert Scan.attestedUnlocked(new byte[] {4, 50, 48}) == null : "truncated input";
        assert Scan.attestedUnlocked(null) == null : "null payload";
        assert Scan.attestedUnlocked(new byte[0]) == null : "empty payload";
        assert Scan.attestedUnlocked(new byte[] {4}) == null : "missing length byte";
        assert Scan.attestedUnlocked(new byte[] {4, (byte) 0x80}) == null : "zero-length long form";
        assert Scan.attestedUnlocked(new byte[] {4, (byte) 0x84, 0, 0, 0, 0}) == null : "4-byte length";
        assert Scan.attestedUnlocked(new byte[] {4, (byte) 0x82, 0x01}) == null : "truncated long length";
        assert Scan.attestedUnlocked(new byte[] {4, 0x7f, 0x30, 0x00}) == null : "declared length too large";
        assert Scan.attestedUnlocked(new byte[] {4, 3, 0x30, 2, 0x02}) == null : "truncated inner value";

        List<String> tsv = Files.readAllLines(Paths.get(args[0]));
        assert tsv.size() > 700 : tsv.size();
        Scan.Device sample = null;
        for (String line : tsv) {
            Scan.Device d = new Scan.Device(line);
            if (d.maintained && !d.models.get(0).isEmpty()) {
                sample = d;
                break;
            }
        }
        p.put("ro.product.device", sample.codename);
        p.put("ro.product.model", sample.models.get(0));
        Scan.Result r = Scan.assess(p, null, 40, 33, tsv);
        assert r.kind.equals("NeedsPrerequisite") : r.headline;
        assert r.todo.size() == 5 : r.todo;

        p.put("ro.product.model", "NOT-A-MODEL");
        assert Scan.assess(p, null, 80, 33, tsv).kind.equals("NoVerifiedRom");

        p.put("ro.product.device", "no-such-codename");
        assert Scan.assess(p, null, 80, 33, tsv).match == null;

        p.put("ro.product.manufacturer", "samsung");
        assert Scan.assess(p, Boolean.FALSE, 80, 36, tsv).kind.equals("UnlockBlocked");
        assert Scan.assess(p, Boolean.TRUE, 80, 36, tsv).kind.equals("NoVerifiedRom");

        // Hardware attestation vs ro.boot.flash.locked disagreement fails closed to unknown.
        Map<String, String> lock = Scan.parseGetprop("[ro.product.device]: [" + sample.codename + "]\n"
                + "[ro.product.model]: [" + sample.models.get(0) + "]\n"
                + "[ro.boot.flash.locked]: [1]\n");
        assert Boolean.FALSE.equals(Scan.assess(lock, null, 80, 33, tsv).unlocked) : "software locked";
        Scan.Result disagree = Scan.assess(lock, Boolean.TRUE, 80, 33, tsv);
        assert disagree.unlocked == null : "hardware unlocked must not override software locked";
        assert disagree.notes.contains("Hardware and system disagree about the bootloader. Treat it as unknown.")
                : disagree.notes;
        assert disagree.notes.get(1).startsWith("Bootloader: could not be read") : disagree.notes;
        lock.put("ro.boot.flash.locked", "0");
        assert Boolean.TRUE.equals(Scan.assess(lock, null, 80, 33, tsv).unlocked) : "software unlocked";
        Scan.Result opposite = Scan.assess(lock, Boolean.FALSE, 80, 33, tsv);
        assert opposite.unlocked == null : "hardware locked must not override software unlocked";
        assert opposite.notes.contains("Hardware and system disagree about the bootloader. Treat it as unknown.")
                : opposite.notes;
        assert Boolean.TRUE.equals(Scan.assess(lock, Boolean.TRUE, 80, 33, tsv).unlocked)
                : "hardware and software agreement";

        // Brand unlock blocks: Samsung One UI 8+ (or Android 16 fallback), Huawei/Honor, vivo, ASUS.
        Map<String, String> brand = Scan.parseGetprop("[ro.product.device]: [no-such-codename]\n"
                + "[ro.product.model]: [NOT-A-MODEL]\n"
                + "[ro.product.manufacturer]: [samsung]\n");
        assert Scan.assess(brand, Boolean.FALSE, 80, 36, tsv).kind.equals("UnlockBlocked");
        brand.put("ro.build.version.oneui", "80000");
        assert Scan.assess(brand, Boolean.FALSE, 80, 35, tsv).kind.equals("UnlockBlocked");
        assert Scan.assess(brand, Boolean.TRUE, 80, 36, tsv).kind.equals("NoVerifiedRom");
        brand.put("ro.build.version.oneui", "70000");
        assert Scan.assess(brand, Boolean.FALSE, 80, 35, tsv).kind.equals("NoVerifiedRom");
        brand.put("ro.build.version.oneui", "invalid");
        assert Scan.assess(brand, Boolean.FALSE, 80, 36, tsv).kind.equals("UnlockBlocked");
        assert Scan.assess(brand, Boolean.FALSE, 80, 35, tsv).kind.equals("NoVerifiedRom");
        brand.remove("ro.build.version.oneui");
        for (String maker : new String[] {"Huawei", "honor", "vivo", "ASUS"}) {
            brand.put("ro.product.manufacturer", maker);
            assert Scan.assess(brand, Boolean.FALSE, 80, 33, tsv).kind.equals("UnlockBlocked") : maker;
            assert Scan.assess(brand, null, 80, 33, tsv).kind.equals("UnlockBlocked") : maker + " unknown lock";
            assert Scan.assess(brand, Boolean.TRUE, 80, 33, tsv).kind.equals("NoVerifiedRom") : maker;
        }

        // Report format shared with crates/probe (fixture is parsed by its Rust test).
        Map<String, String> q = Scan.parseGetprop("[ro.product.device]: [beryllium]\n[ro.product.model]: [POCO F1]\n"
                + "[ro.product.manufacturer]: [Xiaomi]\n[ro.build.ab_update]: [false]\n[ro.serialno]: [SECRET]\n");
        q.put("ro.serialno", "SECRET");
        q.put("ro.build.version.release", "quote \" slash \\ tab \t");
        String json = Scan.reportJson(q, Scan.assess(q, null, -1, 33, tsv));
        assert !json.contains("SECRET") && !json.contains("serialno") : json;
        assert !json.contains("\"Supported\"") : json;
        assert json.contains("\"battery_percent\":null") : json;
        java.nio.file.Path fixture = Paths.get(args[1]);
        if (System.getenv("UPDATE_FIXTURE") != null) Files.write(fixture, (json + "\n").getBytes("UTF-8"));
        assert new String(Files.readAllBytes(fixture), "UTF-8").equals(json + "\n") : "stale fixture: " + json;

        p.remove("ro.product.device");
        assert Scan.assess(p, null, 80, 33, tsv).kind.equals("UnknownDevice");
        System.out.println("ScanTest OK, " + tsv.size() + " devices");
    }

    /** Minimal KeyDescription wrapped in an OCTET STRING, as getExtensionValue returns it. */
    private static byte[] attestation(int level, boolean locked) {
        return attestation(level, locked, true);
    }

    private static byte[] attestation(int level, boolean locked, boolean hasRootOfTrust) {
        byte[] rot = tlv(new int[] {0x30}, tlv(new int[] {4}, new byte[32]),
                tlv(new int[] {1}, new byte[] {(byte) (locked ? 0xff : 0)}), tlv(new int[] {10}, new byte[] {0}));
        byte[] none = tlv(new int[] {0x30});
        // Tag 704 ([704] rootOfTrust) when present; tag 705 otherwise to test fallback to null.
        int[] teeTag = hasRootOfTrust ? new int[] {0xbf, 0x85, 0x40} : new int[] {0xbf, 0x85, 0x41};
        byte[] tee = tlv(new int[] {0x30}, tlv(teeTag, rot));
        byte[] version = tlv(new int[] {2}, new byte[] {100});
        byte[] security = tlv(new int[] {10}, new byte[] {(byte) level});
        return tlv(new int[] {4}, tlv(new int[] {0x30}, version, security, version, security,
                tlv(new int[] {4}, new byte[1]), tlv(new int[] {4}), none, tee));
    }

    private static byte[] tlv(int[] tag, byte[]... parts) {
        ByteArrayOutputStream body = new ByteArrayOutputStream();
        for (byte[] part : parts) body.write(part, 0, part.length);
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        for (int t : tag) out.write(t);
        if (body.size() > 127) out.write(0x81);
        out.write(body.size());
        out.write(body.toByteArray(), 0, body.size());
        return out.toByteArray();
    }
}
