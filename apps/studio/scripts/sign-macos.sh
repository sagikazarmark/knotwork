#!/bin/sh
# Opt-in hook on a Mac with an imported Developer ID and a notarytool profile.
# Sign nested code explicitly first if the bundle contains helpers/frameworks.
set -eu
: "${APPLE_SIGNING_IDENTITY:?Developer ID Application identity required}"
: "${APPLE_NOTARY_PROFILE:?notarytool keychain profile required}"
app="${1:?usage: sign-macos.sh /path/to/Knotwork Studio.app}"
test -d "$app/Contents"
codesign --force --options runtime --timestamp --sign "$APPLE_SIGNING_IDENTITY" "$app"
codesign --verify --deep --strict --verbose=2 "$app"
archive="$(mktemp -d)/Knotwork Studio-notarize.zip"
trap 'rm -rf "$(dirname "$archive")"' EXIT
ditto -c -k --keepParent "$app" "$archive"
xcrun notarytool submit "$archive" --keychain-profile "$APPLE_NOTARY_PROFILE" --wait
xcrun stapler staple "$app"
xcrun stapler validate "$app"
spctl --assess --type execute --verbose=2 "$app"
