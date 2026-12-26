"""Serves a plausible /state payload so the wallpaper host can be tested without the daemon."""

import json
import sys
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

START = time.monotonic()


class Handler(BaseHTTPRequestHandler):
    def do_GET(self):  # noqa: N802 - http.server API
        if self.path == "/health":
            self._send(200, "text/plain", b"ok")
            return
        if self.path != "/state":
            self._send(404, "text/plain", b"not found")
            return
        elapsed = time.monotonic() - START
        energy = min(1.0, elapsed / 0.8)
        state = {
            "time": elapsed,
            "rate_hz": 30,
            "scene": "fixture",
            "bpm": None,
            "channels": {
                "energy": energy,
                "reach": 0.0,
                "phase": elapsed * 0.4,
                "spread": 0.0,
                "tint": 0.0,
                "glow": 0.0,
            },
        }
        self._send(200, "application/json", json.dumps(state).encode())

    def _send(self, code, content_type, body):
        self.send_response(code)
        self.send_header("Content-Type", content_type)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *args):  # keep the test output clean
        pass


def main() -> int:
    port_file = sys.argv[1]
    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    with open(port_file, "w", encoding="utf-8") as handle:
        handle.write(str(server.server_address[1]))
    server.serve_forever()
    return 0


if __name__ == "__main__":
    sys.exit(main())
