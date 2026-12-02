#!/usr/bin/env bash
# Write the release plan to $GITHUB_OUTPUT: the build matrix, the cli and lsp tags,
# whether anything needs a GitHub release, an npm package, or a build.
set -euo pipefail
# shellcheck source=lib.sh
source "$(dirname "$0")/lib.sh"

# the checked-out commit, so replays of a tag compare against that tag rather than the workflow ref
head_commit=$(git rev-parse HEAD)

unreleased() {
  [ "$(tag_commit "$1")" = "$head_commit" ] && [ "$(release_state "$1")" != published ]
}

metadata=$(crates)
version=$(awk '$1 == "jjpwrgem" { print $2 }' <<<"$metadata")
tag="jjpwrgem-v$version"
lsp_tag="jjpwrgem-lsp-v$(awk '$1 == "jjpwrgem-lsp" { print $2 }' <<<"$metadata")"
vscode_tag="jjpwrgem-vscode-v$(jq -r .version npm-packages/jjpwrgem-vscode/package.json)"

releases=false
cli=false
cli_published=false
lsp=false
vscode=false
npm=false
while read -r name pkg_version _dir; do
  if unreleased "$name-v$pkg_version"; then releases=true; fi
done <<<"$metadata"
unreleased "$tag" && cli=true
if [ "$(release_state "$tag")" = published ]; then cli_published=true; fi
unreleased "$lsp_tag" && lsp=true
unreleased "$vscode_tag" && vscode=true
if [ "$vscode" = true ]; then releases=true; fi
if [ -n "$(tag_commit "$tag")" ]; then
  [ -n "$(npm view "jjpwrgem@$version" version 2>/dev/null)" ] || npm=true
fi

{
  echo "matrix=$(jq -c '{include: .}' .github/release-targets.json)"
  echo "tag=$tag"
  echo "releases=$releases"
  echo "cli=$cli"
  echo "cli_published=$cli_published"
  echo "npm=$npm"
  echo "lsp_tag=$lsp_tag"
  echo "lsp=$lsp"
  echo "vscode=$vscode"
} >>"$GITHUB_OUTPUT"
