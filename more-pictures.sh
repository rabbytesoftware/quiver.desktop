#!/usr/bin/env bash
# Gives the demo a banner and an icon for every drawing in art/, for a build that takes pictures.
# Run it in a checkout made for that build only. Never commit what it changes.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)/crates/quiver-app/src/demo"
cat >> art.rs <<'R'

pub(super) fn banner_of(slug: &str) -> Option<String> {
    let known = ["minecraft", "game-servers", "postgres", "grafana", "syncthing", "terraria-server", "rust-server"];
    known.contains(&slug).then(|| format!("{}/{slug}-banner.svg", served_at().unwrap_or_default()))
}

pub(super) fn icon_of(slug: &str) -> Option<String> {
    let known = ["minecraft", "game-servers", "postgres", "grafana", "terraria-server", "rust-server"];
    known.contains(&slug).then(|| format!("{}/{slug}-icon.svg", served_at().unwrap_or_default()))
}
R
sed -i 's/row.banner.then(art::icon).flatten()/art::icon_of(row.slug)/; s/row.banner.then(art::banner)/art::banner_of(row.slug)/' library/mod.rs
sed -i 's/art::icon()/art::icon_of("game-servers")/; s/Some(art::banner())/art::banner_of("game-servers")/' collections.rs
sed -i 's/^        description: description.into(),/&\n        icon: super::art::icon_of(slug),\n        banner: super::art::banner_of(slug),/' popular.rs
sed -i -E 's/^( +)icon: .*,/\1icon: art::icon_of(namespace.rsplit("\/").next().unwrap_or_default()),/; s/^( +)banner: .*,/\1banner: art::banner_of(namespace.rsplit("\/").next().unwrap_or_default()),/' search.rs
