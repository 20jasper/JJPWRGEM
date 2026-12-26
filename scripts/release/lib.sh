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
  if ! out=$(gh release view "$1" --json isDraft -q .isDraft 2>&1); then
    if [ "$out" = "release not found" ]; then
      echo missing
      return
    fi
  elif [ "$out" = false ]; then
    echo published
    return
  elif [ "$out" = true ]; then
    echo draft
    return
  fi
  echo "gh release view $1: $out" >&2
  return 1
}

tag_commit() {
  git ls-remote --tags origin "refs/tags/$1" "refs/tags/$1^{}" | awk 'END { print $1 }'
}
