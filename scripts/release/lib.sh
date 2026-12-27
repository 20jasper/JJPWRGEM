# shellcheck shell=bash
# Helpers shared by the release scripts. Source it, do not run it.

crates() {
  cargo metadata --no-deps --format-version 1 |
    jq -r '.packages[] | select(.publish != []) |
      "\(.name) \(.version) \(.manifest_path | sub("/Cargo.toml$"; ""))"'
}

# fails when gh does, so a network or auth error is not read as a missing release
release_state() {
  local out
  if out=$(gh release view "$1" --json isDraft -q 'if .isDraft then "draft" else "published" end' 2>&1); then
    echo "$out"
  elif [ "$out" = "release not found" ]; then
    echo missing
  else
    echo "gh release view $1: $out" >&2
    return 1
  fi
}

# whether npm still lacks <package@version>, failing on any error but "not found"
npm_missing() {
  local out
  if out=$(npm view --loglevel=error "$1" version 2>&1); then
    if [ -z "$out" ]; then echo true; else echo false; fi
  elif [[ $out == *"code E404"* ]]; then
    echo true
  else
    echo "npm view $1: $out" >&2
    return 1
  fi
}

tag_commit() {
  git ls-remote --tags origin "refs/tags/$1" "refs/tags/$1^{}" | awk 'END { print $1 }'
}
