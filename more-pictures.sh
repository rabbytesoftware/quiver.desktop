#!/usr/bin/env bash
# Gives the demo a banner for every drawing in art/, for a build that takes pictures. Never commit what it changes.
# Undo it with: git checkout crates/quiver-app/src/demo/pictures.rs
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
file=crates/quiver-app/src/demo/pictures.rs
sed -i -E '
s/^const WITH_A_BANNER.*/const WITH_A_BANNER: [\&str; 7] = ["minecraft", "game-servers", "postgres", "grafana", "syncthing", "terraria-server", "rust-server"];/
s/^const WITH_AN_ICON.*/const WITH_AN_ICON: [\&str; 6] = ["minecraft", "game-servers", "postgres", "grafana", "terraria-server", "rust-server"];/
' "$file"
