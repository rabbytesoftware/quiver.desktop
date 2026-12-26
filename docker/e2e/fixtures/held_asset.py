import hashlib
import os

PART = "bytes="
CHUNK = 1 << 16


def gate_of(path):
    return path.with_name(f".{path.name}.gate")


def wait_at(gate):
    if gate.exists():
        gate.with_suffix(".reached").touch()
    try:
        os.close(os.open(gate, os.O_RDONLY))
    except FileNotFoundError:
        return


def mark_of(path):
    with path.open("rb") as handle:
        return '"%s"' % hashlib.file_digest(handle, "sha256").hexdigest()


def asked_part(headers, size, mark):
    asked = headers.get("Range") or ""
    if not asked.startswith(PART) or headers.get("If-Range", mark) != mark:
        return 0, size
    first, _, last = asked.removeprefix(PART).partition("-")
    end = int(last) + 1 if last else size
    return int(first), min(end, size)


def copy(source, target, count):
    while count > 0:
        chunk = source.read(min(CHUNK, count))
        target.write(chunk)
        count -= len(chunk)


def send_asset(handler, path):
    if not path.is_file():
        handler.send_text(404, f"not found: {path}")
        return False
    size, mark = path.stat().st_size, mark_of(path)
    start, end = asked_part(handler.headers, size, mark)
    if start >= size > 0:
        refused = {"Content-Range": f"bytes */{size}", "ETag": mark}
        handler.send_bytes(416, b"", extra=refused)
        return False
    is_whole = (start, end) == (0, size)
    handler.send_response(200 if is_whole else 206)
    handler.send_header("Content-Type", "application/octet-stream")
    handler.send_header("Content-Length", str(end - start))
    handler.send_header("Accept-Ranges", "bytes")
    handler.send_header("ETag", mark)
    if not is_whole:
        handler.send_header("Content-Range", f"bytes {start}-{end - 1}/{size}")
    handler.end_headers()
    if handler.command == "HEAD":
        return True
    write_held(handler.wfile, path, start, end)
    return True


def write_held(target, path, start, end):
    half = path.stat().st_size // 2
    with path.open("rb") as source:
        source.seek(start)
        copy(source, target, min(half, end) - start)
        if end <= half:
            return
        target.flush()
        wait_at(gate_of(path))
        copy(source, target, end - source.tell())
