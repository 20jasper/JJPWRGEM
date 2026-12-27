#!/usr/bin/env bash
# Write the release plan to $GITHUB_OUTPUT: the build matrix, the cli and lsp tags,
# whether anything needs a GitHub release, an npm package, or a build.
set -euo pipefail
# a failed lookup inside $(...) must stop the script
shopt -s inherit_errexit
# shellcheck source=lib.sh
source "$(dirname "$0")/lib.sh"

# the checked-out commit, so replays of a tag compare against that tag rather than the workflow ref
head_commit=$(git rev-parse HEAD)

# whether the tag is at HEAD without a published release
unreleased() {
  local commit state
  commit=$(tag_commit "$1")
  if [ "$commit" != "$head_commit" ]; then
    echo false
    return
  fi
  state=$(release_state "$1")
  if [ "$state" = published ]; then echo false; else echo true; fi
}

metadata=$(crates)
crate_version() {
  awk -v name="$1" '$1 == name { print $2 }' <<<"$metadata"
}

version=$(crate_version jjpwrgem)
tag="jjpwrgem-v$version"
lsp_tag="jjpwrgem-lsp-v$(crate_version jjpwrgem-lsp)"
vscode_tag="jjpwrgem-vscode-v$(jq -r .version npm-packages/jjpwrgem-vscode/package.json)"

releases=false
cli_published=false
npm=false
while read -r name pkg_version _dir; do
  pending=$(unreleased "$name-v$pkg_version")
  if [ "$pending" = true ]; then releases=true; fi
done <<<"$metadata"
cli=$(unreleased "$tag")
state=$(release_state "$tag")
if [ "$state" = published ]; then cli_published=true; fi
lsp=$(unreleased "$lsp_tag")
vscode=$(unreleased "$vscode_tag")
if [ "$vscode" = true ]; then releases=true; fi
commit=$(tag_commit "$tag")
if [ -n "$commit" ]; then npm=$(npm_missing "jjpwrgem@$version"); fi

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
