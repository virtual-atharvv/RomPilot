#!/bin/sh
# Builds an APK with the SDK tools only (no Gradle). Run setup-sdk.sh once first.
# Uses optional release signing env vars when provided; otherwise falls back to ~/.android/debug.keystore.
# Pass --unsigned to build deterministic unsigned output at build/RomPilot-android-scout-unsigned.apk.
set -eu
cd "$(dirname "$0")"

unsigned=0
for arg in "$@"; do
    case "$arg" in
        --unsigned) unsigned=1 ;;
        *) echo "Usage: $0 [--unsigned]" >&2; exit 2 ;;
    esac
done

sdk=${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/Android/Sdk}}
bt=$sdk/build-tools/36.0.0
jar=$sdk/platforms/android-36/android.jar

if [ -z "${SOURCE_DATE_EPOCH:-}" ]; then
    SOURCE_DATE_EPOCH=$(git log -1 --format=%ct 2>/dev/null || echo 1700000000)
fi
[ -n "$SOURCE_DATE_EPOCH" ] || SOURCE_DATE_EPOCH=1700000000
export SOURCE_DATE_EPOCH
export TZ=UTC
export LC_ALL=C

epoch_stamp=$(date -u -d "@$SOURCE_DATE_EPOCH" +%Y%m%d%H%M.%S 2>/dev/null \
    || date -u -r "$SOURCE_DATE_EPOCH" +%Y%m%d%H%M.%S 2>/dev/null \
    || python3 -c "import os,datetime; print(datetime.datetime.fromtimestamp(int(os.environ['SOURCE_DATE_EPOCH']), datetime.timezone.utc).strftime('%Y%m%d%H%M.%S'))" 2>/dev/null \
    || echo "202311142213.20")

rm -rf build
mkdir -p build/classes build/dex build/stage
javac --release 17 -encoding UTF-8 -classpath "$jar" -d build/classes src/dev/rompilot/scout/*.java
find build/classes -exec touch -ht "$epoch_stamp" {} +
"$bt/d8" --min-api 24 --lib "$jar" --output build/dex build/classes/dev/rompilot/scout/*.class
find build/dex -exec touch -ht "$epoch_stamp" {} +

cp AndroidManifest.xml build/stage/
cp -R assets build/stage/
if [ -d res ]; then
    cp -R res build/stage/
fi
find build/stage -exec touch -ht "$epoch_stamp" {} +
if [ -d build/stage/res ]; then
    "$bt/aapt2" compile --dir build/stage/res -o build/compiled-res.zip
    touch -ht "$epoch_stamp" build/compiled-res.zip
    "$bt/aapt2" link -I "$jar" --manifest build/stage/AndroidManifest.xml -A build/stage/assets -R build/compiled-res.zip -o build/unsigned.apk
else
    "$bt/aapt2" link -I "$jar" --manifest build/stage/AndroidManifest.xml -A build/stage/assets -o build/unsigned.apk
fi
(cd build/dex && zip -q -X ../unsigned.apk classes.dex)

if [ "$unsigned" -eq 1 ]; then
    "$bt/zipalign" -f 4 build/unsigned.apk build/RomPilot-android-scout-unsigned.apk
    echo "APK (unsigned): $(pwd)/build/RomPilot-android-scout-unsigned.apk"
    exit 0
fi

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
