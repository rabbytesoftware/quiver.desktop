#!/usr/bin/env bash
set -euo pipefail

repository="$1" tag="$2"

export GIT_AUTHOR_NAME='Quiver E2E' GIT_AUTHOR_EMAIL=e2e@quiver.local
export GIT_COMMITTER_NAME='Quiver E2E' GIT_COMMITTER_EMAIL=e2e@quiver.local
export GIT_AUTHOR_DATE='2026-01-01T00:00:00Z' GIT_COMMITTER_DATE='2026-01-01T00:00:00Z'

commit="$(git --git-dir="$repository" commit-tree 'HEAD^{tree}' -p HEAD -m "release $tag")"
git --git-dir="$repository" tag -f "$tag" "$commit" >/dev/null
echo "$commit"
