#!/usr/bin/env python3
"""Static site exporter for portfolio-api (zero-database GitHub Pages build)."""

from __future__ import annotations

import argparse
import json
import re
import shutil
import urllib.request
from pathlib import Path


def normalize_base_path(raw: str) -> str:
    cleaned = raw.strip()
    if not cleaned or cleaned == "/":
        return ""
    if not cleaned.startswith("/"):
        cleaned = "/" + cleaned
    return cleaned.rstrip("/")


def fetch_bytes(base_url: str, route: str, accept: str | None = None) -> bytes:
    url = base_url.rstrip("/") + route
    headers = {"Accept": accept} if accept else {}
    req = urllib.request.Request(url, headers=headers, method="GET")
    with urllib.request.urlopen(req, timeout=15) as resp:
        if resp.status != 200:
            raise RuntimeError(f"GET {url} returned HTTP {resp.status}")
        return resp.read()


def write_bytes(path: Path, data: bytes) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)


def rewrite_html(html: str, bp: str) -> str:
    # Disable backend analytics beacons in static export while keeping optional GA4 gtag intact.
    html = html.replace(
        "function sendPayload(payload, preferBeacon) {",
        "function sendPayload(payload, preferBeacon) { return;",
    )

    if not bp:
        return html

    attr_re = re.compile(r'(href|src|action)="(/[^"]*)"')

    def replace_attr(match: re.Match[str]) -> str:
        attr, val = match.group(1), match.group(2)
        if (
            val.startswith("//")
            or val == bp
            or val.startswith(bp + "/")
            or val.startswith(bp + "#")
            or val.startswith(bp + "?")
        ):
            return match.group(0)
        return f'{attr}="{bp}{val}"'

    html = attr_re.sub(replace_attr, html)

    js_replacements = (
        ("fetch('/api/", f"fetch('{bp}/api/"),
        ("fetch(`/api/", f"fetch(`{bp}/api/"),
        ("'/assets/images/", f"'{bp}/assets/images/"),
        ("pathname.startsWith('/projects')", f"pathname.startsWith('{bp}/projects')"),
    )
    for old, new in js_replacements:
        html = html.replace(old, new)

    if f"{bp}{bp}/" in html:
        raise RuntimeError(f"Detected double base-path prefix {bp}{bp}/ in rewritten HTML")

    return html


def rewrite_json_paths(value: object, bp: str) -> object:
    if not bp:
        return value
    if isinstance(value, dict):
        return {k: rewrite_json_paths(v, bp) for k, v in value.items()}
    if isinstance(value, list):
        return [rewrite_json_paths(item, bp) for item in value]
    if isinstance(value, str):
        if (value.startswith("/assets/") or value.startswith("/static/")) and not value.startswith(bp + "/"):
            return bp + value
    return value


def rewrite_json_bytes(raw: bytes, bp: str) -> bytes:
    if not bp:
        return raw
    data = json.loads(raw.decode("utf-8"))
    return json.dumps(rewrite_json_paths(data, bp), ensure_ascii=False).encode("utf-8")


def rewrite_ask_context(raw: bytes, bp: str) -> bytes:
    data = json.loads(raw.decode("utf-8"))
    if bp and isinstance(data.get("passages_tsv"), str):
        rewritten_rows = []
        for line in data["passages_tsv"].splitlines():
            parts = line.split("\t")
            if len(parts) == 4:
                url = parts[3]
                if url.startswith("/") and not url.startswith("//") and not url.startswith(bp + "/"):
                    parts[3] = bp + url
                rewritten_rows.append("\t".join(parts))
            else:
                rewritten_rows.append(line)
        data["passages_tsv"] = "\n".join(rewritten_rows)
    return json.dumps(data, ensure_ascii=False).encode("utf-8")


def export_site(base_url: str, base_path: str, out_dir: Path, public_dir: Path) -> None:
    bp = normalize_base_path(base_path)
    if out_dir.exists():
        shutil.rmtree(out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)

    # 1. HTML pages
    home_html = rewrite_html(fetch_bytes(base_url, "/", accept="text/html").decode("utf-8"), bp)
    write_bytes(out_dir / "index.html", home_html.encode("utf-8"))
    write_bytes(out_dir / "404.html", home_html.encode("utf-8"))

    projects_html = rewrite_html(
        fetch_bytes(base_url, "/projects", accept="text/html").decode("utf-8"),
        bp,
    )
    write_bytes(out_dir / "projects" / "index.html", projects_html.encode("utf-8"))

    # 2. Markdown, robots, and default portrait asset
    index_md = fetch_bytes(base_url, "/index.md", accept="text/markdown")
    write_bytes(out_dir / "index.md", index_md)
    write_bytes(out_dir / "portfolio.md", index_md)
    write_bytes(out_dir / "robots.txt", fetch_bytes(base_url, "/robots.txt"))
    write_bytes(
        out_dir / "assets" / "images" / "portrait.png",
        fetch_bytes(base_url, "/assets/images/portrait.png"),
    )

    # 3. Static JSON endpoints
    projects_raw = fetch_bytes(base_url, "/api/projects", accept="application/json")
    write_bytes(out_dir / "api" / "projects" / "index.html", rewrite_json_bytes(projects_raw, bp))
    projects = json.loads(projects_raw.decode("utf-8"))
    for project in projects:
        pid = project.get("id")
        if pid is not None:
            detail_raw = fetch_bytes(base_url, f"/api/projects/{pid}", accept="application/json")
            write_bytes(
                out_dir / "api" / "projects" / str(pid),
                rewrite_json_bytes(detail_raw, bp),
            )

    ask_raw = fetch_bytes(base_url, "/api/ask/context", accept="application/json")
    write_bytes(out_dir / "api" / "ask" / "context", rewrite_ask_context(ask_raw, bp))

    for endpoint in (
        "/api/animations",
        "/api/profile",
        "/api/images",
        "/api/texts",
        "/api/auth/session",
    ):
        rel = endpoint.lstrip("/")
        raw = fetch_bytes(base_url, endpoint, accept="application/json")
        write_bytes(out_dir / rel, rewrite_json_bytes(raw, bp))

    # 4. Copy public/ -> dist/static/
    if public_dir.exists():
        shutil.copytree(public_dir, out_dir / "static", dirs_exist_ok=True)

    # 5. Disable Jekyll on GitHub Pages
    write_bytes(out_dir / ".nojekyll", b"")


def main() -> None:
    parser = argparse.ArgumentParser(description="Export portfolio-api as a static site.")
    parser.add_argument("--base-url", default="http://127.0.0.1:3000")
    parser.add_argument("--base-path", default="")
    parser.add_argument("--out", default="dist")
    parser.add_argument("--public-dir", default="public")
    args = parser.parse_args()

    export_site(
        base_url=args.base_url,
        base_path=args.base_path,
        out_dir=Path(args.out),
        public_dir=Path(args.public_dir),
    )


if __name__ == "__main__":
    main()
