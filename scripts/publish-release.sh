#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TAG="${TAG:?TAG is required}"
VERSION="$("$ROOT/scripts/validate-version.sh" "$TAG")"
OUT_DIR="${RELEASE_DIR:-$ROOT/dist-release}"
VERSIONED="personal-manager-${VERSION}-1-x86_64.pkg.tar.zst"
STABLE="personal-manager-x86_64.pkg.tar.zst"

if gh release view "$TAG" >/dev/null 2>&1; then
  echo "A release already exists for $TAG. Refusing to overwrite it." >&2
  exit 1
fi

for asset in "$VERSIONED" "$STABLE" SHA256SUMS; do
  if [[ ! -f "$OUT_DIR/$asset" ]]; then
    echo "Missing release asset: $OUT_DIR/$asset" >&2
    exit 1
  fi
done

(
  cd "$OUT_DIR"
  sha256sum --check SHA256SUMS
  cmp -s "$VERSIONED" "$STABLE"
)

notes_file="$(mktemp)"
cleanup() {
  rm -f "$notes_file"
}
trap cleanup EXIT

generated="$(
  gh api "repos/${GITHUB_REPOSITORY}/releases/generate-notes" \
    -f tag_name="$TAG" \
    --jq .body
)"

latest_flag=(--latest)
if latest_tag="$(gh api "repos/${GITHUB_REPOSITORY}/releases/latest" --jq .tag_name 2>/dev/null)"; then
  latest_version="${latest_tag#v}"
  if [[ "$(printf '%s\n%s\n' "$VERSION" "$latest_version" | sort -V | tail -n1)" != "$VERSION" ]]; then
    latest_flag=(--latest=false)
  elif [[ "$VERSION" == "$latest_version" ]]; then
    latest_flag=(--latest=false)
  fi
fi

{
  printf '%s\n\n' "$generated"
  cat <<EOF
## Installation

- Application version: ${VERSION}
- Operating system: Arch Linux
- Architecture: x86_64

Download the package and checksums from this release, then install with pacman:

\`\`\`bash
curl -LO https://github.com/shadowrix/personal-manager/releases/download/${TAG}/${VERSIONED}
curl -LO https://github.com/shadowrix/personal-manager/releases/download/${TAG}/SHA256SUMS
sha256sum --check --ignore-missing SHA256SUMS
sudo pacman -U ./${VERSIONED}
\`\`\`

Permanent latest package URL:

https://github.com/shadowrix/personal-manager/releases/latest/download/personal-manager-x86_64.pkg.tar.zst

## Updating

\`pacman -Syu\` does not update this application. Use the optional helper:

\`\`\`bash
personal-manager-update
\`\`\`

Or download the new package and run \`sudo pacman -U\` again.

## Checksums

\`SHA256SUMS\` detects corrupted or incomplete downloads. Checksums do not independently authenticate a compromised GitHub Release.

## User data

Installation and removal never delete the Markdown vault. The default location is \`~/Documents/TaskTracker\`. A custom vault path is stored in \`~/.config/task-tracker/config.json\`.
EOF
} > "$notes_file"

gh release create "$TAG" \
  --draft \
  --title "Personal Manager ${TAG}" \
  --notes-file "$notes_file"

gh release upload "$TAG" \
  "$OUT_DIR/$VERSIONED" \
  "$OUT_DIR/$STABLE" \
  "$OUT_DIR/SHA256SUMS"

uploaded="$(gh release view "$TAG" --json assets --jq '.assets[].name')"
for asset in "$VERSIONED" "$STABLE" SHA256SUMS; do
  if ! grep -Fxq "$asset" <<<"$uploaded"; then
    echo "Release asset $asset was not uploaded." >&2
    exit 1
  fi
done

gh release edit "$TAG" --draft=false "${latest_flag[@]}"
echo "Published Personal Manager ${TAG}"
