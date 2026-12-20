#!/usr/bin/env bash
# Dispatch the CI / Release workflow for a tag (default: latest).
# Usage: scripts/release.sh [tag] [ref]
set -euo pipefail

tag="${1:-latest}"
ref="${2:-$(gh repo view --json defaultBranchRef -q .defaultBranchRef.name)}"

gh workflow run ci-release.yaml --ref "$ref" -f tag="$tag"
echo "Dispatched ci-release.yaml tag=${tag} ref=${ref}"
