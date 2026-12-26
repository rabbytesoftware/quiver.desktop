#!/usr/bin/env python3
"""Pictures and trees of Settings, the dialogs, the console, an arrow's own window and the toasts.

  QUIVER_BIN=<an app built with --features e2e-bridge> ./capture_settings.py <folder> [part of a name ...]

Writes <folder>/<theme>/<name>.png and .json (the bridge's ui.tree). Needs Xvfb, openbox, xdotool and ImageMagick.
Every launch has a display of its own, and WORKERS of them run at a time."""
import base64
import http.server
import json
import os
import pathlib
import subprocess
import sys
import tempfile
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from queue import Queue

from bridge import Bridge

APP = os.environ["QUIVER_BIN"]
WORKERS = 4
SCREEN = "1960x1240x24"
SIZE = (1384, 844)
WIDTHS = [(800, 600), (1000, 844), (1280, 844), (1920, 1080)]
HOST_PORT = 7421
TRIES = 60
FRAMES = 4
PAINTED_IN = 0.03
TOOLTIP_AFTER = 1
MC = "github.com/rabbyte/minecraft"
LONG = "github.com/rabbyte/a-very-long-repository-name-for-one-arrow"
FACTORIO = "github.com/rabbyte/factorio"
VALHEIM = "github.com/rabbyte/valheim"
LAB = "remote.row.mock-home-lab"


def click(id_):
    return "ui.click", {"id": id_}


def hover(id_):
    return "ui.hover", {"id": id_}


def right_click(id_):
    return "ui.right_click", {"id": id_}


def typed(id_, text):
    return "ui.type", {"id": id_, "text": text}


def key(chord):
    return "ui.key", {"keys": chord}


def scroll(id_, dy):
    return "ui.scroll", {"id": id_, "dx": 0, "dy": dy}


def native(chord):
    return "native", {"keys": chord}


def press(x, y):
    return "press", {"at": (x, y)}


def gone(id_):
    return "wait.node", {"id": id_, "present": False, "timeout_ms": 5000}


def there(id_):
    return "wait.node", {"id": id_, "present": True, "timeout_ms": 5000}


def turn(id_):
    chosen = {"id": id_, "state_contains": "selected", "present": True, "timeout_ms": 5000}
    return [click(id_), ("wait.node", chosen)]


def widths(name):
    return [(f"{name}-{w}", [("window.resize", {"width": w, "height": h})]) for w, h in WIDTHS]


SESSIONS = [
    ({"QUIVER_DEMO_ROUTE": "settings"}, [
        ("general", []),
        ("general-tab-hovered", [hover("settings.tab.engine")]),
        ("general-select-hovered", [hover("settings.language")]),
        ("general-search-typed", [typed("settings.search", "port")]),
        ("general-search-none", [typed("settings.search", "xyz")]),
    ]),
    ({"QUIVER_DEMO_ROUTE": "settings"}, widths("general")),
    ({"QUIVER_DEMO_ROUTE": "settings:appearance"}, [
        ("appearance-manual", [there("settings.theme.manual"), click("settings.theme.manual")]),
        ("appearance-colours", [press(1108, 248), click("theme-add")]),
        ("appearance-chip-hovered", [hover("settings.theme.auto")]),
        ("appearance-auto", [click("settings.theme.auto")]),
    ]),
    ({"QUIVER_DEMO_ROUTE": "settings:appearance"}, widths("appearance")),
    ({"QUIVER_DEMO_ROUTE": "settings:engine"}, [
        ("engine", [there("settings.engine.port-start")]),
        ("engine-field-focused", [click("settings.engine.port-start")]),
        ("engine-switch-hovered", [hover("settings.engine.logs-disk")]),
        ("engine-end", [scroll("settings.engine.port-start.row", 4000)]),
        ("engine-button-hovered", [hover("settings.engine.path.setup")]),
    ]),
    ({"QUIVER_DEMO_ROUTE": "settings:engine"}, widths("engine")),
    ({"QUIVER_DEMO_ROUTE": "settings:engine", "QUIVER_DEMO_CORE": "changed"}, [
        ("engine-changed", [there("settings.engine.port-start.reset")]),
        ("engine-reset-hovered", [hover("settings.engine.port-start.reset")]),
        ("engine-reset-tooltip", [("tooltip", {}), hover("settings.engine.port-start.reset")]),
    ]),
    ({"QUIVER_DEMO_ROUTE": "settings:engine", "QUIVER_DEMO_CORE": "failed"}, [
        ("engine-failed", [there("settings.engine.retry")]),
        ("engine-retry-hovered", [hover("settings.engine.retry")]),
    ]),
    ({"QUIVER_DEMO_ROUTE": "settings:engine", "QUIVER_DEMO_CORE": "waiting"}, [("engine-waiting", [])]),
    ({"QUIVER_DEMO_ROUTE": "settings:engine", "QUIVER_DEMO_CORE": "current"}, [
        ("engine-up-to-date", [there("settings.core.check")]),
    ]),
    ({"QUIVER_DEMO_ROUTE": "settings:engine", "QUIVER_DEMO_CORE": "outdated"}, [
        ("engine-update", [there("settings.core.update")]),
    ]),
    ({"QUIVER_DEMO_ROUTE": "settings", "QUIVER_DEMO_CORE": "outdated"}, [
        ("general-update", [there("settings.about.core.update")]),
    ]),
    ({"QUIVER_DEMO_ROUTE": "settings:developer"}, [
        ("developer", [there("settings.console.open")]),
        ("developer-middle", [scroll("settings.console.open", 600)]),
        ("developer-end", [scroll("settings.console.open", 9000)]),
    ]),
    ({"QUIVER_DEMO_ROUTE": "remote"}, [
        ("remote-off", [there("remote.control")]),
        ("remote-on", [click("remote.control"), there("remote.add")]),
        ("remote-remove-hovered", [hover(f"{LAB}.remove")]),
        ("remote-switch-hovered", [hover(f"{LAB}.switch")]),
        ("remote-adding", [click("remote.add"), there("remote.add.name")]),
        ("remote-adding-typed", [typed("remote.add.name", "Home Lab"), typed("remote.add.url", f"http://127.0.0.1:{HOST_PORT}")]),
        ("remote-adding-continue-hovered", [hover("remote.add.continue")]),
        ("remote-adding-code", [click("remote.add.continue"), there("remote.add.code")]),
        ("remote-adding-code-typed", [click("remote.add.code"), ("ui.type", {"text": "4812"})]),
        ("remote-adding-problem", [click("remote.add.back"), there("remote.add.url"), typed("remote.add.url", " nope"), click("remote.add.continue")]),
        ("remote-renaming", [click("remote.add.cancel"), right_click(LAB), ("menu", {}), native("Down"), native("Down"),
                             native("Return"), there("remote.rename.name")]),
        ("remote-removing", [click("remote.rename.cancel"), click(f"{LAB}.remove")]),
    ]),
    ({"QUIVER_DEMO_ROUTE": "remote"}, [
        ("remote-on-800", [click("remote.control"), there("remote.add"),
                           ("window.resize", {"width": 800, "height": 600})]),
        ("remote-adding-800", [click("remote.add"), there("remote.add.name")]),
    ]),
    ({"QUIVER_DEMO_ROUTE": f"arrow:{MC}:settings"}, [
        ("arrow-settings-general", [there("arrow.settings.general")]),
        ("arrow-settings-row-hovered", [hover("arrow.settings.variables")]),
        ("arrow-settings-close-hovered", [hover("arrow.settings.close")]),
        ("arrow-settings-variables", turn("arrow.settings.variables")),
        ("arrow-settings-variables-changed", [click("arrow.settings.value.motd"), ("ui.type", {"text": " and more"}), there("arrow.settings.apply")]),
        ("arrow-settings-apply-hovered", [hover("arrow.settings.apply")]),
        ("arrow-settings-version", turn("arrow.settings.version")),
        ("arrow-settings-dependencies", turn("arrow.settings.dependencies")),
    ]),
    ({"QUIVER_DEMO_ROUTE": f"arrow:{MC}:variables"}, widths("arrow-settings-variables")),
    ({"QUIVER_DEMO_ROUTE": f"arrow:{FACTORIO}:settings"}, [
        ("arrow-settings-plain", [there("arrow.settings.general")]),
        ("arrow-settings-plain-version", turn("arrow.settings.version")),
    ]),
    ({"QUIVER_DEMO_ROUTE": f"arrow:{LONG}:settings"}, [("arrow-settings-long", [there("arrow.settings.general")])]),
    ({"QUIVER_DEMO_ROUTE": f"arrow:{MC}:inspect"}, [
        ("inspect", [there("arrow.inspect.what-it-does")]),
        ("inspect-tab-hovered", [hover("arrow.inspect.manifest")]),
        ("inspect-manifest", [click("arrow.inspect.manifest")]),
    ]),
    ({"QUIVER_DEMO_ROUTE": f"arrow:{VALHEIM}:settings"}, [
        ("arrow-settings-version-pickers", [*turn("arrow.settings.version"), there("arrow.settings.version.channel")]),
        ("arrow-settings-version-picked", [click("arrow.settings.version.channel"), ("menu", {}), native("Down"), native("Down"),
                                           native("Return"), there("arrow.settings.apply")]),
        ("arrow-settings-version-picked-800", [("window.resize", {"width": 800, "height": 600})]),
    ]),
    ({"QUIVER_DEMO_ROUTE": f"arrow:{LONG}:settings"}, [
        ("arrow-settings-long-general", [there("arrow.settings.general")]),
        ("arrow-settings-long-version", turn("arrow.settings.version")),
        ("arrow-settings-long-dependencies", turn("arrow.settings.dependencies")),
        ("arrow-settings-long-dependencies-800", [("window.resize", {"width": 800, "height": 600})]),
        ("arrow-settings-long-version-800", turn("arrow.settings.version")),
        ("arrow-settings-long-general-800", turn("arrow.settings.general")),
    ]),
    ({"QUIVER_DEMO_ROUTE": f"arrow:{LONG}:variables"}, [("arrow-settings-long-variables", [there("arrow.settings.value.release_channel")])] + widths("arrow-settings-long-variables")),
    ({"QUIVER_DEMO_ROUTE": f"arrow:{LONG}:inspect"}, [("inspect-long", [there("arrow.inspect.what-it-does")])]),
    ({"QUIVER_DEMO_ROUTE": f"arrow:{MC}:inspect"}, widths("inspect")),
    ({"QUIVER_DEMO_ROUTE": f"arrow:{MC}", "QUIVER_DEMO_OPEN": f"consent:{MC}"}, [
        ("consent", [there("consent.confirm")]),
        ("consent-confirm-hovered", [hover("consent.confirm")]),
    ]),
    ({"QUIVER_DEMO_ROUTE": f"arrow:{MC}", "QUIVER_DEMO_OPEN": f"removal:{MC}"}, [
        ("removal", [there("removal.confirm")]),
        ("removal-confirm-hovered", [hover("removal.confirm")]),
    ]),
    ({"QUIVER_DEMO_CONSOLE": "1"}, [
        ("console", [there("console.input")]),
        ("console-line-hovered", [hover("console.line.5")]),
        ("console-line-open", [click("console.line.7")]),
        ("console-focused", [click("console.input")]),
    ]),
    ({"QUIVER_DEMO_CONSOLE": "1"}, widths("console")),
    ({"QUIVER_DEMO_OPEN": "toast-failed"}, [("toast-failed", [there("remote.toast")])]),
    ({"QUIVER_DEMO_OPEN": "toast"}, [("toast", [there("remote.toast")])]),
    ({"QUIVER_DEMO_OPEN": "toast-pinned"}, [
        ("toast-pinned", [there("remote.toast")]),
        ("toast-close-hovered", [hover("remote.toast.close")]),
    ]),
    ({"QUIVER_DEMO_OPEN": f"window:{MC}"}, [
        ("own-window", [there(f"arrow-window.{MC}")]),
        ("own-window-stop-hovered", [hover(f"arrow-window.{MC}.stop")]),
    ]),
]


class StandInHost(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        body = b'{"success": true, "data": {"status": "ok"}}'
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *_):
        pass


class Desktop:
    def __init__(self):
        self.folder = tempfile.TemporaryDirectory(prefix="quiver-pictures-")
        self.home = self.folder.name
        gtk = pathlib.Path(self.home, ".config/gtk-3.0")
        gtk.mkdir(parents=True)
        (gtk / "settings.ini").write_text("[Settings]\ngtk-enable-animations=0\n")
        quiet = {"stdout": subprocess.DEVNULL, "stderr": subprocess.DEVNULL}
        ready, says = os.pipe()
        self.server = subprocess.Popen(
            ["Xvfb", "-screen", "0", SCREEN, "-noreset", "-displayfd", str(says)], pass_fds=[says], **quiet)
        os.close(says)
        with open(ready) as told:
            number = told.readline().strip()
        self.env = {k: v for k, v in os.environ.items() if k != "WAYLAND_DISPLAY"} | {
            "DISPLAY": f":{number}", "HOME": self.home, "XDG_CONFIG_HOME": f"{self.home}/.config",
            "ZED_ALLOW_EMULATED_GPU": "1", "VK_ICD_FILENAMES": "/usr/share/vulkan/icd.d/lvp_icd.json",
            "QUIVER_E2E_PORT": "0",
        }
        self.manager = subprocess.Popen(["openbox"], env=self.env, **quiet)

    def run(self, *command):
        return subprocess.run(command, env=self.env, capture_output=True, check=True).stdout

    def close(self):
        for process in (self.manager, self.server):
            process.terminate()
            process.wait()
        self.folder.cleanup()


class Picture:
    def __init__(self, desktop, bridge):
        self.desktop, self.bridge = desktop, bridge

    def act(self, method, params):
        if method == "press":
            window = self.desktop.run("xdotool", "search", "--onlyvisible", "--name", "^Quiver$").split()[0].decode()
            x, y = map(str, params["at"])
            self.desktop.run("xdotool", "mousemove", "--window", window, x, y, "click", "1")
            return
        if method == "tooltip":
            time.sleep(TOOLTIP_AFTER)
            return
        if method == "menu":
            self.until_the_menu_is_open()
            return
        if method == "native":
            self.desktop.run("xdotool", "key", params["keys"])
            return
        self.bridge.call(method, params)

    def until_the_menu_is_open(self):
        for _ in range(TRIES):
            state = self.bridge.call("wait.state", {"after": 0, "timeout_ms": 5000})["state"]
            if state["nativeMenu"]["open"]:
                return
            time.sleep(PAINTED_IN)
        raise RuntimeError(f"no menu opened: {state['nativeMenu']}")

    def taken(self, name):
        if name.startswith("own-window"):
            window = self.desktop.run("xdotool", "search", "--onlyvisible", "--name", "^Minecraft Server$").split()[0]
            self.desktop.run("xdotool", "windowactivate", "--sync", window.decode())
            return self.desktop.run("import", "-window", window.decode(), "png:-")
        if name == "remote-removing":
            return self.desktop.run("import", "-window", "root", "-crop", f"{SIZE[0]}x{SIZE[1]}+0+0", "+repage", "png:-")
        return base64.b64decode(self.bridge.call("window.screenshot")["png_base64"])

    def tree_at_rest(self):
        """Every frame since the last act is painted, and FRAMES of them in a row have the same tree."""
        before, since = None, 0
        for _ in range(TRIES):
            tree = self.bridge.call("ui.tree")
            if tree["nodes"] != before:
                before, since = tree["nodes"], tree["frame"]
            if tree["frame"] >= since + FRAMES:
                break
            time.sleep(PAINTED_IN)
        return before

    def save(self, folder, name, is_hovered):
        if not is_hovered:
            self.tree_at_rest()
            self.desktop.run("xdotool", "mousemove", "1959", "1239")
        tree = self.tree_at_rest()
        (folder / f"{name}.png").write_bytes(self.taken(name))
        (folder / f"{name}.json").write_text(json.dumps(tree, indent=1))


def photographed(session, theme, wanted, out, desktops):
    env, shots = session
    if not any(part in name for name, _ in shots for part in wanted):
        return []
    desktop, problems = desktops.get(), []
    app = subprocess.Popen([APP, "--demo"], env=desktop.env | env | {"QUIVER_DEMO_THEME": theme, "QUIVER_DEMO_STRIP": "none"}, text=True,
                           stdout=subprocess.PIPE, stderr=open(f"{desktop.home}/app.log", "w"), start_new_session=True)
    try:
        port = next(line for line in app.stdout if line.startswith("QUIVER_BRIDGE_PORT="))
        bridge = Bridge(int(port.split("=")[1]))
        bridge.signal("first-frame")
        bridge.call("window.resize", {"width": SIZE[0], "height": SIZE[1]})
        picture = Picture(desktop, bridge)
        for name, actions in shots:
            try:
                for action in actions:
                    picture.act(*action)
            except Exception as error:
                problems.append(f"{theme}/{name}: {error}")
            if any(part in name for part in wanted):
                picture.save(out / theme, name, bool(actions) and actions[-1][0] == "ui.hover")
    except Exception as error:
        problems.append(f"{theme}/{shots[0][0]}: {error}")
    finally:
        app.kill()
        app.wait()
        desktops.put(desktop)
    return problems


def main():
    out, wanted = pathlib.Path(sys.argv[1]), sys.argv[2:] or [""]
    host = http.server.ThreadingHTTPServer(("127.0.0.1", HOST_PORT), StandInHost)
    threading.Thread(target=host.serve_forever, daemon=True).start()
    desktops = Queue()
    made = [Desktop() for _ in range(WORKERS)]
    for desktop in made:
        desktops.put(desktop)
    themes = os.environ.get("THEMES", "auto-light auto-dark").split()
    jobs = [(session, theme) for theme in themes for session in SESSIONS]
    for theme in themes:
        (out / theme).mkdir(parents=True, exist_ok=True)
    with ThreadPoolExecutor(WORKERS) as pool:
        done = pool.map(lambda job: photographed(*job, wanted, out, desktops), jobs)
        problems = [problem for told in done for problem in told]
    for desktop in made:
        desktop.close()
    print("\n".join(problems) or "every picture was taken")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
