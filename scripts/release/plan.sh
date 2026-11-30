#!/usr/bin/env bash
# Write the release plan to $GITHUB_OUTPUT: the build matrix, the cli and lsp tags,
# and whether each needs a GitHub release (cli, lsp and vscode) or an npm package (cli).
set -euo pipefail
# shellcheck source=lib.sh
source "$(dirname "$0")/lib.sh"

unreleased() {
  [ "$(tag_commit "$1")" = "$GITHUB_SHA" ] && [ "$(release_state "$1")" != published ]
}

metadata=$(crates)
version=$(awk '$1 == "jjpwrgem" { print $2 }' <<<"$metadata")
tag="jjpwrgem-v$version"
lsp_tag="jjpwrgem-lsp-v$(awk '$1 == "jjpwrgem-lsp" { print $2 }' <<<"$metadata")"
vscode_tag="jjpwrgem-vscode-v$(jq -r .version npm-packages/jjpwrgem-vscode/package.json)"

cli=false
lsp=false
vscode=false
npm=false
unreleased "$tag" && cli=true
unreleased "$lsp_tag" && lsp=true
unreleased "$vscode_tag" && vscode=true
if [ -n "$(tag_commit "$tag")" ]; then
  [ -n "$(npm view "jjpwrgem@$version" version 2>/dev/null)" ] || npm=true
fi

{
  echo "matrix=$(jq -c '{include: .}' .github/release-targets.json)"
  echo "tag=$tag"
  echo "cli=$cli"
  echo "npm=$npm"
  echo "lsp_tag=$lsp_tag"
  echo "lsp=$lsp"
  echo "vscode=$vscode"
} >>"$GITHUB_OUTPUT"
