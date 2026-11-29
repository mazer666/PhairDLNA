#!/usr/bin/env bash
# Build, Developer-ID-sign, notarize, staple and checksum the macOS app.
set -euo pipefail

REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${REPO_DIR}"

APP_PATH="${REPO_DIR}/target/bundle/PhairDLNA.app"
DIST_DIR="${REPO_DIR}/target/dist"
NOTARY_PROFILE="${NOTARY_PROFILE:-PhairDLNA}"

if [[ -z "${SIGN_IDENTITY:-}" ]]; then
    SIGN_IDENTITY="$(security find-identity -v -p codesigning \
        | sed -nE 's/.*"(Developer ID Application:[^"]+)"/\1/p' \
        | head -n 1)"
fi

if [[ "${SIGN_IDENTITY}" != Developer\ ID\ Application:* ]]; then
    echo "ERROR: A Developer ID Application identity is required; found '${SIGN_IDENTITY:-none}'." >&2
    echo "Create/install that certificate, then rerun this script." >&2
    exit 1
fi

if ! xcrun notarytool history --keychain-profile "${NOTARY_PROFILE}" >/dev/null 2>&1; then
    echo "ERROR: notarytool Keychain profile '${NOTARY_PROFILE}' is unavailable or invalid." >&2
    echo "Store Apple notarization credentials in the Keychain, then rerun this script." >&2
    exit 1
fi

SIGN_IDENTITY="${SIGN_IDENTITY}" ./scripts/package-macos-app.sh
mkdir -p "${DIST_DIR}"
ZIP_PATH="${DIST_DIR}/PhairDLNA-macos-notarization.zip"

ditto -c -k --keepParent "${APP_PATH}" "${ZIP_PATH}"
xcrun notarytool submit "${ZIP_PATH}" --keychain-profile "${NOTARY_PROFILE}" --wait
xcrun stapler staple "${APP_PATH}"
xcrun stapler validate "${APP_PATH}"
codesign --verify --deep --strict --verbose=2 "${APP_PATH}"
spctl --assess --type execute --verbose=2 "${APP_PATH}"

# Recreate the distributed archive after stapling so it contains the ticket.
ditto -c -k --keepParent "${APP_PATH}" "${ZIP_PATH}"
shasum -a 256 "${ZIP_PATH}" > "${ZIP_PATH}.sha256"
echo "SUCCESS: notarized app and checksum are in ${DIST_DIR}"
