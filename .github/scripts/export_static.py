#!/usr/bin/env python3
"""Static site exporter for portfolio-api (zero-database GitHub Pages + optional Supabase build)."""

from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import urllib.request
from pathlib import Path

THEME_BOOT_END = "}catch(_){document.documentElement.classList.add('dark');}</script>"


def normalize_base_path(raw: str) -> str:
    cleaned = raw.strip()
    if not cleaned or cleaned == "/":
        return ""
    if not cleaned.startswith("/"):
        cleaned = "/" + cleaned
    return cleaned.rstrip("/")


def fetch_bytes(
    base_url: str,
    route: str,
    accept: str | None = None,
    cookie: str | None = None,
) -> bytes:
    url = base_url.rstrip("/") + route
    headers: dict[str, str] = {}
    if accept:
        headers["Accept"] = accept
    if cookie:
        headers["Cookie"] = cookie
    req = urllib.request.Request(url, headers=headers, method="GET")
    with urllib.request.urlopen(req, timeout=15) as resp:
        if resp.status != 200:
            raise RuntimeError(f"GET {url} returned HTTP {resp.status}")
        return resp.read()


def login_local_root(base_url: str) -> str:
    username = os.environ.get("ROOT_USERNAME", "root")
    password = os.environ.get("ROOT_PASSWORD", "root2026")
    payload = json.dumps({"username": username, "password": password}).encode("utf-8")
    req = urllib.request.Request(
        base_url.rstrip("/") + "/api/auth/login",
        data=payload,
        headers={"Content-Type": "application/json"},
        method="POST",
    )
    with urllib.request.urlopen(req, timeout=15) as resp:
        if resp.status != 200:
            raise RuntimeError(f"POST /api/auth/login failed with HTTP {resp.status}")
        for raw_cookie in resp.headers.get_all("Set-Cookie", []):
            pair = raw_cookie.split(";", 1)[0].strip()
            if pair.startswith("lugata_root_session="):
                return pair
    raise RuntimeError("Missing lugata_root_session cookie from local /api/auth/login")


def write_bytes(path: Path, data: bytes) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)


def rewrite_html(
    html: str,
    bp: str,
    supabase_url: str = "",
    supabase_anon_key: str = "",
    inject_head: bool = True,
) -> str:
    has_supabase = bool(supabase_url.strip() and supabase_anon_key.strip())
    if not has_supabase:
        # Disable backend analytics beacons in static-only export while keeping optional GA4 gtag intact.
        html = html.replace(
            "function sendPayload(payload, preferBeacon) {",
            "function sendPayload(payload, preferBeacon) { return;",
        )

    if inject_head:
        cfg_json = json.dumps(
            {
                "url": supabase_url.strip().rstrip("/"),
                "anonKey": supabase_anon_key.strip(),
                "basePath": bp,
            },
            ensure_ascii=False,
        ).replace("</", "<\\/")
        bridge_src = f"{bp}/static/supabase-bridge.js" if bp else "/static/supabase-bridge.js"
        bridge_tags = (
            f"<script>window.__LUGATA_SUPABASE__={cfg_json};</script>"
            f'<script src="{bridge_src}"></script>'
        )
        if THEME_BOOT_END in html:
            html = html.replace(THEME_BOOT_END, THEME_BOOT_END + "\n" + bridge_tags, 1)
        else:
            html = html.replace("</head>", bridge_tags + "\n</head>", 1)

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
        ("pathname.startsWith('/manage')", f"pathname.startsWith('{bp}/manage')"),
        ("window.location.href = '/manage';", f"window.location.href = '{bp}/manage/';"),
        ("window.location.href = '/';", f"window.location.href = '{bp}/';"),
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


def extract_manage_inner(authed_html: str) -> str:
    match = re.search(
        r'<div data-manage-page="">(.*?)</div>\s*</main>',
        authed_html,
        flags=re.DOTALL,
    )
    if not match:
        raise RuntimeError("Failed to locate <div data-manage-page=\"\"> in authenticated /manage HTML")
    return match.group(1)


def export_site(
    base_url: str,
    base_path: str,
    out_dir: Path,
    public_dir: Path,
    supabase_url: str = "",
    supabase_anon_key: str = "",
) -> None:
    bp = normalize_base_path(base_path)
    if out_dir.exists():
        shutil.rmtree(out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)

    # 1. HTML pages
    home_html = rewrite_html(
        fetch_bytes(base_url, "/", accept="text/html").decode("utf-8"),
        bp,
        supabase_url=supabase_url,
        supabase_anon_key=supabase_anon_key,
    )
    write_bytes(out_dir / "index.html", home_html.encode("utf-8"))
    write_bytes(out_dir / "404.html", home_html.encode("utf-8"))

    projects_html = rewrite_html(
        fetch_bytes(base_url, "/projects", accept="text/html").decode("utf-8"),
        bp,
        supabase_url=supabase_url,
        supabase_anon_key=supabase_anon_key,
    )
    write_bytes(out_dir / "projects" / "index.html", projects_html.encode("utf-8"))

    # Export /manage login gate + embedded <template id="static-manage-studio-tpl">
    manage_gate_html = rewrite_html(
        fetch_bytes(base_url, "/manage", accept="text/html").decode("utf-8"),
        bp,
        supabase_url=supabase_url,
        supabase_anon_key=supabase_anon_key,
    )
    session_cookie = login_local_root(base_url)
    authed_manage_html = fetch_bytes(
        base_url,
        "/manage",
        accept="text/html",
        cookie=session_cookie,
    ).decode("utf-8")
    manage_inner = rewrite_html(
        extract_manage_inner(authed_manage_html),
        bp,
        supabase_url=supabase_url,
        supabase_anon_key=supabase_anon_key,
        inject_head=False,
    )
    manage_page = manage_gate_html.replace(
        "</body>",
        f'<template id="static-manage-studio-tpl">{manage_inner}</template></body>',
        1,
    )
    write_bytes(out_dir / "manage" / "index.html", manage_page.encode("utf-8"))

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

    # 4. Copy public/ -> dist/static/ + supabase-bridge.js
    if public_dir.exists():
        shutil.copytree(public_dir, out_dir / "static", dirs_exist_ok=True)
    bridge_src = Path(__file__).resolve().parent / "supabase_bridge.js"
    write_bytes(out_dir / "static" / "supabase-bridge.js", bridge_src.read_bytes())

    # 5. Disable Jekyll on GitHub Pages
    write_bytes(out_dir / ".nojekyll", b"")


def main() -> None:
    parser = argparse.ArgumentParser(description="Export portfolio-api as a static site.")
    parser.add_argument("--base-url", default="http://127.0.0.1:3000")
    parser.add_argument("--base-path", default="")
    parser.add_argument("--out", default="dist")
    parser.add_argument("--public-dir", default="public")
    parser.add_argument("--supabase-url", default="")
    parser.add_argument("--supabase-anon-key", default="")
    args = parser.parse_args()

    export_site(
        base_url=args.base_url,
        base_path=args.base_path,
        out_dir=Path(args.out),
        public_dir=Path(args.public_dir),
        supabase_url=args.supabase_url,
        supabase_anon_key=args.supabase_anon_key,
    )


if __name__ == "__main__":
    main()
