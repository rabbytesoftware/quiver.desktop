#!/usr/bin/env python3
"""Compares the trees of a folder of pictures with the places the design gives (window 1384x844)."""

import json
import sys
from pathlib import Path

ALLOWED = 1.0
M = "github.com/rabbyte/minecraft"
TABLE = """
home.light.whole home.featured.details - - - -
home.light.whole section.home-recents 338 418.5 1002 37.2
home.light.whole home.recents.tile.github.com/rabbyte/minecraft 338 473.7 324.7 -
home.light.whole home.recents.tile.github.com/rabbyte/postgres 676.7 473.7 324.7 -
home.light.whole home.recents.tile.github.com/rabbyte/syncthing 1015.3 473.7 324.7 -
home.light.whole tile.github.com/rabbyte/minecraft.badge 574.8 483.7 77.9 22
home.light.whole section.home-popular 338 717.4 1002 37.8
home.light.whole home.popular.browse-all 1276.9 725.4 63.1 16.8
home.light.whole home.chip.all 338 769.2 39 28
library.light.rest library.back 338 30 - 24
library.light.rest library.filter.all 338 128 - 28
library.light.rest library.tile.github.com/rabbyte/a-very-long-repository-name-for-one-arrow 338 184 240 -
library.light.rest library.tile.github.com/rabbyte/caddy 592 184 240 -
library.light.rest library.tile.github.com/rabbyte/factorio 846 184 240 -
library.light.rest library.tile.github.com/rabbyte/grafana 1100 184 240 -
collections.light.rest collections.tile.github.com/rabbyte/game-servers 338 138 240 -
collection.light.rest collection.hero.banner 778.9 68 561.1 280.5
search.light.whole search.for.field 338 89 190 30
search.light.whole search.for.github.com/rabbyte/minecraft 338 123 190 30
search.light.whole search.sort.relevance 1193.4 73.6 60.1 16.8
search.light.whole search.sort.name 1265.4 73.6 33.3 16.8
search.light.whole search.sort.stars 1310.7 73.6 29.3 16.8
search.light.whole search.shelf.vault 560 114 780 12
search.light.whole search.tile.github.com/rabbyte/minecraft 560 140 250.7 -
search.light.whole search.tile.github.com/rabbyte/rust-dedicated 824.7 140 250.7 -
search-nothing.light.rest search.empty 560 116 - 18.2
downloads.light.whole downloads.current.banner 778.9 96 561.1 280.5
downloads.light.whole downloads.progress 338 376.5 1002 52
downloads.light.whole downloads.tile.github.com/rabbyte/minecraft 338 496.5 324.7 197.7+-
downloads.light.whole downloads.clear 1267.5 - 72.5 28
downloads.light.empty downloads.empty 338 102 - 18.2
arrow-extensions.light.whole arrow.extensions.kind.all 427.7 420.5 - 36.2
"""


def main():
    folder, wrong = Path(sys.argv[1]), 0
    for line in TABLE.strip().splitlines():
        shot, node_id, *wanted = line.split()
        file = folder / f"{shot}.json"
        if not file.exists():
            continue
        nodes = json.loads(file.read_text())
        found = [node for node in nodes if node["id"] == node_id]
        if not found:
            print(f"?? {shot} {node_id} is not in the tree")
            continue
        seen = [found[0][key] for key in "xywh"]
        for name, want, has in zip("xywh", wanted, seen):
            if want[-1] == "-" or abs(float(want) - has) <= ALLOWED:
                continue
            wrong += 1
            print(f"{shot} {node_id} {name}: {has:.1f}, wanted {want}")
    print(f"{wrong} values differ")


main()
