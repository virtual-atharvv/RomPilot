// SPDX-License-Identifier: GPL-3.0-only
package dev.rompilot.scout;

import android.app.Activity;
import android.content.ActivityNotFoundException;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Intent;
import android.content.IntentFilter;
import android.net.Uri;
import android.os.BatteryManager;
import android.os.Build;
import android.os.Bundle;
import android.security.keystore.KeyGenParameterSpec;
import android.security.keystore.KeyProperties;
import android.view.View;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;

import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.security.KeyPairGenerator;
import java.security.KeyStore;
import java.security.cert.X509Certificate;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;

/** Thin UI: collect facts on a background thread, hand them to Scan, show the answer. */
public final class MainActivity extends Activity {
    private TextView output;
    private Button guide;
    private String report = "";
    private String locale = initialLocale();
    private final List<Button> buttons = new ArrayList<>();
    private String guideUrl;

    private static String initialLocale() {
        String lang = Locale.getDefault().getLanguage();
        if ("hi".equals(lang)) return "hi";
        if ("es".equals(lang)) return "es";
        return "en";
    }

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        LinearLayout column = new LinearLayout(this);
        column.setOrientation(LinearLayout.VERTICAL);
        int pad = Math.round(20 * getResources().getDisplayMetrics().density);
        column.setPadding(pad, pad, pad, pad);
        output = new TextView(this);
        output.setTextSize(17);
        output.setTextIsSelectable(true);
        column.addView(output);
        button(column, v -> scan());
        button(column, v -> getSystemService(ClipboardManager.class)
                .setPrimaryClip(ClipData.newPlainText("RomPilot scan", report)));
        button(column, v -> startActivity(Intent.createChooser(
                new Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, report), null)));
        button(column, v -> {
            locale = "en".equals(locale) ? "hi" : "hi".equals(locale) ? "es" : "en";
            label();
            scan();
        });
        guide = button(column, v -> {
            try {
                startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(guideUrl)));
            } catch (ActivityNotFoundException noBrowser) {
                output.append("\n\n" + guideUrl);
            }
        });
        ScrollView scroll = new ScrollView(this);
        scroll.setFitsSystemWindows(true);
        scroll.addView(column);
        setContentView(scroll);
        label();
        scan();
    }

    private void label() {
        String[] text;
        if ("hi".equals(locale)) {
            text = new String[] {"दोबारा स्कैन करें", "रिपोर्ट कॉपी करें", "निजी जानकारी हटाकर रिपोर्ट साझा करें", "Español",
                    "आधिकारिक गाइड खोलें"};
        } else if ("es".equals(locale)) {
            text = new String[] {"Escanear de nuevo", "Copiar informe", "Compartir informe redactado", "English",
                    "Abrir guía oficial"};
        } else {
            text = new String[] {"Scan again", "Copy report", "Share redacted report", "हिन्दी", "Open official guide"};
        }
        for (int i = 0; i < text.length; i++) buttons.get(i).setText(text[i]);
    }

    private Button button(LinearLayout parent, View.OnClickListener action) {
        Button b = new Button(this);
        buttons.add(b);
        b.setOnClickListener(action);
        parent.addView(b);
        return b;
    }

    private static void putIfPresent(Map<String, String> p, String key, String value) {
        if (value != null && !value.isEmpty()) p.put(key, value);
    }

    private void scan() {
        String activeLocale = locale;
        output.setText("hi".equals(activeLocale) ? "आपका फ़ोन स्कैन हो रहा है..."
                : "es".equals(activeLocale) ? "Escaneando este teléfono..." : "Scanning this phone...");
        guide.setVisibility(View.GONE);
        new Thread(() -> {
            String text;
            String shared;
            String url = null;
            try {
                // Public APIs first; getprop only adds what they cannot say and may be restricted.
                Map<String, String> p = new LinkedHashMap<>();
                putIfPresent(p, "ro.product.device", Build.DEVICE);
                putIfPresent(p, "ro.product.model", Build.MODEL);
                putIfPresent(p, "ro.product.manufacturer", Build.MANUFACTURER);
                putIfPresent(p, "ro.product.brand", Build.BRAND);
                putIfPresent(p, "ro.build.version.release", Build.VERSION.RELEASE);
                putIfPresent(p, "ro.build.version.security_patch", Build.VERSION.SECURITY_PATCH);
                if (Build.SUPPORTED_ABIS != null && Build.SUPPORTED_ABIS.length > 0) {
                    putIfPresent(p, "ro.product.cpu.abi", Build.SUPPORTED_ABIS[0]);
                }
                try {
                    Scan.parseGetprop(String.join("\n", lines(getprop()))).forEach(p::putIfAbsent);
                } catch (Exception restricted) {
                    // Missing properties stay unknown.
                }
                List<String> tsv = lines(new InputStreamReader(getAssets().open("devices.tsv"), StandardCharsets.UTF_8));
                Scan.Result r = Scan.assess(p, attestedUnlocked(), battery(), Build.VERSION.SDK_INT, tsv);
                String prefix = "hi".equals(activeLocale) ? hindiSummary(r.kind) + "\n\n"
                        : "es".equals(activeLocale) ? spanishSummary(r.kind) + "\n\n" : "";
                text = prefix + render(p, r, activeLocale);
                shared = text + "\n\n```json\n" + Scan.reportJson(p, r) + "\n```\n";
                if (r.match != null) url = "https://wiki.lineageos.org/devices/"
                        + r.match.slug.replace("_variant", "/variant") + "/";
            } catch (Exception e) {
                text = scanFailedText(activeLocale, e.getMessage());
                shared = text;
            }
            String shown = text;
            String copy = shared;
            String link = url;
            runOnUiThread(() -> {
                report = copy;
                guideUrl = link;
                output.setText(shown);
                guide.setVisibility(link == null ? View.GONE : View.VISIBLE);
            });
        }).start();
    }

    private static String propOrUnknown(Map<String, String> p, String key) {
        String value = p.get(key);
        return value == null || value.isEmpty() ? "unknown" : value;
    }

    private static String render(Map<String, String> p, Scan.Result r, String activeLocale) {
        StringBuilder s = new StringBuilder(r.headline).append("\n[").append(r.kind).append("]\n\n");
        s.append(propOrUnknown(p, "ro.product.manufacturer")).append(' ')
                .append(propOrUnknown(p, "ro.product.model"))
                .append(" (").append(propOrUnknown(p, "ro.product.device")).append("), Android ")
                .append(propOrUnknown(p, "ro.build.version.release")).append('\n');
        for (String note : r.notes) s.append('\n').append(note);
        if (!r.todo.isEmpty()) {
            s.append("\n\n").append(beforeFlashHeading(activeLocale));
            for (int i = 0; i < r.todo.size(); i++) s.append('\n').append(i + 1).append(". ").append(r.todo.get(i));
        }
        return s.append("\n\n").append(attributionFooter(activeLocale)).toString();
    }

    private static String beforeFlashHeading(String activeLocale) {
        if ("hi".equals(activeLocale)) return "फ़्लैश करने से पहले:";
        if ("es".equals(activeLocale)) return "Antes de flashear:";
        return "Before you flash:";
    }

    private static String attributionFooter(String activeLocale) {
        if ("hi".equals(activeLocale)) {
            return "स्रोत: LineageOS विकी, CC BY-SA 3.0 (सामुदायिक डेटा, सत्यापित रेसिपी नहीं)। "
                    + "यह ऐप केवल पढ़ता है। यह फ़्लैश नहीं कर सकता और इसकी कोई इंटरनेट पहुँच नहीं है।";
        }
        if ("es".equals(activeLocale)) {
            return "Fuente: wiki de LineageOS, CC BY-SA 3.0 (datos comunitarios, no es una receta verificada). "
                    + "Esta app solo lee. No puede flashear y no tiene acceso a internet.";
        }
        return "Source: LineageOS wiki, CC BY-SA 3.0 (community data, not a verified recipe). "
                + "This app only reads. It cannot flash and has no internet access.";
    }

    private static String scanFailedText(String activeLocale, String message) {
        if ("hi".equals(activeLocale)) {
            return "स्कैन विफल: " + message + "\nइसके आधार पर कुछ भी फ़्लैश न करें।";
        }
        if ("es".equals(activeLocale)) {
            return "Error al escanear: " + message + "\nNo flashees nada basándote en esto.";
        }
        return "Scan failed: " + message + "\nDo not flash anything based on this.";
    }

    private static String hindiSummary(String kind) {
        switch (kind) {
            case "NeedsPrerequisite": return "इस फ़ोन के लिए LineageOS मौजूद है, पर पहले तैयारी ज़रूरी है।";
            case "UnlockBlocked": return "इस फ़ोन का बूटलोडर अनलॉक नहीं हो सकता। कुछ भी फ़्लैश न करें।";
            case "NoVerifiedRom": return "इस फ़ोन के लिए सूची में कोई सत्यापित ROM नहीं है। कुछ भी फ़्लैश न करें।";
            default: return "फ़ोन की पहचान निश्चित रूप से नहीं हो सकी। कुछ भी फ़्लैश न करें।";
        }
    }

    private static String spanishSummary(String kind) {
        switch (kind) {
            case "NeedsPrerequisite": return "Hay LineageOS para este teléfono, pero requiere preparación previa.";
            case "UnlockBlocked": return "El gestor de arranque de este teléfono no se puede desbloquear. No flashees nada.";
            case "NoVerifiedRom": return "No hay ninguna ROM verificada en la lista para este teléfono. No flashees nada.";
            default: return "No se pudo identificar el teléfono con certeza. No flashees nada.";
        }
    }

    private static InputStreamReader getprop() throws Exception {
        return new InputStreamReader(new ProcessBuilder("/system/bin/getprop").start().getInputStream(),
                StandardCharsets.UTF_8);
    }

    private static List<String> lines(InputStreamReader in) throws Exception {
        try (BufferedReader reader = new BufferedReader(in)) {
            List<String> out = new ArrayList<>();
            for (String line = reader.readLine(); line != null; line = reader.readLine()) out.add(line);
            return out;
        }
    }

    private int battery() {
        Intent i = registerReceiver(null, new IntentFilter(Intent.ACTION_BATTERY_CHANGED));
        if (i == null) return -1;
        int level = i.getIntExtra(BatteryManager.EXTRA_LEVEL, -1);
        int scale = i.getIntExtra(BatteryManager.EXTRA_SCALE, -1);
        return level < 0 || scale <= 0 ? -1 : level * 100 / scale;
    }

    /** Creates a throwaway key and reads the bootloader state the secure hardware signs into it. */
    private static Boolean attestedUnlocked() {
        String alias = "scout-attest";
        try {
            KeyPairGenerator generator = KeyPairGenerator.getInstance(KeyProperties.KEY_ALGORITHM_EC, "AndroidKeyStore");
            generator.initialize(new KeyGenParameterSpec.Builder(alias, KeyProperties.PURPOSE_SIGN)
                    .setDigests(KeyProperties.DIGEST_SHA256)
                    .setAttestationChallenge(new byte[] {1})
                    .build());
            generator.generateKeyPair();
            KeyStore store = KeyStore.getInstance("AndroidKeyStore");
            store.load(null);
            byte[] ext = ((X509Certificate) store.getCertificate(alias)).getExtensionValue("1.3.6.1.4.1.11129.2.1.17");
            store.deleteEntry(alias);
            return ext == null ? null : Scan.attestedUnlocked(ext);
        } catch (Exception unavailable) {
            return null;
        }
    }
}
