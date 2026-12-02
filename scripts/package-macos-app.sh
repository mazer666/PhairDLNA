#!/usr/bin/env bash
# Package the macOS PhairDLNA.app bundle and universal binary (PLT-014, MB-009).
set -euo pipefail

REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${REPO_DIR}"

OUTPUT_DIR="${OUTPUT_DIR:-${REPO_DIR}/target/bundle}"
APP_NAME="PhairDLNA.app"
APP_PATH="${OUTPUT_DIR}/${APP_NAME}"
CONTENTS="${APP_PATH}/Contents"
MACOS="${CONTENTS}/MacOS"
RESOURCES="${CONTENTS}/Resources"

BUILD_UNIVERSAL="${BUILD_UNIVERSAL:-1}"

echo "=== Packaging macOS Bundle for PhairDLNA ==="

# Build aarch64 binary
echo "Building aarch64-apple-darwin..."
PATH="${HOME}/.cargo/bin:${PATH}" cargo build --locked --release --target aarch64-apple-darwin --bin phairdlna-mac

if [[ "${BUILD_UNIVERSAL}" == "1" ]]; then
    echo "Building x86_64-apple-darwin for universal binary (PLT-014)..."
    PATH="${HOME}/.cargo/bin:${PATH}" cargo build --locked --release --target x86_64-apple-darwin --bin phairdlna-mac
fi

# Prepare .app directory structure
rm -rf "${APP_PATH}"
mkdir -p "${MACOS}" "${RESOURCES}"

if [[ "${BUILD_UNIVERSAL}" == "1" ]]; then
    echo "Creating Universal Binary (lipo)..."
    lipo -create -output "${MACOS}/phairdlna-mac" \
        "${REPO_DIR}/target/aarch64-apple-darwin/release/phairdlna-mac" \
        "${REPO_DIR}/target/x86_64-apple-darwin/release/phairdlna-mac"
else
    cp "${REPO_DIR}/target/aarch64-apple-darwin/release/phairdlna-mac" "${MACOS}/phairdlna-mac"
fi
chmod +x "${MACOS}/phairdlna-mac"

# Bundle slim LGPL FFmpeg so live audio remuxing works out of the box (no Homebrew needed).
FFMPEG_BIN="${PHAIRDLNA_FFMPEG_BIN:-${REPO_DIR}/target/ffmpeg-lgpl/ffmpeg}"
if [[ ! -x "${FFMPEG_BIN}" ]]; then
    BUILD_UNIVERSAL="${BUILD_UNIVERSAL}" bash "${REPO_DIR}/scripts/build-lgpl-ffmpeg.sh" "${FFMPEG_BIN}"
fi
cp "${FFMPEG_BIN}" "${MACOS}/ffmpeg"
chmod +x "${MACOS}/ffmpeg"

# Copy bundle resources
cp "${REPO_DIR}/crates/phairdlna-mac/resources/Info.plist" "${CONTENTS}/Info.plist"
if [[ -f "${REPO_DIR}/crates/phairdlna-mac/resources/PrivacyInfo.xcprivacy" ]]; then
    cp "${REPO_DIR}/crates/phairdlna-mac/resources/PrivacyInfo.xcprivacy" "${RESOURCES}/PrivacyInfo.xcprivacy"
fi
cp "${REPO_DIR}/crates/phairdlna-mac/resources/AppIcon-v2.icns" "${RESOURCES}/AppIcon-v2.icns"
mkdir -p "${RESOURCES}/en.lproj" "${RESOURCES}/en-GB.lproj" "${RESOURCES}/de.lproj" "${RESOURCES}/fr.lproj" "${RESOURCES}/es.lproj"
cp "${REPO_DIR}/crates/phairdlna-mac/resources/en-US.strings" "${RESOURCES}/en.lproj/Localizable.strings"
cp "${REPO_DIR}/crates/phairdlna-mac/resources/en-GB.strings" "${RESOURCES}/en-GB.lproj/Localizable.strings"
cp "${REPO_DIR}/crates/phairdlna-mac/resources/de-DE.strings" "${RESOURCES}/de.lproj/Localizable.strings"
cp "${REPO_DIR}/crates/phairdlna-mac/resources/fr-FR.strings" "${RESOURCES}/fr.lproj/Localizable.strings"
cp "${REPO_DIR}/crates/phairdlna-mac/resources/es-ES.strings" "${RESOURCES}/es.lproj/Localizable.strings"

printf 'APPL????' > "${CONTENTS}/PkgInfo"
PKG_INFO_BYTES="$(wc -c < "${CONTENTS}/PkgInfo" | tr -d ' ')"
if [[ "${PKG_INFO_BYTES}" != "8" ]]; then
    echo "ERROR: PkgInfo must contain exactly eight bytes (got ${PKG_INFO_BYTES})." >&2
    exit 1
fi

# Apple silicon requires a valid code signature to execute the arm64 binary.
# Sign only after every bundle resource has been copied, then verify the final
# bundle as produced by this packaging run.
echo "=== Signing and Verifying Bundle ==="
# Allow override via SIGN_IDENTITY, or auto-detect Apple Development / Developer ID, or fallback to ad-hoc (-)
if [[ -z "${SIGN_IDENTITY:-}" ]]; then
    # Auto-detect Developer ID Application or Apple Development if available
    DETECTED_ID="$(security find-identity -v -p codesigning | grep -E "Developer ID Application|Apple Development" | head -n 1 | sed -E 's/.*"([^"]+)".*/\1/' || true)"
    if [[ -n "${DETECTED_ID}" ]]; then
        SIGN_IDENTITY="${DETECTED_ID}"
        echo "Auto-detected signing identity: ${SIGN_IDENTITY}"
    else
        SIGN_IDENTITY="-"
        echo "No Apple signing identity found; falling back to ad-hoc signing (-)."
    fi
fi

ENTITLEMENTS_FLAG=()
if [[ -f "${REPO_DIR}/crates/phairdlna-mac/resources/PhairDLNA.entitlements" ]]; then
    ENTITLEMENTS_FLAG=(--entitlements "${REPO_DIR}/crates/phairdlna-mac/resources/PhairDLNA.entitlements")
fi

if [[ "${SIGN_IDENTITY}" == "-" ]]; then
    codesign --force --sign - "${MACOS}/ffmpeg"
    codesign --force --deep "${ENTITLEMENTS_FLAG[@]}" --sign - "${APP_PATH}"
else
    # Hardened runtime is recommended / required for notarization and modern macOS
    codesign --force --options runtime --timestamp --sign "${SIGN_IDENTITY}" "${MACOS}/ffmpeg"
    codesign --force --deep "${ENTITLEMENTS_FLAG[@]}" --options runtime --timestamp --sign "${SIGN_IDENTITY}" "${APP_PATH}"
fi
codesign --verify --deep --strict --verbose=2 "${APP_PATH}"

echo "=== Verifying Bundle Structure ==="
file "${MACOS}/phairdlna-mac"
if [[ "${BUILD_UNIVERSAL}" == "1" ]]; then
    lipo "${MACOS}/phairdlna-mac" -verify_arch arm64
    lipo "${MACOS}/phairdlna-mac" -verify_arch x86_64
else
    lipo "${MACOS}/phairdlna-mac" -verify_arch arm64
fi
lipo "${MACOS}/phairdlna-mac" -info
ls -la "${CONTENTS}"
echo "SUCCESS: Bundle packaged at ${APP_PATH}"
