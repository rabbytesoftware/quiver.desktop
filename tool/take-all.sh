#!/usr/bin/env bash
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
app=$1 checkout=$2 out=$3
export PYTHONDONTWRITEBYTECODE=1
QUIVER_CHECKOUT=$checkout QUIVER_PICTURES_APP=$app python3 "$here/page_pictures.py" "$out/page"
QUIVER_ROOT=$checkout QUIVER_E2E_APP_BINARY=$app python3 "$here/look-lists.py" "$out/lists"
QUIVER_BIN=$app python3 "$here/capture_settings.py" "$out/settings"
python3 "$here/capture_look.py" --repo "$checkout" --binary "$app" --out "$out/shell"
