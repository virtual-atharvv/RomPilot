#!/bin/sh
# Builds an APK with the SDK tools only (no Gradle). Run setup-sdk.sh once first.
# Uses optional release signing env vars when provided; otherwise falls back to ~/.android/debug.keystore.
set -eu
cd "$(dirname "$0")"
sdk=${ANDROID_HOME:-$HOME/Android/Sdk}
bt=$sdk/build-tools/36.0.0
jar=$sdk/platforms/android-36/android.jar
rm -rf build
mkdir -p build/classes build/dex
javac --release 17 -classpath "$jar" -d build/classes src/dev/rompilot/scout/*.java
"$bt/d8" --min-api 24 --lib "$jar" --output build/dex build/classes/dev/rompilot/scout/*.class
"$bt/aapt2" link -I "$jar" --manifest AndroidManifest.xml -A assets -o build/unsigned.apk
(cd build/dex && zip -q ../unsigned.apk classes.dex)
"$bt/zipalign" -f 4 build/unsigned.apk build/aligned.apk

ks_path=${ANDROID_KEYSTORE_PATH:-}
ks_pass=${ANDROID_KEYSTORE_PASS:-}
ks_alias=${ANDROID_KEY_ALIAS:-}
key_pass=${ANDROID_KEY_PASS:-}

if [ -n "$ks_path" ] || [ -n "$ks_pass" ] || [ -n "$ks_alias" ] || [ -n "$key_pass" ]; then
    [ -n "$ks_path" ] || { echo "Error: ANDROID_KEYSTORE_PATH must be set when release keystore env vars are provided." >&2; exit 1; }
    [ -f "$ks_path" ] || { echo "Error: release keystore file not found at ANDROID_KEYSTORE_PATH." >&2; exit 1; }
    [ -n "$ks_pass" ] || { echo "Error: ANDROID_KEYSTORE_PASS must be set when ANDROID_KEYSTORE_PATH is provided." >&2; exit 1; }
    echo "Signing APK with configured release keystore."
    set -- --ks "$ks_path" --ks-pass env:ANDROID_KEYSTORE_PASS
    if [ -n "$ks_alias" ]; then
        set -- "$@" --ks-key-alias "$ks_alias"
    fi
    if [ -n "$key_pass" ]; then
        set -- "$@" --key-pass env:ANDROID_KEY_PASS
    fi
    "$bt/apksigner" sign "$@" --out build/caniflash.apk build/aligned.apk
else
    key=$HOME/.android/debug.keystore
    if [ ! -f "$key" ]; then
        mkdir -p "$HOME/.android"
        keytool -genkeypair -keystore "$key" -storepass android -keypass android -alias androiddebugkey \
            -keyalg RSA -validity 10000 -dname "CN=Android Debug"
    fi
    "$bt/apksigner" sign --ks "$key" --ks-pass pass:android --out build/caniflash.apk build/aligned.apk
fi

"$bt/apksigner" verify build/caniflash.apk
echo "APK: $(pwd)/build/caniflash.apk"
