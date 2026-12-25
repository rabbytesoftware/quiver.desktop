#!/usr/bin/env python3
"""Pictures and element trees of the list pages of the demo, one PNG and one JSON a shot.

  cargo build -p quiver-app --features e2e-bridge
  scripts/look-lists.py <folder> [words...] [--jobs 4] [--list]

Only shots whose name has one of the words are taken. Needs Xvfb, openbox, xdotool and ImageMagick.
"""

import argparse
import base64
import functools
import http.server
import json
import os
import queue
import socket
import subprocess
import sys
import tempfile
import threading
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
APP = ROOT / "target/debug/quiverdesktop"
SCREEN = "2000x3000x24"
DESIGN = (1384, 844)
WHOLE = (1384, 2400)
WIDTHS = [(800, 600), (1000, 844), (1280, 844), (1920, 1080)]
SAME_PICTURES = 6
ANSWER_WITHIN = 30
MINECRAFT = "github.com/rabbyte/minecraft"
GAMES = "github.com/rabbyte/game-servers"

HOVER, MENU, CLICK, TYPE, WAIT = "ui.hover", "ui.right_click", "ui.click", "ui.type", "wait.node"


def raised(tile):
    return [(HOVER, {"id": tile}), (WAIT, {"id": tile, "state_contains": "lifted", "present": True})]


def pages():
    library = f"library.tile.{MINECRAFT}"
    yield "home", {}, {
        "hover": raised("home.recents.tile." + MINECRAFT),
        "hover-link": [(HOVER, {"id": "home.popular.browse-all"})],
        "hover-chip": [(HOVER, {"id": "home.chip.game"})],
        "hover-details": [(HOVER, {"id": "home.featured.details"})],
    }
    yield "library", {}, {
        "hover": raised(library),
        "hover-ready": raised("library.tile.github.com/rabbyte/factorio"),
        "hover-long": raised("library.tile.github.com/rabbyte/a-very-long-repository-name-for-one-arrow"),
        "hover-back": [(HOVER, {"id": "library.back"})],
        "menu": [(MENU, {"id": library})],
        "running": [(CLICK, {"id": "library.filter.running"})],
        "updates": [(CLICK, {"id": "library.filter.updates"})],
    }
    yield "recommended", {}, {
        "hover": raised("recommended.tile.github.com/loomlabs/factorio-headless"),
        "chosen": [(CLICK, {"id": "recommended.chip.database"})],
    }
    yield "collections", {}, {"hover": raised(f"collections.tile.{GAMES}")}
    yield "collection", {"QUIVER_DEMO_ROUTE": f"collection:{GAMES}"}, {
        "hover": raised(f"collection.tile.{MINECRAFT}"),
    }
    yield "search", {"QUIVER_DEMO_ROUTE": "search:server"}, {
        "hover": raised(f"search.tile.{MINECRAFT}"),
        "hover-row": [(HOVER, {"id": "search.facet.tag.java"})],
        "narrowed": [(CLICK, {"id": "search.facet.tag.java"})],
        "stars": [(CLICK, {"id": "search.sort.stars"})],
        "inspector": [(CLICK, {"id": "search.sources"})],
    }
    yield "search-nothing", {"QUIVER_DEMO_ROUTE": "search:zzzz"}, {}
    yield "search-start", {"QUIVER_DEMO_ROUTE": "search:"}, {}
    yield "extensions", {"QUIVER_DEMO_ROUTE": f"extensions:{MINECRAFT}"}, {
        "hover": raised("search.tile.github.com/blockworks/world-map"),
    }
    yield "arrow-extensions", {"QUIVER_DEMO_ROUTE": f"arrow:{MINECRAFT}"}, {
        "found": [(TYPE, {"id": "arrow.extensions.search", "text": "world"})],
        "nothing": [(TYPE, {"id": "arrow.extensions.search", "text": "zzzz"})],
    }
    yield "downloads", {}, {
        "hover": raised(f"downloads.tile.{MINECRAFT}"),
        "hover-failed": raised("downloads.tile.github.com/rabbyte/terraria"),
        "hover-clear": [(HOVER, {"id": "downloads.clear"})],
    }


def scenes():
    for page, env, acts in pages():
        env = {"QUIVER_DEMO_ROUTE": page, **env}
        for theme in ("light", "dark"):
            lit = {**env, "QUIVER_DEMO_THEME": theme}
            shots = [("rest", DESIGN, []), ("whole", WHOLE, [])]
            if theme == "light":
                shots += [(f"{width}", (width, height), []) for width, height in WIDTHS]
            yield f"{page}.{theme}", lit, shots
            for act, steps in acts.items():
                yield f"{page}.{theme}", lit, [(act, WHOLE if page != "library" else DESIGN, steps)]
    staged = ["home", "library", "recommended", "collections", "collection", "search", "downloads"]
    routes = {page: env.get("QUIVER_DEMO_ROUTE", page) for page, env, _ in pages()}
    for page in staged:
        for stage in ("loading", "failed", "disconnected", "empty"):
            for theme in ("light", "dark"):
                env = {"QUIVER_DEMO_ROUTE": routes[page], "QUIVER_DEMO_THEME": theme, "QUIVER_DEMO_STAGE": stage}
                yield f"{page}.{theme}", env, [(stage, DESIGN, [])]


class Bridge:
    def __init__(self, port):
        self.stream = socket.create_connection(("127.0.0.1", port), ANSWER_WITHIN).makefile("rw")
        self.asked = 0

    def call(self, method, **params):
        self.asked += 1
        request = {"jsonrpc": "2.0", "id": self.asked, "method": method, "params": params}
        self.stream.write(json.dumps(request) + "\n")
        self.stream.flush()
        answer = json.loads(self.stream.readline())
        if answer.get("error"):
            raise RuntimeError(f"{method} {params}: {answer['error']['message']}")
        return answer.get("result")

    def picture(self):
        return base64.b64decode(self.call("window.screenshot")["png_base64"])

    def settled_picture(self):
        before = self.picture()
        for _ in range(SAME_PICTURES):
            now = self.picture()
            if now == before:
                return now
            before = now
        return before


class Display:
    def __init__(self):
        read, write = os.pipe()
        command = ["Xvfb", "-displayfd", str(write), "-screen", "0", SCREEN, "-noreset", "-nolisten", "tcp"]
        self.server = subprocess.Popen(command, pass_fds=[write], stderr=subprocess.DEVNULL)
        os.close(write)
        with os.fdopen(read) as ready:
            self.name = f":{ready.readline().strip()}"
        env = {**os.environ, "DISPLAY": self.name}
        self.manager = subprocess.Popen(["openbox"], env=env, stderr=subprocess.DEVNULL)

    def close(self):
        for process in (self.manager, self.server):
            process.terminate()
            process.wait()


def take(scene, display, pictures, folder):
    name, wanted, shots = scene
    with tempfile.TemporaryDirectory(prefix="quiver-look-") as home:
        env = {key: value for key, value in os.environ.items() if key != "WAYLAND_DISPLAY"}
        env |= {
            "DISPLAY": display.name,
            "HOME": home,
            "TMPDIR": home,
            "XDG_STATE_HOME": f"{home}/state",
            "QUIVER_E2E_PORT": "0",
            "QUIVER_DEMO_PICTURES": pictures,
            "ZED_ALLOW_EMULATED_GPU": "1",
            "VK_ICD_FILENAMES": "/usr/share/vulkan/icd.d/lvp_icd.json",
            **wanted,
        }
        with open(folder / f"{name}.log", "ab") as log:
            app = subprocess.Popen([APP, "--demo"], env=env, stdout=subprocess.PIPE, stderr=log, text=True)
            try:
                shoot(app, name, shots, folder)
            finally:
                app.terminate()
                app.wait()


def shoot(app, name, shots, folder):
    port = next(line for line in app.stdout if line.startswith("QUIVER_BRIDGE_PORT="))
    bridge = Bridge(int(port.split("=")[1]))
    bridge.call("wait.signal", signal="first-frame", timeout_ms=ANSWER_WITHIN * 1000)
    for shot, (width, height), steps in shots:
        bridge.call("window.resize", width=width, height=height)
        bridge.settled_picture()
        for method, params in steps:
            waits = {"timeout_ms": ANSWER_WITHIN * 1000} if method == WAIT else {}
            bridge.call(method, **params, **waits)
        picture = bridge.settled_picture()
        tree = bridge.call("ui.tree")
        tree["nodes"].sort(key=lambda node: (node["y"], node["x"], node["id"]))
        rows = ",\n".join(json.dumps(node) for node in tree["nodes"])
        (folder / f"{name}.{shot}.png").write_bytes(picture)
        (folder / f"{name}.{shot}.json").write_text(f"[\n{rows}\n]\n")


def serve_pictures(folder):
    for name, size in (("banner", "1280x640"), ("icon", "256x256")):
        source = ROOT / f"docs/quiver-{name}.svg"
        fill = ["-resize", f"{size}^", "-gravity", "center", "-extent", size]
        command = ["convert", "-background", "none", str(source), *fill, f"{folder}/{name}.png"]
        subprocess.run(command, check=True)

    class Quiet(http.server.SimpleHTTPRequestHandler):
        def log_message(self, *_):
            pass

    handler = functools.partial(Quiet, directory=folder)
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return f"http://127.0.0.1:{server.server_port}"


def chosen(words):
    for name, env, shots in scenes():
        kept = [shot for shot in shots if not words or any(word in f"{name}.{shot[0]}" for word in words)]
        if kept:
            yield name, env, kept


def work(waiting, pictures, folder, failures):
    display = Display()
    try:
        while True:
            scene = waiting.get_nowait()
            try:
                take(scene, display, pictures, folder)
            except (RuntimeError, OSError, StopIteration, ValueError) as error:
                failures.append(f"{scene[0]} {[shot[0] for shot in scene[2]]}: {error!r}")
    except queue.Empty:
        display.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("folder", type=Path)
    parser.add_argument("words", nargs="*")
    parser.add_argument("--jobs", type=int, default=os.cpu_count())
    parser.add_argument("--list", action="store_true")
    asked = parser.parse_args()
    wanted = list(chosen(asked.words))
    if asked.list:
        print("\n".join(f"{name}.{shot[0]}" for name, _, shots in wanted for shot in shots))
        return 0
    asked.folder.mkdir(parents=True, exist_ok=True)
    waiting, failures = queue.Queue(), []
    for scene in wanted:
        waiting.put(scene)
    with tempfile.TemporaryDirectory(prefix="quiver-look-art-") as art:
        pictures = serve_pictures(art)
        jobs = [
            threading.Thread(target=work, args=(waiting, pictures, asked.folder, failures))
            for _ in range(min(asked.jobs, len(wanted)))
        ]
        for job in jobs:
            job.start()
        for job in jobs:
            job.join()
    print("\n".join(failures), file=sys.stderr)
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
