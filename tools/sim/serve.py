"""Serve the eink-qemu web page locally, with the firmware built here.

The page comes from its public site and is cached, so later runs work offline.
Same origin for page and firmware, plus isolation headers, keeps every browser happy.
"""

import argparse
import gzip
import json
import shutil
import sys
import urllib.error
import urllib.parse
import urllib.request
import webbrowser
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from threading import Lock

SITE = "https://serialx.github.io/eink-qemu/"
FIRMWARE = "paperside.bin"
locks: dict[Path, Lock] = {}
locks_guard = Lock()


def fetch(name: str, cache: Path) -> Path | None:
    """Return the cached copy of a site file, refreshed when the site has a newer one."""
    path = (cache / name).resolve()
    if not path.is_relative_to(cache):
        return None
    with locks_guard:
        lock = locks.setdefault(path, Lock())
    with lock:
        meta = path.with_name(path.name + ".meta")
        request = urllib.request.Request(SITE + urllib.parse.quote(name), headers={"Accept-Encoding": "gzip"})
        if path.is_file() and meta.is_file():
            request.add_header("If-None-Match", json.loads(meta.read_text())["etag"])
        try:
            with urllib.request.urlopen(request, timeout=30) as response:
                path.parent.mkdir(parents=True, exist_ok=True)
                zipped = response.headers.get("Content-Encoding") == "gzip"
                part = path.with_name(path.name + ".part")
                with part.open("wb") as out:
                    shutil.copyfileobj(gzip.open(response) if zipped else response, out)
                part.replace(path)
                meta.write_text(json.dumps({"etag": response.headers.get("ETag", "")}))
        except urllib.error.HTTPError as error:
            if error.code != 304:
                return None
        except OSError:
            pass  # Offline: use the cached copy, if any.
        return path if path.is_file() else None


class Handler(SimpleHTTPRequestHandler):
    firmware: Path
    cache: Path

    def translate_path(self, path: str) -> str:
        name = urllib.parse.unquote(urllib.parse.urlsplit(path).path).lstrip("/") or "index.html"
        found = self.firmware if name == FIRMWARE else fetch(name, self.cache)
        return str(found or self.cache / ".missing")

    def end_headers(self) -> None:
        self.send_header("Cross-Origin-Opener-Policy", "same-origin")
        self.send_header("Cross-Origin-Embedder-Policy", "require-corp")
        self.send_header("Cross-Origin-Resource-Policy", "same-origin")
        self.send_header("Cache-Control", "no-cache")
        super().end_headers()

    def guess_type(self, path) -> str:
        known = {".js": "text/javascript", ".mjs": "text/javascript", ".wasm": "application/wasm"}
        return known.get(Path(path).suffix) or super().guess_type(path)

    def log_message(self, *args) -> None:
        pass


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("firmware", type=Path)
    parser.add_argument("cache", type=Path)
    parser.add_argument("--port", type=int, default=8137)
    parser.add_argument("--no-open", action="store_true")
    args = parser.parse_args()

    Handler.firmware = args.firmware.resolve(strict=True)
    args.cache.mkdir(parents=True, exist_ok=True)
    Handler.cache = args.cache.resolve()
    try:
        server = ThreadingHTTPServer(("127.0.0.1", args.port), Handler)
    except OSError as error:
        sys.exit(f"Cannot use port {args.port}: {error.strerror}. Try --port.")
    url = f"http://localhost:{args.port}/?device=picco&flash={FIRMWARE}"
    print(f"Emulator: {url}\nPress Ctrl+C to stop.", flush=True)
    if not args.no_open:
        webbrowser.open(url)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass


if __name__ == "__main__":
    main()
