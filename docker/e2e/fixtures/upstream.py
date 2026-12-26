#!/usr/bin/env python3

import hashlib
import http.server
import json
import os
import ssl
import subprocess
import sys
import threading
import time
import urllib.parse
from pathlib import Path

from held_asset import send_asset
from refs_at import refs_at

STATE = Path(os.environ.get("UPSTREAM_STATE", "/workspace/run/upstream"))
LOG_PATH = Path(os.environ.get("UPSTREAM_LOG", "/workspace/results/upstream.log"))
CERT = os.environ.get("UPSTREAM_CERT", "/workspace/run/tls/server.pem")
KEY = os.environ.get("UPSTREAM_KEY", "/workspace/run/tls/server.key")
PORT = int(os.environ.get("UPSTREAM_PORT", "443"))
READY_FD = os.environ.get("UPSTREAM_READY_FD")

_log_lock = threading.Lock()


def log_event(**fields):
    fields["ts"] = time.time()
    line = json.dumps(fields, sort_keys=True)
    with _log_lock:
        LOG_PATH.parent.mkdir(parents=True, exist_ok=True)
        with LOG_PATH.open("a") as handle:
            handle.write(line + "\n")


def latest_tag(user, repo):
    marker = STATE / "releases" / user / repo / "LATEST"
    if not marker.is_file():
        return None
    return marker.read_text().strip() or None


def asset_path(user, repo, tag, asset):
    return STATE / "releases" / user / repo / tag / asset


def sha256_of(path):
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b""):
            digest.update(chunk)
    return digest.hexdigest()


def raw_file(user, repo, ref, rest):
    names = [ref, *refs_at(STATE / "git" / user / f"{repo}.git", ref)]
    places = [STATE.joinpath("raw", user, repo, name, *rest) for name in names]
    return next((place for place in places if place.is_file()), places[0])


class Handler(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    server_version = "quiver-e2e-upstream/1.0"


    def log_message(self, fmt, *args):  # noqa: A003
        pass

    def vhost(self):
        return (self.headers.get("Host") or "").split(":")[0].lower()

    def send_bytes(self, status, body, content_type="application/octet-stream", extra=None):
        self.send_response(status)
        self.send_header("Content-Type", content_type)
        self.send_header("Content-Length", str(len(body)))
        for key, value in (extra or {}).items():
            self.send_header(key, value)
        self.end_headers()
        if self.command != "HEAD":
            self.wfile.write(body)

    def send_redirect(self, location):
        self.send_response(302)
        self.send_header("Location", location)
        self.send_header("Content-Length", "0")
        self.end_headers()

    def send_text(self, status, text):
        self.send_bytes(status, text.encode(), "text/plain; charset=utf-8")

    def send_file(self, path, content_type="application/octet-stream"):
        if not path.is_file():
            self.send_text(404, f"not found: {path}")
            return False
        self.send_bytes(200, path.read_bytes(), content_type)
        return True


    def do_GET(self):  # noqa: N802
        self.route("GET")

    def do_HEAD(self):  # noqa: N802
        self.route("GET")

    def do_POST(self):  # noqa: N802
        self.route("POST")

    def route(self, method):
        parsed = urllib.parse.urlparse(self.path)
        host = self.vhost()
        log_event(event="request", method=method, host=host, path=self.path,
                  range=self.headers.get("Range"))
        try:
            if host == "raw.githubusercontent.com":
                self.route_raw(parsed)
            elif host == "api.github.com":
                self.route_api(parsed)
            elif host == "github.com":
                self.route_github(method, parsed)
            else:
                self.send_text(404, f"no vhost for {host}")
        except BrokenPipeError:
            pass
        except (ssl.SSLEOFError, ssl.SSLZeroReturnError, ConnectionResetError) as exc:
            log_event(event="client.disconnected", host=host, path=self.path, detail=repr(exc))
        except Exception as exc:  # noqa: BLE001
            log_event(event="error", host=host, path=self.path, error=repr(exc))
            try:
                self.send_text(500, f"upstream fixture error: {exc}")
            except Exception:  # noqa: BLE001
                pass

    def route_raw(self, parsed):
        parts = [p for p in parsed.path.split("/") if p]
        if len(parts) < 4:
            self.send_text(404, "raw path needs /user/repo/ref/file")
            return
        user, repo, ref, rest = parts[0], parts[1], parts[2], parts[3:]
        if self.send_file(raw_file(user, repo, ref, rest), "text/plain; charset=utf-8"):
            log_event(event="raw.served", user=user, repo=repo, ref=ref, file="/".join(rest))

    def route_search(self, parsed):
        asked = urllib.parse.parse_qs(parsed.query).get("q", [""])[0].split()
        topics = [word.removeprefix("topic:") for word in asked if word.startswith("topic:")]
        words = [word.lower() for word in asked if not word.startswith("topic:")]
        listed = STATE / "topics" / "".join(topics)
        if len(topics) != 1 or not listed.is_file():
            self.send_text(404, "no repository has this topic")
            return
        repositories = [name for name in listed.read_text().split() if all(word in name for word in words)]
        items = [
            {
                "full_name": f"rabbytesoftware/{name}",
                "name": name,
                "description": name.replace("-", " "),
                "stargazers_count": 1,
                "default_branch": "develop",
            }
            for name in repositories
        ]
        body = json.dumps({"total_count": len(items), "items": items}).encode()
        self.send_bytes(200, body, "application/json")

    def route_api(self, parsed):
        parts = [p for p in parsed.path.split("/") if p]
        if parts == ["search", "repositories"]:
            self.route_search(parsed)
            return
        if len(parts) < 5 or parts[0] != "repos" or parts[3] != "releases":
            self.send_text(404, "unsupported api path")
            return
        user, repo = parts[1], parts[2]
        if parts[4] == "latest":
            tag = latest_tag(user, repo)
        elif parts[4] == "tags" and len(parts) >= 6:
            tag = parts[5]
        else:
            tag = None
        if tag is None:
            self.send_bytes(404, b'{"message":"Not Found"}', "application/json")
            return
        directory = STATE / "releases" / user / repo / tag
        assets = []
        undigested = (directory / ".nodigest").exists()
        if directory.is_dir():
            for item in sorted(directory.iterdir()):
                if not item.is_file() or item.name.startswith("."):
                    continue
                entry = {
                    "name": item.name,
                    "uploader": {"login": "github-actions[bot]", "type": "Bot"},
                    "size": item.stat().st_size,
                    "digest": "sha256:" + sha256_of(item),
                    "browser_download_url":
                        f"https://github.com/{user}/{repo}/releases/download/{tag}/{item.name}",
                }
                if undigested:
                    del entry["digest"]
                assets.append(entry)
        body = json.dumps(
            {"tag_name": tag, "name": tag, "assets": assets}, indent=2
        ).encode()
        self.send_bytes(200, body, "application/json")

    def expanded_assets(self, user, repo, tag):
        directory = STATE / "releases" / user / repo / tag
        undigested = (directory / ".nodigest").exists()
        items = []
        if directory.is_dir():
            for item in sorted(directory.iterdir()):
                if not item.is_file() or item.name.startswith("."):
                    continue
                digest = "" if undigested else (
                    '<span class="Truncate-text">sha256:' + sha256_of(item) + "</span>")
                items.append(
                    '<li class="Box-row"><a href="/%s/%s/releases/download/%s/%s" rel="nofollow">'
                    '<span class="text-bold">%s</span></a>%s</li>'
                    % (user, repo, tag, item.name, item.name, digest)
                )
        return '<div class="Box"><ul data-view-component="true">' + "".join(items) + "</ul></div>"

    def route_github(self, method, parsed):
        parts = [p for p in parsed.path.split("/") if p]
        if len(parts) < 3:
            self.send_text(404, "unsupported github path")
            return
        user, repo, tail = parts[0], parts[1], parts[2:]

        if tail[0] == "releases":
            self.route_releases(user, repo, tail[1:])
            return
        if tail == ["info", "refs"] or tail == ["git-upload-pack"]:
            self.route_git(method, parsed, user, repo, tail)
            return
        self.send_text(404, "unsupported github path")

    def route_releases(self, user, repo, tail):
        if tail == ["latest"]:
            tag = latest_tag(user, repo)
            if tag is None:
                self.send_text(404, "no releases")
                return
            location = f"https://github.com/{user}/{repo}/releases/tag/{tag}"
            log_event(event="releases.latest", user=user, repo=repo, tag=tag)
            self.send_redirect(location)
            return

        if len(tail) == 2 and tail[0] == "expanded_assets":
            self.send_bytes(200, self.expanded_assets(user, repo, tail[1]).encode(),
                            "text/html; charset=utf-8")
            log_event(event="assets.listed", user=user, repo=repo, tag=tail[1])
            return

        if len(tail) == 2 and tail[0] == "tag":
            self.send_text(200, f"release {tail[1]}")
            return

        if len(tail) == 3 and tail[0] == "latest" and tail[1] == "download":
            tag = latest_tag(user, repo)
            if tag is None:
                self.send_text(404, "no releases")
                return
            self.send_redirect(
                f"https://github.com/{user}/{repo}/releases/download/{tag}/{tail[2]}"
            )
            return

        if len(tail) == 3 and tail[0] == "download":
            tag, asset = tail[1], tail[2]
            path = asset_path(user, repo, tag, asset)
            if send_asset(self, path):
                log_event(
                    event="asset.served", user=user, repo=repo, tag=tag,
                    asset=asset, bytes=path.stat().st_size,
                )
            return

        self.send_text(404, "unsupported releases path")


    def route_git(self, method, parsed, user, repo, tail):
        repo_dir = STATE / "git" / user / f"{repo}.git"
        if not repo_dir.is_dir():
            self.send_text(404, f"no such repository: {user}/{repo}")
            return

        env = dict(os.environ)
        env.update({
            "GIT_PROJECT_ROOT": str(repo_dir.parent),
            "GIT_HTTP_EXPORT_ALL": "1",
            "PATH_INFO": "/" + f"{repo}.git/" + "/".join(tail),
            "QUERY_STRING": parsed.query,
            "REQUEST_METHOD": method,
            "REMOTE_ADDR": self.client_address[0],
            "CONTENT_TYPE": self.headers.get("Content-Type", ""),
            "HTTP_CONTENT_ENCODING": self.headers.get("Content-Encoding", ""),
            "SERVER_PROTOCOL": "HTTP/1.1",
            "GIT_HTTP_MAX_REQUEST_BUFFER": "100M",
        })
        length = self.headers.get("Content-Length")
        body = b""
        if length:
            env["CONTENT_LENGTH"] = length
            body = self.rfile.read(int(length))

        proc = subprocess.run(
            ["git", "http-backend"],
            input=body,
            capture_output=True,
            env=env,
            check=False,
        )
        if proc.returncode != 0:
            log_event(event="git.error", user=user, repo=repo,
                      stderr=proc.stderr.decode(errors="replace")[:2000])
            self.send_text(500, "git http-backend failed")
            return

        head, _, payload = proc.stdout.partition(b"\r\n\r\n")
        status = 200
        headers = {}
        for raw in head.split(b"\r\n"):
            if not raw:
                continue
            key, _, value = raw.decode("latin-1").partition(":")
            value = value.strip()
            if key.lower() == "status":
                status = int(value.split()[0])
            else:
                headers[key] = value
        content_type = headers.pop("Content-Type", "application/octet-stream")
        log_event(event="git.served", user=user, repo=repo, path="/".join(tail), status=status)
        self.send_bytes(status, payload, content_type, headers)


class ThreadingHTTPSServer(http.server.ThreadingHTTPServer):
    daemon_threads = True
    allow_reuse_address = True


def main():
    LOG_PATH.parent.mkdir(parents=True, exist_ok=True)
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    context.load_cert_chain(certfile=CERT, keyfile=KEY)

    server = ThreadingHTTPSServer(("0.0.0.0", PORT), Handler)
    server.socket = context.wrap_socket(server.socket, server_side=True)
    log_event(event="started", port=PORT, state=str(STATE))
    print(f"[upstream] listening on :{PORT} (state={STATE})", flush=True)
    if READY_FD:
        os.write(int(READY_FD), b"ready\n")
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass


if __name__ == "__main__":
    sys.exit(main())
