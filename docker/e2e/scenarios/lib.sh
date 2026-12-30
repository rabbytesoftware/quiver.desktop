#!/usr/bin/env bash
# shellcheck disable=SC2034

CORE_V1="${CORE_V1:-stable-26.5.90}"
CORE_V2="${CORE_V2:-stable-26.5.91}"
CORE_V3="${CORE_V3:-stable-26.5.92}"
CORE_V4="${CORE_V4:-stable-26.5.93}"
CORE_V5="${CORE_V5:-stable-26.5.94}"
CORE_BETA="${CORE_BETA:-beta-26.5.90}"
DESK_V1="${DESK_V1:-stable-2026-10-13}"

BUILD_BIN=/workspace/build/bin
CARGO_TARGET=/workspace/build/cargo-target
CHAT_CHECKOUT=/workspace/quiver.chat
CHAT_SRC=/workspace/build/src/quiver.chat
CHAT_DIST=/workspace/build/chat-dist
RUN_DIR=/workspace/run
UPSTREAM_STATE="$RUN_DIR/upstream"
RESULTS=/workspace/results
E2E_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

APP_NAME=quiverdesktop
DAEMON_PATTERN='quiver[^ ]* daemon'
SECONDS_TO_LEAVE=15

say()  { printf '\n\033[1;36m» %s\033[0m\n' "$*"; }
info() { printf '  %s\n' "$*"; }
fail() {
	printf '\n  \033[1;31mFAIL\033[0m %s\n' "$*" >&2
	exit 1
}

publish_release() {
	local repo="$1" tag="$2"; shift 2
	local dir="$UPSTREAM_STATE/releases/$repo/$tag"
	mkdir -p "$dir"
	cp "$@" "$dir/"
	info "published $repo@$tag: $*"
}

mark_latest() {
	local repo="$1" tag="$2"
	mkdir -p "$UPSTREAM_STATE/releases/$repo"
	printf '%s\n' "$tag" >"$UPSTREAM_STATE/releases/$repo/LATEST"
	info "upstream: $repo latest release is now $tag"
}

publish_manifest() {
	local repo="$1" ref="$2" file="$3"
	local dir="$UPSTREAM_STATE/raw/$repo/$ref"
	mkdir -p "$dir"
	cp "$file" "$dir/ARROW.md"
	info "upstream: $repo@$ref serves $(basename "$file") as ARROW.md"
}

git_tag() {
	local repo="$1" tag="$2"
	"$QUIVER_E2E_TAG_RELEASE" "$UPSTREAM_STATE/git/${repo}.git" "$tag" >/dev/null \
		|| fail "could not tag $repo with $tag"
	info "upstream: $repo now advertises tag $tag"
}

sha256_of() { sha256sum "$1" | cut -d' ' -f1; }

reset_upstream() {
	rm -rf "$UPSTREAM_STATE/raw" "$UPSTREAM_STATE/releases"
	mkdir -p "$UPSTREAM_STATE/raw" "$UPSTREAM_STATE/releases"
	local bare
	for bare in "$UPSTREAM_STATE"/git/*/*.git; do
		git --git-dir="$bare" tag -l | xargs -r git --git-dir="$bare" tag -d >/dev/null
	done
	info "upstream reset: no releases, no tags"
}

end_all() {
	pgrep "$@" >/dev/null || return 0
	pkill "$@"
	timeout "$SECONDS_TO_LEAVE" pidwait "$@"
	pkill -KILL "$@" && pidwait "$@"
	return 0
}

kill_everything() {
	end_all -x "$APP_NAME"
	end_all -f "$DAEMON_PATTERN"
}
