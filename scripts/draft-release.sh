#!/usr/bin/env bash
# Creates or refreshes the draft release of the current version from dist/.
# GitHub creates the git tag only when someone publishes the draft.
set -euo pipefail

version=$(scripts/version.sh)
(cd dist && sha256sum -- * > SHA256SUMS)

state=$(gh release view "$version" --json isDraft --jq .isDraft 2>/dev/null || echo missing)
case $state in
  true)
    gh release upload "$version" dist/* --clobber
    gh release edit "$version" --draft --target "$GITHUB_SHA"
    ;;
  missing)
    gh release create "$version" dist/* --draft --target "$GITHUB_SHA" \
      --title "gdtoolkit $version" --generate-notes
    ;;
  *)
    echo "$version is already published. Raise the version in Cargo.toml to release again."
    ;;
esac
