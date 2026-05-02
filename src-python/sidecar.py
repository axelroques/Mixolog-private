#!/usr/bin/env python3
"""
Mixolog audio analysis sidecar.
Communicates with Tauri via stdin/stdout using newline-delimited JSON.
Each request: {"id": str, "cmd": str, "args": {...}}
Each response: {"id": str, "ok": bool, "data": any} or {"id": str, "ok": false, "error": str}
"""

import sys
import json
import traceback


def send(response: dict):
    sys.stdout.write(json.dumps(response) + "\n")
    sys.stdout.flush()


def handle(request: dict) -> dict:
    cmd = request.get("cmd")
    args = request.get("args", {})

    if cmd == "ping":
        return {"pong": True}

    if cmd == "analyse":
        from analyser import analyse_file
        return analyse_file(args["path"], args.get("waveform_samples", 1000))

    if cmd == "analyse_batch":
        from analyser import analyse_file
        results = []
        for path in args["paths"]:
            try:
                result = analyse_file(path, args.get("waveform_samples", 1000))
                results.append({"path": path, "ok": True, "data": result})
            except Exception as e:
                results.append({"path": path, "ok": False, "error": str(e)})
        return {"results": results}

    raise ValueError(f"Unknown command: {cmd}")


def main():
    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        try:
            request = json.loads(line)
            req_id = request.get("id", "unknown")
            data = handle(request)
            send({"id": req_id, "ok": True, "data": data})
        except Exception as e:
            req_id = request.get("id", "unknown") if "request" in dir() else "unknown"
            send({"id": req_id, "ok": False, "error": str(e), "trace": traceback.format_exc()})


if __name__ == "__main__":
    main()