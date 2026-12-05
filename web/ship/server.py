#!/usr/bin/env python3
"""Aetherplant Local Studio + Real-Time Browser Telemetry & Error Collector (port 4190)."""
import json
import mimetypes
import os
import time
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import parse_qs, urlparse

ROOT = Path(__file__).resolve().parent
TELEMETRY_FILE = ROOT / "telemetry.jsonl"

mimetypes.add_type("application/wasm", ".wasm")
mimetypes.add_type("application/javascript", ".js")


class AetherHandler(SimpleHTTPRequestHandler):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=str(ROOT), **kwargs)

    def end_headers(self):
        self.send_header("Cache-Control", "no-store, must-revalidate")
        self.send_header("Access-Control-Allow-Origin", "*")
        super().end_headers()

    def log_message(self, fmt, *args):
        # Keep stdout quiet except for errors or telemetry writes
        if args and str(args[0]).startswith("POST /api/telemetry"):
            return
        super().log_message(fmt, *args)

    def do_OPTIONS(self):
        self.send_response(204)
        self.send_header("Access-Control-Allow-Methods", "GET, POST, OPTIONS")
        self.send_header("Access-Control-Allow-Headers", "Content-Type")
        self.end_headers()

    def do_GET(self):
        parsed = urlparse(self.path)
        if parsed.path == "/api/telemetry":
            qs = parse_qs(parsed.query)
            limit = min(500, max(1, int(qs.get("limit", ["80"])[0])))
            events = []
            if TELEMETRY_FILE.exists():
                lines = TELEMETRY_FILE.read_text(errors="replace").splitlines()
                for ln in lines[-limit:]:
                    try:
                        events.append(json.loads(ln))
                    except Exception:
                        pass
            body = json.dumps({"count": len(events), "events": events}).encode("utf-8")
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
            return
        super().do_GET()

    def do_POST(self):
        parsed = urlparse(self.path)
        if parsed.path == "/api/telemetry":
            length = int(self.headers.get("Content-Length", "0"))
            raw = self.rfile.read(min(length, 262144))
            try:
                payload = json.loads(raw.decode("utf-8"))
            except Exception as exc:
                payload = {"kind": "parse_error", "raw": raw[:512].decode("utf-8", errors="replace"), "err": str(exc)}
            items = payload if isinstance(payload, list) else [payload]
            now = time.strftime("%Y-%m-%dT%H:%M:%S%z")
            with TELEMETRY_FILE.open("a", encoding="utf-8") as fh:
                for it in items:
                    if not isinstance(it, dict):
                        it = {"value": it}
                    it.setdefault("ts", now)
                    fh.write(json.dumps(it, separators=(",", ":")) + "\n")
            resp = b'{"ok":true}'
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(resp)))
            self.end_headers()
            self.wfile.write(resp)
            return

        if parsed.path == "/api/telemetry/clear":
            TELEMETRY_FILE.write_text("", encoding="utf-8")
            resp = b'{"ok":true}'
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(resp)))
            self.end_headers()
            self.wfile.write(resp)
            return

        self.send_error(404, "Not found")


if __name__ == "__main__":
    port = int(os.environ.get("PORT", "4190"))
    srv = ThreadingHTTPServer(("127.0.0.1", port), AetherHandler)
    print(f"Aetherplant studio + telemetry server listening on http://127.0.0.1:{port} (log: {TELEMETRY_FILE})", flush=True)
    srv.serve_forever()
