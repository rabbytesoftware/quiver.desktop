#!/usr/bin/env python3
"""Pictures and element trees of the arrow page and of every banner. Usage: see docs/e2e.md, "The demo's screens"."""
import contextlib
import functools
import http.server
import json
import os
import pathlib
import queue
import re
import subprocess
import sys
import tempfile
import threading
import time

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "xtask/src/perf"))
import x11  # noqa: E402
from bridge import Bridge  # noqa: E402
from PIL import ImageChops, ImageGrab  # noqa: E402

APP = pathlib.Path(os.environ.get("QUIVER_PICTURES_APP", ROOT / "target/debug/quiver"))
PICTURES = ROOT / "scripts/demo-pictures"
WORKERS = 4
SCREEN = "2000x1300x24"
SIZE = (1384, 844)
WIDTHS = [(800, 600), (1000, 844), (1280, 844), (1920, 1080)]
MOST_LOOKS = 10
BETWEEN_LOOKS = 0.15
BESIDE_THE_SIDEBAR = 300
LONGEST_WAIT = 20
MINE = "arrow:github.com/rabbyte/minecraft"
TERRARIA = "arrow:github.com/aetherforge/terraria-server"
LIBRARY = "arrow:github.com/rabbyte/"
COLLECTION = "collection:github.com/rabbyte/game-servers"


def plain(name, size=SIZE):
    return [("size", size), ("shot", name)]


def wide(name):
    return [step for size in WIDTHS for step in plain(f"{name}-{size[0]}", size)]


def scrolled(name, by=700):
    return [("scroll", ("screen.arrow", by)), ("shot", name)]


def hovered(name, ids):
    return [step for id_ in ids for step in (("hover", id_), ("shot", f"{name}-over-{id_.split('.')[-1]}"))]


def runs():
    """name, environment, steps; one start of the app each."""
    for theme in ("light", "dark"):
        def run(name, route, steps, **env):
            full = f"{name}-{theme}"
            env = {f"QUIVER_DEMO_{key.upper()}": value for key, value in env.items()}
            env |= {"QUIVER_DEMO_THEME": theme, "QUIVER_DEMO_NO_STRIP": "1"}
            if route:
                env["QUIVER_DEMO_ROUTE"] = route
            return full, env, [(kind, f"{full}{arg}" if kind == "shot" else arg) for kind, arg in steps]

        yield run("arrow-absent", TERRARIA, plain("") + wide("") + [("size", SIZE)] + scrolled("-scrolled") + [("scroll", ("screen.arrow", 900)), ("shot", "-end")])
        yield run("arrow-absent-hover", TERRARIA, plain("") + hovered("", [
            "arrow.action.install", "arrow.preview", "arrow.action.add-to-library", "arrow.open-inspect", "arrow.back"]))
        yield run("arrow-absent-preview", TERRARIA, [("size", SIZE), ("click", "arrow.preview"), ("shot", "")])
        yield run("arrow-absent-drawn", "arrow:github.com/loomlabs/factorio-headless", plain("") + wide(""))
        yield run("arrow-auto-made", "arrow:github.com/sparkdev/mise", plain(""))
        yield run("arrow-extension", "arrow:github.com/blockworks/better-biomes", plain(""))
        yield run("arrow-running", MINE, plain("") + wide("") + [("size", SIZE)] + scrolled("-scrolled"))
        yield run("arrow-running-hover", MINE, plain("") + hovered("", ["arrow.action.stop", "arrow.action.restart", "arrow.more"]))
        yield run("arrow-running-menu", MINE, [("size", SIZE), ("click", "arrow.more"), ("shot", "")])
        for slug, shown in (("a-very-long-repository-name-for-one-arrow", "long-name"), ("caddy", "updating"), ("factorio", "run-failed"),
                            ("jellyfin", "uninstalling"), ("nats", "draining"), ("pixelmon-assets", "package"), ("postgres", "queued"),
                            ("redis", "installing"), ("syncthing", "lost-track"), ("terraria", "job-failed"), ("valheim", "ready")):
            widths = wide("") if slug.startswith("a-very") else []
            yield run(f"arrow-{shown}", LIBRARY + slug, plain("") + widths)
        yield run("arrow-paused", LIBRARY + "caddy", plain(""), current="paused")
        yield run("arrow-missing", LIBRARY + "nothing-here", plain(""))
        yield run("arrow-refused", MINE, plain(""), read="refused")
        yield run("arrow-loading", MINE, plain(""), read="loading")
        yield run("arrow-loading-from-card", None, [("size", SIZE), ("click", "home.featured.details"), ("shot", "")], read="loading")
        yield run("discover", None, plain("") + wide("") + [("size", SIZE)] + hovered("", [
            "home.featured.install", "home.featured.add-to-library", "home.featured.details"]))
        yield run("discover-drawn", None, plain(""), featured="valheim")
        for slug, shown in (("minecraft", "running"), ("caddy", "updating"), ("terraria", "outdated"), ("jellyfin", "uninstalling"),
                            ("a-very-long-repository-name-for-one-arrow", "long-name")):
            yield run(f"discover-{shown}", None, plain(""), featured=slug)
        yield run("collection", COLLECTION, plain("") + wide("") + [("size", SIZE)] + hovered("", ["collection.unfollow"]))
        yield run("collection-loading", COLLECTION, plain(""), read="loading")
        yield run("collection-refused", COLLECTION, plain(""), read="refused")
        yield run("downloads", "downloads", plain("") + wide("") + [("size", SIZE)] + hovered("", ["downloads.pause", "downloads.current.banner"]))
        yield run("downloads-paused", "downloads", plain(""), current="paused")
        yield run("downloads-installing", "downloads", plain(""), current="installing")


def until(holds, what):
    limit = time.monotonic() + LONGEST_WAIT
    while not holds():
        if time.monotonic() > limit:
            raise RuntimeError(f"not in time: {what}")
        time.sleep(0.02)


class Desktop:
    def __init__(self):
        read, write = os.pipe()
        self.xvfb = subprocess.Popen(
            ["Xvfb", "-screen", "0", SCREEN, "-nolisten", "tcp", "-noreset", "-displayfd", str(write)],
            pass_fds=[write], stderr=subprocess.DEVNULL)
        os.close(write)
        with open(read) as told:
            self.display = f":{told.readline().strip()}"
        self.env = {"DISPLAY": self.display, "PATH": "/usr/local/bin:/usr/bin:/bin"}
        self.manager = subprocess.Popen(["openbox"], env=self.env, stderr=subprocess.DEVNULL, stdout=subprocess.DEVNULL)
        until(self.is_managed, "the window manager is there")

    def is_managed(self):
        asked = ["xprop", "-root", "_NET_SUPPORTING_WM_CHECK"]
        return "window id" in subprocess.run(asked, env=self.env, capture_output=True, text=True).stdout

    def close(self):
        self.manager.terminate()
        self.xvfb.terminate()


@contextlib.contextmanager
def app(desktop, env, served):
    with tempfile.TemporaryDirectory(prefix="quiver-pictures-") as home:
        whole = desktop.env | env | {
            "HOME": home, "QUIVER_HOME": f"{home}/.quiver", "QUIVER_E2E_PORT": "0", "QUIVER_DEMO_PICTURES": served,
            "TMPDIR": home, "ZED_ALLOW_EMULATED_GPU": "1", "VK_ICD_FILENAMES": "/usr/share/vulkan/icd.d/lvp_icd.json",
            "NO_PROXY": "127.0.0.1"}
        started = subprocess.Popen([APP, "--demo"], env=whole, cwd=home, text=True, stdout=subprocess.PIPE, stderr=open(f"{home}/stderr", "w"))
        try:
            for line in started.stdout:
                found = re.match(r"QUIVER_BRIDGE_PORT=(\d+)", line)
                if found:
                    break
            else:
                raise RuntimeError("the app ended before its bridge listened: " + pathlib.Path(home, "stderr").read_text()[-600:])
            bridge = Bridge(int(found[1]))
            bridge.signal("first-frame")
            yield bridge, window_of(desktop, started)
        finally:
            started.kill()
            started.wait()


def looked_at(desktop, window):
    x, y, width, height = x11.geometry(desktop.display, window)
    return ImageGrab.grab(bbox=(x, y, x + width, y + height), xdisplay=desktop.display).convert("RGB")


def is_still(before, now):
    """The spinners of the sidebar never stand still, so only the page is compared."""
    if before is None or before.size != now.size:
        return False
    page = (BESIDE_THE_SIDEBAR, 0, *now.size)
    return ImageChops.difference(before.crop(page), now.crop(page)).getbbox() is None


def settled(desktop, window):
    """The picture once two looks in a row are the same; what never stands still is taken as it is at the end."""
    before = None
    for _ in range(MOST_LOOKS):
        now = looked_at(desktop, window)
        if is_still(before, now):
            return now
        before = now
        time.sleep(BETWEEN_LOOKS)
    return before


def shoot(desktop, window, bridge, folder, name):
    settled(desktop, window).save(folder / f"{name}.png", optimize=True)
    nodes = bridge.call("ui.tree")["nodes"]
    rows = [json.dumps(node, ensure_ascii=False) for node in sorted(nodes, key=lambda node: (node["y"], node["x"], node["id"]))]
    (folder / f"{name}.json").write_text("[\n" + ",\n".join(rows) + "\n]\n")


def window_of(desktop, process):
    found = subprocess.run(["xdotool", "search", "--onlyvisible", "--pid", str(process.pid)], env=desktop.env, capture_output=True, text=True)
    return max(found.stdout.split(), key=lambda window: x11.geometry(desktop.display, window)[2])


def take(desktop, served, folder, run, wanted):
    _, env, steps = run
    with app(desktop, env, served) as (bridge, window):
        for kind, arg in steps:
            if kind == "size":
                bridge.call("window.resize", {"width": arg[0], "height": arg[1]})
                until(lambda: x11.geometry(desktop.display, window)[2:] == arg, f"the window is {arg}")
            elif kind == "shot" and is_wanted(arg, wanted):
                shoot(desktop, window, bridge, folder, arg)
            elif kind in ("hover", "click"):
                bridge.call(f"ui.{kind}", {"id": arg})
            elif kind == "scroll":
                bridge.call("ui.scroll", {"id": arg[0], "dx": 0, "dy": arg[1]})


def is_wanted(name, wanted):
    return not wanted or any(part in name for part in wanted)


def work(waiting, served, folder, wanted, failed):
    desktop = Desktop()
    try:
        while True:
            try:
                run = waiting.get_nowait()
            except queue.Empty:
                return
            try:
                take(desktop, served, folder, run, wanted)
            except Exception as error:
                failed.append(f"{run[0]}: {error}")
    finally:
        desktop.close()


class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *_):
        pass


def main():
    folder, wanted = pathlib.Path(sys.argv[1]).resolve(), sys.argv[2:]
    folder.mkdir(parents=True, exist_ok=True)
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Quiet, directory=PICTURES))
    threading.Thread(target=server.serve_forever, daemon=True).start()
    served = f"http://127.0.0.1:{server.server_port}"
    waiting, failed = queue.Queue(), []
    for run in runs():
        if any(kind == "shot" and is_wanted(arg, wanted) for kind, arg in run[2]):
            waiting.put(run)
    workers = [threading.Thread(target=work, args=(waiting, served, folder, wanted, failed)) for _ in range(WORKERS)]
    for worker in workers:
        worker.start()
    for worker in workers:
        worker.join()
    if failed:
        sys.exit("\n".join(failed))


if __name__ == "__main__":
    main()
