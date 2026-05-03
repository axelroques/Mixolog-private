#!/usr/bin/env python3
"""
Mixolog audio sidecar.
Communicates with Tauri via stdin/stdout using newline-delimited JSON.

Request:  {"id": str, "cmd": str, "args": {...}}
Response: {"id": str, "ok": bool, "data": any}
Progress: {"id": str, "progress": true, "pct": float, "status": str}
Error:    {"id": str, "ok": false, "error": str}
"""

import traceback
import json
import sys

# Redirect stdout to stderr immediately so any library noise
# (essentia, yt-dlp warnings) doesn't corrupt our JSON protocol.
# We'll write JSON ourselves via _stdout.
_stdout = sys.stdout
sys.stdout = sys.stderr


def send(obj: dict):
    _stdout.write(json.dumps(obj) + "\n")
    _stdout.flush()
 
 
def handle(req_id: str, cmd: str, args: dict):

    if cmd == "ping":
        return {"pong": True}

    if cmd == "analyse":
        from analyser import analyse_file
        result = analyse_file(args["path"], args.get("waveform_samples", 10000))
        send({"id": req_id, "ok": True, "data": result})
        return
 
    if cmd == "analyse_batch":
        from analyser import analyse_file
        results = []
        for path in args["paths"]:
            try:
                data = analyse_file(path, args.get("waveform_samples", 10000))
                results.append({"path": path, "ok": True, "data": data})
            except Exception as e:
                results.append({"path": path, "ok": False, "error": str(e)})
        send({"id": req_id, "ok": True, "data": {"results": results}})
        return

    if cmd == "search":
        from downloader import search_youtube
        results = search_youtube(args["query"], args.get("max_results", 10))
        send({"id": req_id, "ok": True, "data": {"results": results}})
        return
 
    if cmd == "download":
        from downloader import download_track
 
        def on_progress(pct: float, status: str):
            send({"id": req_id, "progress": True, "pct": pct, "status": status})
 
        result = download_track(
            video_id=args["video_id"],
            output_dir=args["output_dir"],
            progress_callback=on_progress,
        )
        send({"id": req_id, "ok": True, "data": result})
        return
 
    send({"id": req_id, "ok": False, "error": f"Unknown command: {cmd}"})


def main():
    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        req_id = "unknown"
        try:
            req    = json.loads(line)
            req_id = req.get("id", "unknown")
            handle(req_id, req.get("cmd", ""), req.get("args", {}))
        except Exception as e:
            send({
                "id":    req_id,
                "ok":    False,
                "error": str(e),
                "trace": traceback.format_exc(),
            })


if __name__ == "__main__":
    main()