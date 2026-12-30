#!/usr/bin/env sh

# shellcheck disable=SC3043

set -eu

QUIVER_REPO="${QUIVER_REPO:-rabbytesoftware/quiver.desktop}"
QUIVER_API="${QUIVER_API:-https://api.github.com}"

QUIVER_TAG="${QUIVER_TAG:-}"

QUIVER_TMPDIR=""
QUIVER_MOUNTPOINT=""

cleanup() {
	if [ -n "$QUIVER_MOUNTPOINT" ]; then
		hdiutil detach "$QUIVER_MOUNTPOINT" -quiet -force >/dev/null 2>&1 || true
	fi
	if [ -n "$QUIVER_TMPDIR" ]; then
		rm -rf "$QUIVER_TMPDIR"
	fi
}

say() {
	printf '%s\n' "$1" >&2
}

warn() {
	printf 'warning: %s\n' "$1" >&2
}

err() {
	printf 'error: %s\n' "$1" >&2
	exit 1
}

need_cmd() {
	if ! command -v "$1" >/dev/null 2>&1; then
		err "$1 is required but was not found on PATH"
	fi
}

usage() {
	cat >&2 <<'EOF'
Install Quiver Desktop.

USAGE:
    install.sh [OPTIONS]

OPTIONS:
    --tag <TAG>     Install this release tag instead of the latest one
    -h, --help      Print this message

ENVIRONMENT:
    QUIVER_REPO     owner/name of the repository to install from
    QUIVER_API      Base URL of the GitHub API to query
    QUIVER_TAG      Same as --tag
EOF
}

detect_platform() {
	local kernel
	kernel=$(uname -s)
	case "$kernel" in
	Linux) printf 'linux\n' ;;
	Darwin) printf 'macos\n' ;;
	MINGW* | MSYS* | CYGWIN* | Windows_NT)
		err "this script does not install on Windows. Use install.ps1 instead:
    irm https://raw.githubusercontent.com/${QUIVER_REPO}/develop/install.ps1 | iex"
		;;
	*)
		err "unsupported operating system: ${kernel}"
		;;
	esac
}

detect_arch() {
	local machine
	machine=$(uname -m)
	case "$machine" in
	x86_64 | amd64) printf 'amd64\n' ;;
	aarch64 | arm64) printf 'arm64\n' ;;
	*) printf 'unknown\n' ;;
	esac
}

http_get() {
	if command -v curl >/dev/null 2>&1; then
		curl -fsSL --proto '=https' --tlsv1.2 "$1"
	elif command -v wget >/dev/null 2>&1; then
		wget -qO- "$1"
	else
		err "neither curl nor wget is available; cannot read ${1}"
	fi
}

http_download() {
	if command -v curl >/dev/null 2>&1; then
		curl -fsSL --proto '=https' --tlsv1.2 -o "$2" "$1"
	elif command -v wget >/dev/null 2>&1; then
		wget -qO "$2" "$1"
	else
		err "neither curl nor wget is available; cannot download ${1}"
	fi
}

release_url() {
	if [ -n "$QUIVER_TAG" ]; then
		printf '%s/repos/%s/releases/tags/%s\n' "$QUIVER_API" "$QUIVER_REPO" "$QUIVER_TAG"
	else
		printf '%s/repos/%s/releases/latest\n' "$QUIVER_API" "$QUIVER_REPO"
	fi
}

list_asset_urls() {
	grep -o '"browser_download_url"[[:space:]]*:[[:space:]]*"[^"]*"' |
		sed -e 's/.*"browser_download_url"[[:space:]]*:[[:space:]]*"//' -e 's/"$//'
}

arch_pattern() {
	case "$1" in
	amd64) printf '(amd64|x86_64|x64)\n' ;;
	arm64) printf '(arm64|aarch64)\n' ;;
	*) printf '.\n' ;;
	esac
}

select_asset_url() {
	local platform arch urls pattern narrowed
	platform=$1
	arch=$2

	case "$platform" in
	linux) pattern='\.AppImage$' ;;
	macos) pattern='\.dmg$' ;;
	*) err "cannot select an asset for platform ${platform}" ;;
	esac

	urls=$(list_asset_urls | grep -E "$pattern" || true)
	if [ -z "$urls" ]; then
		err "this release publishes no ${pattern} asset for ${platform}"
	fi

	narrowed=$(printf '%s\n' "$urls" | grep -Ei "$(arch_pattern "$arch")" || true)
	if [ -n "$narrowed" ]; then
		urls=$narrowed
	fi

	printf '%s\n' "$urls" | head -n 1
}

select_checksums_url() {
	list_asset_urls | grep -Ei '/(checksums(\.txt)?|SHA256SUMS(\.txt)?)$' | head -n 1 || true
}

asset_digest() {
	local url digest hex
	url=$1

	digest=$(
		tr -d '\n\r' |
			grep -oE '"(digest|browser_download_url)"[[:space:]]*:[[:space:]]*("[^"]*"|null)' |
			sed -e 's/"[[:space:]]*:[[:space:]]*/ /' -e 's/"//g' |
			awk -v want="$url" '
				$1 == "digest" { d = $2 }
				$1 == "browser_download_url" { u = $2 }
				(u != "" && d != "") {
					if (u == want) { print d; exit }
					u = ""; d = ""
				}
			'
	)

	case "$digest" in
	sha256:*) hex=${digest#sha256:} ;;
	*) return 0 ;;
	esac

	if [ "${#hex}" -ne 64 ]; then
		return 0
	fi
	printf '%s' "$hex" | grep -qE '^[0-9a-fA-F]+$' || return 0

	printf '%s\n' "$hex" | tr 'A-F' 'a-f'
}

sha256_of() {
	if command -v sha256sum >/dev/null 2>&1; then
		sha256sum "$1" | cut -d' ' -f1
	elif command -v shasum >/dev/null 2>&1; then
		shasum -a 256 "$1" | cut -d' ' -f1
	else
		printf '\n'
	fi
}

expected_sum() {
	printf '%s\n' "$1" | awk -v want="$2" '
		{ name = $2; sub(/^\*/, "", name); if (name == want) { print $1; exit } }
	'
}

verify_checksum() {
	local file sums_url digest name sums want got
	file=$1
	sums_url=$2
	digest=${3:-}
	name=$(basename "$file")

	if [ -n "$digest" ]; then
		want=$digest
	elif [ -z "$sums_url" ]; then
		warn "this release publishes no checksum for ${name}, so the download could not be verified beyond TLS"
		return 0
	else
		sums=$(http_get "$sums_url")
		want=$(expected_sum "$sums" "$name")
		if [ -z "$want" ]; then
			warn "the checksum manifest has no entry for ${name}; skipping verification"
			return 0
		fi
	fi

	got=$(sha256_of "$file")
	if [ -z "$got" ]; then
		warn "neither sha256sum nor shasum is available; skipping verification"
		return 0
	fi

	if [ "$want" != "$got" ]; then
		rm -f "$file"
		err "checksum mismatch for ${name}: expected ${want}, got ${got}"
	fi
	say "Checksum verified."
}

appimage_path() {
	printf '%s/Quiver/Quiver.AppImage\n' "${XDG_DATA_HOME:-$HOME/.local/share}"
}

install_linux() {
	local src target dir
	src=$1
	target=$(appimage_path)
	dir=$(dirname "$target")

	mkdir -p "$dir" || err "cannot create ${dir}: no write permission"
	chmod +x "$src"
	mv -f "$src" "$target" || err "cannot write ${target}: no write permission"

	say "Installed to ${target}"
	say "Run it with: ${target}"
}

install_macos() {
	local dmg dest
	dmg=$1

	QUIVER_MOUNTPOINT=$(dirname "$dmg")/mnt
	mkdir -p "$QUIVER_MOUNTPOINT"
	hdiutil attach "$dmg" -mountpoint "$QUIVER_MOUNTPOINT" -nobrowse -quiet ||
		err "could not mount ${dmg}"

	if [ ! -d "$QUIVER_MOUNTPOINT/Quiver.app" ]; then
		err "the disk image does not contain Quiver.app"
	fi

	dest=/Applications
	[ -w "$dest" ] || dest="$HOME/Applications"
	mkdir -p "$dest" || err "cannot create ${dest}: no write permission"

	rm -rf "$dest/Quiver.app"
	ditto "$QUIVER_MOUNTPOINT/Quiver.app" "$dest/Quiver.app" ||
		err "cannot write ${dest}/Quiver.app: no write permission"

	say "Installed to ${dest}/Quiver.app"
	say "Open it with: open -a \"${dest}/Quiver.app\""
}

main() {
	while [ $# -gt 0 ]; do
		case "$1" in
		-h | --help)
			usage
			return 0
			;;
		--tag)
			if [ $# -lt 2 ]; then
				err "--tag requires a value"
			fi
			QUIVER_TAG=$2
			shift 2
			;;
		--tag=*)
			QUIVER_TAG=${1#--tag=}
			shift
			;;
		*)
			err "unknown option: $1 (try --help)"
			;;
		esac
	done

	need_cmd uname
	need_cmd mktemp

	local platform arch json url sums_url digest file
	platform=$(detect_platform)
	arch=$(detect_arch)

	say "Installing Quiver Desktop for ${platform}/${arch}..."

	json=$(http_get "$(release_url)") ||
		err "could not read the release list from GitHub. Check your connection and try again."
	if [ -z "$json" ]; then
		err "GitHub returned an empty release document. ${QUIVER_REPO} may have no published release yet."
	fi

	url=$(printf '%s' "$json" | select_asset_url "$platform" "$arch")
	sums_url=$(printf '%s' "$json" | select_checksums_url)
	digest=$(printf '%s' "$json" | asset_digest "$url")

	QUIVER_TMPDIR=$(mktemp -d)
	trap cleanup EXIT
	file="$QUIVER_TMPDIR/$(basename "$url")"

	say "Downloading $(basename "$url")..."
	http_download "$url" "$file" || err "download failed: ${url}"

	verify_checksum "$file" "$sums_url" "$digest"

	case "$platform" in
	linux) install_linux "$file" ;;
	macos) install_macos "$file" ;;
	esac

	say "Done."
}

if [ "${QUIVER_INSTALL_SOURCE_ONLY:-0}" != "1" ]; then
	main "$@"
fi
