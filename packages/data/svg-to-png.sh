#!/usr/bin/env bash
# Convert every SVG under figures/svg/<group>/ to a PNG under figures/png/<group>/.
set -euo pipefail

FIGURES_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/figures"
command -v rsvg-convert >/dev/null 2>&1 || {
  echo "rsvg-convert is required; install librsvg" >&2
  exit 1
}

status=0
count=0
while IFS= read -r -d '' svg; do
  png="${svg/figures\/svg/figures/png}"
  png="${png%.svg}.png"
  mkdir -p "$(dirname "$png")"
  if rsvg-convert -o "$png" "$svg"; then
    echo "converted $svg -> $png"
  else
    status=1
  fi
  count=$((count + 1))
done < <(find "$FIGURES_DIR/svg" -type f -name '*.svg' -print0)

if [ "$count" -eq 0 ]; then
  echo "no svg files found under $FIGURES_DIR/svg" >&2
fi
exit "$status"
