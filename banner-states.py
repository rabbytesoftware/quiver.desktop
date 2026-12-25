#!/usr/bin/env python3
"""Two pictures the demo's own states don't give: banners that never answer and banners that fail.

  QUIVER_ROOT=<checkout> QUIVER_E2E_APP_BINARY=<app> banner-states.py <folder>
"""

import http.server
import importlib.util
import socket
import sys
import threading
from pathlib import Path

spec = importlib.util.spec_from_file_location("look", Path(__file__).with_name("look-lists.py"))
look = importlib.util.module_from_spec(spec)
spec.loader.exec_module(look)

folder = Path(sys.argv[1])
folder.mkdir(parents=True, exist_ok=True)


class Refuses(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_error(404)

    def log_message(self, *_):
        pass


refusing = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Refuses)
threading.Thread(target=refusing.serve_forever, daemon=True).start()
silent = socket.create_server(("127.0.0.1", 0))
display = look.Display()
try:
    for name, port in (("banner-failed", refusing.server_port), ("banner-loading", silent.getsockname()[1])):
        for page in ("home", "library"):
            env = {"QUIVER_DEMO_ROUTE": page, "QUIVER_DEMO_THEME": "light"}
            scene = (f"{page}.light", env, [(name, look.DESIGN, [])])
            look.take(scene, display, f"http://127.0.0.1:{port}", folder)
finally:
    display.close()
