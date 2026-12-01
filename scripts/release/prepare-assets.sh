#!/usr/bin/env bash
# Prepare the release assets in $1: checksum anything built without a sidecar
# and fail before any release is created if an expected asset is missing.
# GitHub reports a digest for every asset, and mise reads the sidecars.
set -euo pipefail
shopt -s nullglob

assets=${1:?usage: prepare-assets.sh <assets-dir>}

sha256() {
  if command -v sha256sum >/dev/null; then
    sha256sum -b "$1"
  else
    shasum -a 256 -b "$1"
  fi
}

# npm packs the vsix itself, so it has no .sha256 next to it like archive.sh writes
for vsix in "$assets"/jjpwrgem-vscode/*.vsix; do
  if [ ! -e "$vsix.sha256" ]; then
    base=$(basename "$vsix")
    (cd "$(dirname "$vsix")" && sha256 "$base") >"$vsix.sha256"
  fi
done

failed=false
for dir in "$assets"/*/; do
  # sha256.sum is no longer published; don't let a stale one get uploaded
  rm -f "$dir/sha256.sum"

  files=("$dir"*)
  if [ ${#files[@]} -eq 0 ]; then
    echo "$dir has no assets" >&2
    failed=true
    continue
  fi

  for file in "${files[@]}"; do
    base=$(basename "$file")
    case $base in
      *.sha256) continue ;;
    esac
    if [ ! -e "$file.sha256" ]; then
      echo "missing checksum for $file" >&2
      failed=true
    fi
  done
done

# every cli target in the matrix must have been built
if [ -d "$assets/jjpwrgem" ]; then
  while read -r archive; do
    if [ ! -e "$assets/jjpwrgem/$archive" ]; then
      echo "missing cli release asset: $assets/jjpwrgem/$archive" >&2
      failed=true
    fi
  done < <(jq -r '.[].archive' .github/release-targets.json)
fi

[ "$failed" = false ]
