#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."

# Only asset regeneration needs ImageMagick. Normal builds use the checked-in resources.
if ! command -v magick >/dev/null; then
    printf '%s\n' "ImageMagick is required to regenerate Vesuvio icons." >&2
    exit 1
fi

work="$(mktemp -d "/tmp/vesuvio-icons.XXXXXXXX")"
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/Vesuvio.iconset" App/Resources

magick -background none assets/vesuvio.svg -strip "PNG32:$work/app.png"
for size in 16 32 128 256 512; do
    sips -z "$size" "$size" "$work/app.png" --out "$work/Vesuvio.iconset/icon_${size}x${size}.png" >/dev/null
    retina=$((size * 2))
    sips -z "$retina" "$retina" "$work/app.png" --out "$work/Vesuvio.iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil --convert icns "$work/Vesuvio.iconset" --output App/Resources/Vesuvio.icns

magick -background none assets/vesuvio-menu.svg -strip "PNG32:App/Resources/MenuVolcano@2x.png"
magick App/Resources/MenuVolcano@2x.png -resize 18x18 -strip "PNG32:App/Resources/MenuVolcano.png"
