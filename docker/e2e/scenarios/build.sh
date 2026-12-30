#!/usr/bin/env bash
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=lib.sh
source "$HERE/lib.sh"

CORE_SRC=/workspace/build/src/quiver.core
DESK_SRC=/workspace/quiver.desktop

step() { echo; echo "=== $* ==="; }

sync_sources() {
	step "syncing quiver.core into the build volume"
	mkdir -p "$CORE_SRC"

	find "$CORE_SRC" -mindepth 1 -delete

	tar -C /workspace/quiver.core -cf - \
		--exclude=./bin --exclude=./coverage --exclude=./.git \
		--exclude=./.quiver \
		. | tar -C "$CORE_SRC" -xf -
	echo "core: $(du -sh "$CORE_SRC" | cut -f1)"
}

build_core_at() {
	local version="$1" out="$2"
	echo "[core] building $version -> $out"
	local seed commit channel=stable
	case "$version" in nightly*) channel=nightly ;; beta*) channel=beta ;; esac
	seed="$(mktemp -d)"
	"$E2E_DIR/fixtures/seed-commit.sh" "$seed" "$CORE_SRC/ARROW.md" develop >/dev/null
	commit="$("$E2E_DIR/fixtures/tag-release.sh" "$seed/.git" "$version")"
	rm -rf "$seed"
	( cd "$CORE_SRC" && CGO_ENABLED=0 go build \
		-ldflags "-X main.version=${version} -X main.commit=${commit} -X main.channel=${channel} -X main.buildID=9000" \
		-o "$out" ./cmd/quiver )
	"$out" version
}

build_core() {
	step "building quiver.core"
	mkdir -p "$BUILD_BIN"
	build_core_at "$CORE_V1" "$BUILD_BIN/quiver-$CORE_V1"
	build_core_at "$CORE_V2" "$BUILD_BIN/quiver-$CORE_V2"
	build_core_at "$CORE_V3" "$BUILD_BIN/quiver-$CORE_V3"
	build_core_at "$CORE_V4" "$BUILD_BIN/quiver-$CORE_V4"
	build_core_at "$CORE_BETA" "$BUILD_BIN/quiver-$CORE_BETA"
}

built_app_binary() {
	local dir="$CARGO_TARGET/release" name
	for name in quiverdesktop quiver; do
		[ -x "$dir/$name" ] && { printf '%s' "$dir/$name"; return 0; }
	done
	return 1
}

build_desktop_at() {
	local tag="$1" out="$2"
	echo "[desktop] building $tag -> $out"
	( cd "$DESK_SRC" && \
		CARGO_TARGET_DIR="$CARGO_TARGET" \
		CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_STRIP=false \
		QUIVER_DESKTOP_RELEASE_TAG="$tag" \
		cargo build --locked --release -p quiver-app --features e2e-bridge )
	local built
	built="$(built_app_binary)" || fail "cargo produced neither quiverdesktop nor quiver in $CARGO_TARGET/release"
	cp "$built" "$out"
	chmod +x "$out"
	grep -aq QUIVER_E2E_PORT "$out" || fail "$out was built without the e2e bridge: the scenarios cannot drive it"
}

build_desktop() {
	step "building quiver.desktop (with the e2e bridge)"
	mkdir -p "$BUILD_BIN"
	build_desktop_at "$DESK_V1" "$BUILD_BIN/quiverdesktop-$DESK_V1"
}

build_scenarios() {
	step "building the scenarios test target (quiver-e2e)"
	( cd "$DESK_SRC" && CARGO_TARGET_DIR="$CARGO_TARGET" cargo test --locked -p quiver-e2e --test scenarios --no-run ) \
		|| fail "crates/quiver-e2e has no scenarios test target yet (crates/quiver-e2e/tests/scenarios.rs)"
}

build_chat() {
	rm -rf "$CHAT_DIST"
	[ -f "$CHAT_CHECKOUT/frontend/out/index.html" ] || {
		echo "[chat] no checkout with a built interface at $CHAT_CHECKOUT, its scenario will fail"
		return 0
	}
	step "building quiver.chat release archives"
	mkdir -p "$CHAT_SRC"
	find "$CHAT_SRC" -mindepth 1 -maxdepth 1 ! -name node_modules -exec rm -rf {} +
	tar -C "$CHAT_CHECKOUT" -cf - \
		--exclude=./.git --exclude=./dist --exclude=./frontend/node_modules \
		--exclude=./frontend/.next --exclude=./quiver-chat \
		. | tar -C "$CHAT_SRC" -xf -
	mkdir -p "$CHAT_DIST"
	local arch
	for arch in arm64 amd64; do
		( cd "$CHAT_SRC" && CGO_ENABLED=0 GOOS=linux GOARCH="$arch" \
			go build -ldflags="-s -w" -o "$CHAT_DIST/quiver-chat-linux-$arch" . )
		tar -C "$CHAT_DIST" -czf "$CHAT_DIST/quiver-chat-linux-$arch.tar.gz" "quiver-chat-linux-$arch"
	done
	ls -la "$CHAT_DIST"
}

main() {
	if [ "${1:-}" = chat ]; then
		build_chat
		return
	fi
	sync_sources
	build_core
	build_chat
	build_desktop
	build_scenarios
	step "build complete"
}

main "$@"
