#!/usr/bin/env python3
"""Pictures and element trees of the demo's screens, driven through the e2e bridge.

  cargo build -p quiver-app --features e2e-bridge
  python3 capture_look.py --repo <checkout> --out /tmp/look [--only sidebar,home] [--mode light] [--jobs 4]

Every scene is one start of the app; each of its shots is a list of steps and lands as <shot>-<mode>.png and .json, in
the Auto theme with the colour of its page.
Needs Xvfb, openbox, xdotool and ImageMagick.
"""
import argparse
import base64
import concurrent.futures
import functools
import http.server
import json
import os
import queue
import shutil
import struct
import subprocess
import sys
import tempfile
import threading
import time

from bridge import Bridge

BOARD = (1384, 844)
WIDTHS = [(800, 600), (1000, 844), (1280, 844), (1920, 1080)]
SAME = 4
BETWEEN = 0.15
GAMES = "github.com/rabbyte/game-servers"
MINECRAFT = "github.com/rabbyte/minecraft"
CADDY = "github.com/rabbyte/caddy"


def sizes(name):
    return [(f"{name}-{width}", [("size", width, height)]) for width, height in WIDTHS]


def scene(route="", shots=None, **env):
    asked = {f"QUIVER_DEMO_{key.upper()}": value for key, value in env.items()}
    return {**({"QUIVER_DEMO_ROUTE": route} if route else {}), **asked}, shots


SCENES = {
    "home": scene(shots=[("home", []), *sizes("home")]),
    "flat": scene(theme="{mode}", shots=[("home-flat", [])]),
    "sidebar": scene(shots=[
        ("row-hover", [("hover", f"sidebar.row.{CADDY}")]),
        ("tab-hover", [("hover", "sidebar.mode.library")]),
        ("icon-hover", [("hover", "sidebar.settings")]),
        ("toggle-hover", [("hover", "sidebar.toggle")]),
        ("versions-hover", [("hover", "sidebar.build")]),
        ("row-menu", [("rclick", f"sidebar.row.{CADDY}")]),
    ]),
    "hidden": scene(shots=[
        ("sidebar-hidden", [("click", "sidebar.toggle"), ("away",)]),
        ("sidebar-peeking", [("point", 1, 400)]),
    ]),
    "tree": scene(folder="Weekend servers", extensions="1", shots=[
        ("tree", []),
        ("tree-hover", [("hover", f"sidebar.row.{MINECRAFT}")]),
        ("tree-selected", [("click", f"sidebar.row.{MINECRAFT}"), ("away",)]),
        ("tree-renaming", [("double", "sidebar.folder.folder-1"), ("away",)]),
    ]),
    "drag": scene(folder="Weekend servers", extensions="1", shots=[
        ("drag-between", [("drag", "sidebar.row.github.com/rabbyte/jellyfin", "sidebar.row.github.com/rabbyte/grafana", -14)]),
        ("drag-into", [("carry", "sidebar.folder.folder-1", 0)]),
    ]),
    "right": scene(sidebar="right", shots=[("sidebar-right", [])]),
    "w250": scene(sidebar="left:250", shots=[("sidebar-250", [])]),
    "w340": scene(sidebar="left:340", shots=[("sidebar-340", [])]),
    "w460": scene(sidebar="left:460", shots=[("sidebar-460", [])]),
    "w640": scene(sidebar="left:640", shots=[("sidebar-640", [])]),
    "hosts": scene(hosts="1", shots=[
        ("hosts", [("click", "sidebar.hosts"), ("away",)]),
        ("hosts-hover", [("hover", "hosts.tab.mock-home-lab")]),
    ]),
    "first-launch": scene("first-launch", [
        ("first-launch", []),
        *sizes("first-launch"),
        ("first-launch-hover", [("size", *BOARD), ("hover", "first-launch.slot")]),
    ]),
    "first-launch-page": scene("first-launch:arrow", [("first-launch-page", [])]),
    "unreachable": scene(state="unreachable", shots=[("unreachable", []), *sizes("unreachable")]),
    "failed": scene(state="failed", shots=[("failed", [])]),
    "empty": scene(state="empty", shots=[("empty", [])]),
    "library": scene("library", [("library", [])]),
    "recommended": scene("recommended", [("recommended", [])]),
    "collection": scene(f"collection:{GAMES}", [("collection", [])]),
    "arrow": scene(f"arrow:{MINECRAFT}", [("arrow", []), *sizes("arrow")]),
    "search": scene("search:server", [("search", [])]),
    "downloads": scene("downloads", [("downloads", [])]),
    "loading-home": scene(state="loading", shots=[("loading-home", []), *sizes("loading-home")]),
    "loading-library": scene("library", [("loading-library", [])], state="loading"),
    "loading-recommended": scene("recommended", [("loading-recommended", [])], state="loading"),
    "loading-collections": scene("collections", [("loading-collections", [])], state="loading"),
    "loading-collection": scene(f"collection:{GAMES}", [("loading-collection", []), *sizes("loading-collection")], state="loading"),
    "loading-arrow": scene(f"arrow:{MINECRAFT}", [("loading-arrow", []), *sizes("loading-arrow")], state="loading"),
    "loading-search": scene("search:server", [("loading-search", [])], state="loading"),
    "appearance": scene("settings:appearance", [("appearance", []), ("theme-manual", [("click", "settings.theme.manual"), ("away",)])]),
    "inspect": scene(f"arrow:{MINECRAFT}:inspect", [("inspect", [])]),
}


def serve_pictures(repo, folder):
    for name in ("icon", "banner"):
        shutil.copy(os.path.join(repo, "docs", f"quiver-{name}.svg"), os.path.join(folder, f"{name}.png"))
    quiet = type("Quiet", (http.server.SimpleHTTPRequestHandler,), {"log_message": lambda *_: None})
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(quiet, directory=folder))
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return f"http://127.0.0.1:{server.server_port}"


def until(what, holds, limit=30):
    end = time.monotonic() + limit
    while time.monotonic() < end:
        if holds():
            return
        time.sleep(0.05)
    raise TimeoutError(what)


class Desktop:
    def __init__(self, number):
        self.env = {**os.environ, "DISPLAY": f":{number}"}
        self.env.pop("WAYLAND_DISPLAY", None)
        quiet = {"stdout": subprocess.DEVNULL, "stderr": subprocess.DEVNULL}
        screen = ["Xvfb", f":{number}", "-screen", "0", "2000x1240x24", "-noreset", "-nolisten", "tcp"]
        self.running = [subprocess.Popen(screen, **quiet)]
        until("the X server", lambda: self.run("xdpyinfo").returncode == 0)
        self.running.append(subprocess.Popen(["openbox"], env=self.env, **quiet))
        until("the window manager", lambda: b"window id" in self.run("xprop", "-root", "_NET_SUPPORTING_WM_CHECK").stdout)

    def run(self, *command):
        return subprocess.run(command, env=self.env, capture_output=True)

    def point(self, x, y):
        self.run("xdotool", "mousemove", str(x), str(y))

    def close(self):
        for process in reversed(self.running):
            process.terminate()


class App:
    def __init__(self, binary, desktop, env, home):
        self.desktop = desktop
        env = {
            **desktop.env, **env, "HOME": home, "QUIVER_HOME": os.path.join(home, ".quiver"), "TMPDIR": home, "QUIVER_E2E_PORT": "0",
            "ZED_ALLOW_EMULATED_GPU": "1", "VK_ICD_FILENAMES": "/usr/share/vulkan/icd.d/lvp_icd.json",
        }
        self.log = open(os.path.join(home, "app.log"), "w+")
        self.process = subprocess.Popen([binary, "--demo"], env=env, stdout=subprocess.PIPE, stderr=self.log, text=True)
        port = next((line.split("=")[1] for line in self.process.stdout if line.startswith("QUIVER_BRIDGE_PORT=")), None)
        if port is None:
            self.log.seek(0)
            raise RuntimeError(f"the app opened no bridge: {self.log.read()[-600:]}")
        threading.Thread(target=self.process.stdout.read, daemon=True).start()
        self.bridge = Bridge(int(port))
        self.bridge.signal("first-frame", 60000)

    def settle(self):
        seen, same = None, 0
        while same < SAME:
            time.sleep(BETWEEN)
            nodes = self.bridge.call("ui.tree")["nodes"]
            same = same + 1 if nodes == seen else 0
            seen = nodes

    def picture(self):
        return base64.b64decode(self.bridge.call("window.screenshot")["png_base64"])

    def do(self, step):
        kind, *rest = step
        if kind == "size":
            self.bridge.call("window.resize", {"width": rest[0], "height": rest[1]})
            until(f"the size {rest}", lambda: struct.unpack(">II", self.picture()[16:24]) == tuple(rest))
        elif kind == "away":
            self.settle()
            self.desktop.point(1999, 1239)
        elif kind == "point":
            self.point(rest[0] + 60, rest[1])
            self.point(*rest)
        elif kind == "drag":
            x, y = self.middle(rest[0])
            self.point(x, y)
            self.settle()
            self.desktop.run("xdotool", "mousedown", "1")
            for step in range(1, 5):
                time.sleep(BETWEEN)
                self.point(x + 4 * step, y + step)
            self.do(("carry", *rest[1:]))
        elif kind == "carry":
            x, y = self.middle(rest[0])
            for beside in (6, 3, 0):
                self.point(x + beside, y + rest[1])
                time.sleep(BETWEEN)
        elif kind == "key":
            self.bridge.call("ui.key", {"keys": rest[0]})
        else:
            method = {"hover": "ui.hover", "click": "ui.click", "rclick": "ui.right_click", "double": "ui.double_click"}[kind]
            self.bridge.call(method, {"id": rest[0]})

    def point(self, x, y):
        shown = self.desktop.run("xdotool", "search", "--name", "^Quiver$", "getwindowgeometry", "--shell").stdout.decode()
        place = dict(line.split("=") for line in shown.splitlines() if "=" in line)
        self.desktop.point(int(place["X"]) + int(x), int(place["Y"]) + int(y))

    def middle(self, id_):
        node = self.bridge.node(id_, 10000)
        return node["x"] + node["w"] / 2, node["y"] + node["h"] / 2

    def close(self):
        self.desktop.run("xdotool", "mouseup", "1")
        self.process.terminate()
        self.process.wait(10)
        self.log.close()


def capture(name, mode, binary, pictures, desktops, out):
    asked, shots = SCENES[name]
    env = {"QUIVER_DEMO_THEME": "auto-{mode}", "QUIVER_DEMO_PICTURES": pictures, "QUIVER_DEMO_STRIP": "none", **asked}
    env = {key: value.replace("{mode}", mode) for key, value in env.items()}
    desktop, failed = desktops.get(), []
    try:
        with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as home:
            desktop.point(1999, 1239)
            app = App(binary, desktop, env, home)
            try:
                app.do(("size", *BOARD))
                for shot, steps in shots:
                    failed += take(app, shot, steps, os.path.join(out, f"{shot}-{mode}"))
            finally:
                app.close()
    except Exception as error:
        failed.append(f"{name}-{mode}: {error}")
    finally:
        desktops.put(desktop)
    return failed


def take(app, shot, steps, path):
    try:
        for step in steps:
            app.do(step)
        app.settle()
        picture, tree = app.picture(), app.bridge.call("ui.tree")
    except Exception as error:
        return [f"{shot}: {error}"]
    with open(f"{path}.png", "wb") as file:
        file.write(picture)
    with open(f"{path}.json", "w") as file:
        json.dump(sorted(tree["nodes"], key=lambda node: node["id"]), file, indent=1)
    return []


def capture_all(names, modes, asked, desktops):
    with tempfile.TemporaryDirectory() as folder, concurrent.futures.ThreadPoolExecutor(asked.jobs) as pool:
        pictures = serve_pictures(asked.repo, folder)
        work = [pool.submit(capture, name, mode, asked.binary, pictures, desktops, asked.out) for name in names for mode in modes]
        return [line for done in work for line in done.result()]


def main():
    asked = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    asked.add_argument("--out", required=True)
    asked.add_argument("--only", default="", help="beginnings of scene names, with commas between them")
    asked.add_argument("--mode", choices=["light", "dark", "both"], default="both")
    asked.add_argument("--jobs", type=int, default=os.cpu_count())
    asked.add_argument("--repo", default=os.getcwd())
    asked.add_argument("--binary", help="target/debug/quiver of the checkout when left out")
    asked = asked.parse_args()
    asked.binary = asked.binary or os.path.join(asked.repo, "target", "debug", "quiver")
    begins = tuple(asked.only.split(","))
    names = [name for name in SCENES if name.startswith(begins)]
    modes = ["light", "dark"] if asked.mode == "both" else [asked.mode]
    os.makedirs(asked.out, exist_ok=True)
    desktops = queue.Queue()
    try:
        for number in range(asked.jobs):
            desktops.put(Desktop(200 + os.getpid() % 500 + number))
        failed = capture_all(names, modes, asked, desktops)
    finally:
        while not desktops.empty():
            desktops.get().close()
    print("\n".join(failed) or f"{len(names) * len(modes)} scenes in {asked.out}")
    sys.exit(bool(failed))


if __name__ == "__main__":
    main()
