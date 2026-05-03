"""
YouTube search and MP3 download using yt-dlp.
Progress is reported via the callback passed to download_track.
"""

import yt_dlp
import os
import re


def search_youtube(query: str, max_results: int = 10) -> list[dict]:
    ydl_opts = {
        "quiet": True,
        "no_warnings": True,
        "logtostderr": True,
        "extract_flat": "in_playlist",
        "skip_download": True,
    }

    search_url = f"ytsearch{max_results}:{query}"

    with yt_dlp.YoutubeDL(ydl_opts) as ydl:
        info = ydl.extract_info(search_url, download=False)

    entries = info.get("entries", []) if info else []

    results = []
    for entry in entries:
        if not entry:
            continue

        # Try multiple thumbnail sources
        thumbnail = (
            entry.get("thumbnail") or
            (entry.get("thumbnails") or [{}])[-1].get("url", "") or
            f"https://i.ytimg.com/vi/{entry.get('id', '')}/hqdefault.jpg"
        )

        results.append({
            "id":            entry.get("id", ""),
            "title":         entry.get("title", "Unknown"),
            "channel":       entry.get("channel") or entry.get("uploader") or entry.get("channel_id") or "",
            "duration_secs": entry.get("duration") or 0,
            "view_count":    entry.get("view_count") or 0,
            "thumbnail_url": thumbnail,
            "url":           f"https://www.youtube.com/watch?v={entry.get('id', '')}",
        })

    return results


def download_track(
    video_id: str,
    output_dir: str,
    progress_callback=None,
) -> dict:
    """
    Download a YouTube video as MP3 into output_dir.
    progress_callback(pct: float, status: str) is called during download.
    Returns dict with: file_path, title, artist, duration_secs.
    """
    os.makedirs(output_dir, exist_ok=True)

    # Sanitise filename template
    outtmpl = os.path.join(output_dir, "%(title)s.%(ext)s")

    downloaded_info = {}

    def progress_hook(d):
        if d["status"] == "downloading":
            total   = d.get("total_bytes") or d.get("total_bytes_estimate") or 0
            current = d.get("downloaded_bytes", 0)
            pct = (current / total * 100) if total > 0 else 0
            if progress_callback:
                progress_callback(round(pct, 1), "downloading")
        elif d["status"] == "finished":
            downloaded_info["temp_path"] = d.get("filename", "")
            if progress_callback:
                progress_callback(100.0, "converting")

    ydl_opts = {
        "quiet": True,
        "no_warnings": True,
        "format": "bestaudio/best",
        "outtmpl": outtmpl,
        "progress_hooks": [progress_hook],
        "postprocessors": [{
            "key": "FFmpegExtractAudio",
            "preferredcodec": "mp3",
            "preferredquality": "320",
        }],
        # Write metadata into the MP3 tags
        "writethumbnail": False,
        "embedthumbnail": False,
        "addmetadata": True,
        "postprocessors": [
            {
                "key": "FFmpegExtractAudio",
                "preferredcodec": "mp3",
                "preferredquality": "320",
            },
            {
                "key": "FFmpegMetadata",
                "add_metadata": True,
            },
        ],
    }

    url = f"https://www.youtube.com/watch?v={video_id}"

    with yt_dlp.YoutubeDL(ydl_opts) as ydl:
        info = ydl.extract_info(url, download=True)

    # Resolve final mp3 path
    title    = info.get("title", "Unknown")
    artist   = info.get("channel") or info.get("uploader") or ""
    duration = info.get("duration") or 0

    # yt-dlp replaces extension with mp3 after post-processing
    safe_title = re.sub(r'[\\/*?:"<>|]', "_", title)
    mp3_path   = os.path.join(output_dir, f"{safe_title}.mp3")

    # Fallback: find the most recently created mp3 in output_dir
    if not os.path.exists(mp3_path):
        mp3_files = [
            os.path.join(output_dir, f)
            for f in os.listdir(output_dir)
            if f.endswith(".mp3")
        ]
        if mp3_files:
            mp3_path = max(mp3_files, key=os.path.getctime)

    return {
        "file_path":     mp3_path,
        "title":         title,
        "artist":        artist,
        "duration_secs": duration,
    }