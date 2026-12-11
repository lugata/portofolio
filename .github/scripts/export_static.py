#!/usr/bin/env python3
"""Static site exporter for portfolio-api (zero-database GitHub Pages + optional Supabase build)."""

from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import subprocess
import urllib.parse
import urllib.request
from pathlib import Path

THEME_BOOT_END = "}catch(_){document.documentElement.classList.add('dark');}</script>"
_ESBUILD_CMD: list[str] | None = None


def resolve_esbuild_cmd() -> list[str] | None:
    global _ESBUILD_CMD
    if _ESBUILD_CMD is not None:
        return _ESBUILD_CMD or None
    direct = shutil.which("esbuild")
    if direct:
        _ESBUILD_CMD = [direct]
        return _ESBUILD_CMD
    npx = shutil.which("npx")
    if npx:
        _ESBUILD_CMD = [npx, "--yes", "esbuild"]
        return _ESBUILD_CMD
    _ESBUILD_CMD = []
    return None


def minify_code(code: str, loader: str) -> str:
    if not code.strip():
        return code
    cmd = resolve_esbuild_cmd()
    if not cmd:
        return code
    proc = subprocess.run(
        [*cmd, f"--loader={loader}", "--minify"],
        input=code.encode("utf-8"),
        capture_output=True,
        check=False,
    )
    if proc.returncode != 0 or not proc.stdout:
        return code
    return proc.stdout.decode("utf-8").strip()


def minify_inline_html_assets(html: str) -> str:
    if not resolve_esbuild_cmd():
        return html

    style_re = re.compile(r"(<style\b[^>]*>)(.*?)(</style>)", flags=re.DOTALL | re.IGNORECASE)
    script_re = re.compile(r"(<script\b[^>]*>)(.*?)(</script>)", flags=re.DOTALL | re.IGNORECASE)

    def min_style(m: re.Match[str]) -> str:
        return f"{m.group(1)}{minify_code(m.group(2), 'css')}{m.group(3)}"

    def min_script(m: re.Match[str]) -> str:
        open_tag, body, close_tag = m.group(1), m.group(2), m.group(3)
        if (
            not body.strip()
            or re.search(r"\bsrc\s*=", open_tag, flags=re.IGNORECASE)
            or re.search(
                r'\btype\s*=\s*["\']application/ld\+json["\']',
                open_tag,
                flags=re.IGNORECASE,
            )
        ):
            return m.group(0)
        return f"{open_tag}{minify_code(body, 'js')}{close_tag}"

    html = style_re.sub(min_style, html)
    html = script_re.sub(min_script, html)
    return html


def rewrite_js_paths(js_text: str, bp: str) -> str:
    if not bp:
        return js_text
    js_replacements = (
        ("fetch('/api/", f"fetch('{bp}/api/"),
        ("fetch(`/api/", f"fetch(`{bp}/api/"),
        ("'/assets/images/", f"'{bp}/assets/images/"),
        ("'/static/", f"'{bp}/static/"),
        ("'/assets/studio-admin.js'", f"'{bp}/assets/studio-admin.js'"),
        ("'/assets/footer-game.js'", f"'{bp}/assets/footer-game.js'"),
        ("pathname.startsWith('/projects')", f"pathname.startsWith('{bp}/projects')"),
        ("pathname.startsWith('/manage')", f"pathname.startsWith('{bp}/manage')"),
        ("window.location.href = '/manage';", f"window.location.href = '{bp}/manage/';"),
        ("window.location.href = '/';", f"window.location.href = '{bp}/';"),
    )
    for old, new in js_replacements:
        js_text = js_text.replace(old, new)
    return js_text


def extract_motion_runtime(html: str, bp: str, out_dir: Path) -> str:
    motion_re = re.compile(
        r'<script\s+id="lugata-motion-runtime">(.*?)</script>',
        flags=re.DOTALL,
    )
    match = motion_re.search(html)
    if not match:
        return html
    motion_path = out_dir / "assets" / "motion-app.js"
    if not motion_path.exists():
        js_min = minify_code(match.group(1), "js")
        write_bytes(motion_path, js_min.encode("utf-8"))
    script_src = f"{bp}/assets/motion-app.js" if bp else "/assets/motion-app.js"
    return motion_re.sub(
        lambda _: f'<script defer src="{script_src}"></script>',
        html,
        count=1,
    )


def extract_bench_svg(html: str, bp: str) -> str:
    bench_url = f"{bp}/assets/bench.svg" if bp else "/assets/bench.svg"
    svg_re = re.compile(
        r'<svg\s+xmlns="http://www\.w3\.org/2000/svg"\s+class="iso-svg".*?</svg>',
        flags=re.DOTALL,
    )
    return svg_re.sub(
        lambda _: f'<div data-bench-svg-src="{bench_url}" class="aspect-[620/370] w-full"></div>',
        html,
        count=1,
    )


def inline_main_stylesheet(html: str, bp: str, public_dir: Path) -> str:
    css_file = public_dir / "styles.css"
    if not css_file.exists():
        return html
    css_text = css_file.read_text(encoding="utf-8").strip().replace("</style", "<\\/style")
    href = f"{bp}/static/styles.css" if bp else "/static/styles.css"
    link_re = re.compile(
        rf'<link\s+rel="stylesheet"\s+href="{re.escape(href)}"\s*/?>',
        flags=re.IGNORECASE,
    )
    return link_re.sub(lambda _: f'<style id="tw-styles">{css_text}</style>', html, count=1)


def minify_html_markup(html: str) -> str:
    preserved: list[str] = []
    preserve_re = re.compile(
        r"<(pre|textarea|script|style)\b[^>]*>.*?</\1>",
        flags=re.DOTALL | re.IGNORECASE,
    )

    def stash(m: re.Match[str]) -> str:
        idx = len(preserved)
        preserved.append(m.group(0))
        return f"__LUGATA_PRESERVE_{idx}__"

    work = preserve_re.sub(stash, html)
    work = re.sub(r"<!--(?!\[if).*?-->", "", work, flags=re.DOTALL)
    work = re.sub(r">\s+<", "><", work)
    work = re.sub(r"\s{2,}", " ", work)

    for idx, block in enumerate(preserved):
        work = work.replace(f"__LUGATA_PRESERVE_{idx}__", block)
    return work.strip()


def normalize_base_path(raw: str) -> str:
    cleaned = raw.strip()
    if not cleaned or cleaned == "/":
        return ""
    if not cleaned.startswith("/"):
        cleaned = "/" + cleaned
    return cleaned.rstrip("/")


def _open_url(req: urllib.request.Request, timeout: int = 15):
    host = (urllib.parse.urlparse(req.full_url).hostname or "").lower()
    if host in {"127.0.0.1", "localhost", "::1"}:
        opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))
        return opener.open(req, timeout=timeout)
    return urllib.request.urlopen(req, timeout=timeout)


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
    with _open_url(req, timeout=15) as resp:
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
    with _open_url(req, timeout=15) as resp:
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
            f'<script defer src="{bridge_src}"></script>'
        )
        if THEME_BOOT_END in html:
            html = html.replace(THEME_BOOT_END, THEME_BOOT_END + "\n" + bridge_tags, 1)
        else:
            html = html.replace("</head>", bridge_tags + "\n</head>", 1)

    # Normalize static directory routes to trailing slashes (eliminates GitHub Pages 301 hops)
    html = re.sub(r'href="/projects(?=[#?"])', 'href="/projects/', html)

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

    srcset_re = re.compile(r'(srcset|imagesrcset)="([^"]*)"')

    def replace_srcset(match: re.Match[str]) -> str:
        attr, val = match.group(1), match.group(2)
        parts = []
        for item in val.split(","):
            seg = item.strip()
            if seg.startswith("/") and not seg.startswith("//") and not seg.startswith(bp + "/"):
                seg = f"{bp}{seg}"
            parts.append(seg)
        return f'{attr}="{", ".join(parts)}"'

    html = srcset_re.sub(replace_srcset, html)
    html = rewrite_js_paths(html, bp)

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


def render_static_404(bp: str) -> str:
    home_href = f"{bp}/" if bp else "/"
    projects_href = f"{bp}/projects/" if bp else "/projects/"
    favicon_href = f"{bp}/static/favicon.svg" if bp else "/static/favicon.svg"
    return (
        "<!DOCTYPE html>"
        '<html lang="en" class="dark">'
        "<head>"
        '<meta charset="UTF-8" />'
        '<meta name="viewport" content="width=device-width, initial-scale=1.0" />'
        '<meta name="robots" content="noindex, follow" />'
        "<title>Page Not Found | Dauw Bastha Fiastat Lugata (Lugata)</title>"
        f'<link rel="icon" type="image/svg+xml" href="{favicon_href}" />'
        "<script>try{if(localStorage.theme==='light'){document.documentElement.classList.remove('dark');}}catch(_){}</script>"
        "<style>"
        "*{box-sizing:border-box;margin:0;padding:0}"
        "body{min-height:100vh;display:grid;place-items:center;padding:24px;font-family:system-ui,-apple-system,Segoe UI,Roboto,sans-serif;background:#f7f7f5;color:#0a0a0c}"
        "html.dark body{background:#08080a;color:#f5f5f7}"
        "main{max-width:460px;width:100%;padding:32px;border-radius:20px;background:#fff;border:1px solid rgba(10,10,12,.12)}"
        "html.dark main{background:#111114;border-color:rgba(245,245,247,.14)}"
        ".code{font-family:ui-monospace,SFMono-Regular,Consolas,monospace;font-size:12px;letter-spacing:.18em;text-transform:uppercase;color:#525252;margin-bottom:10px}"
        "html.dark .code{color:#a3a3a3}"
        "h1{font-size:32px;line-height:1.1;letter-spacing:-.03em;margin-bottom:12px}"
        "p{font-size:14px;line-height:1.6;color:#525252;margin-bottom:24px}"
        "html.dark p{color:#b3b3b8}"
        ".actions{display:flex;flex-wrap:wrap;gap:10px}"
        "a{display:inline-flex;align-items:center;gap:6px;padding:10px 18px;border-radius:999px;font-size:13px;font-weight:600;text-decoration:none}"
        ".primary{background:#0a0a0c;color:#fff}"
        "html.dark .primary{background:#fff;color:#0a0a0c}"
        ".secondary{border:1px solid rgba(10,10,12,.18);color:inherit}"
        "html.dark .secondary{border-color:rgba(245,245,247,.2)}"
        "a:focus-visible{outline:2px solid currentColor;outline-offset:2px}"
        "</style>"
        "</head>"
        "<body>"
        "<main>"
        '<p class="code">404 // NOT FOUND</p>'
        "<h1>Page not found.</h1>"
        "<p>The page you requested does not exist on Dauw Bastha Fiastat Lugata's portfolio. Return to the homepage or browse the projects archive.</p>"
        '<div class="actions">'
        f'<a class="primary" href="{home_href}">Back to Home</a>'
        f'<a class="secondary" href="{projects_href}">All Projects</a>'
        "</div>"
        "</main>"
        "</body>"
        "</html>"
    )


def rewrite_ask_context(raw: bytes, bp: str) -> bytes:
    data = json.loads(raw.decode("utf-8"))
    if isinstance(data.get("passages_tsv"), str):
        rewritten_rows = []
        for line in data["passages_tsv"].splitlines():
            parts = line.split("\t")
            if len(parts) == 4:
                url = parts[3]
                if url == "/projects":
                    url = "/projects/"
                elif url.startswith("/projects#"):
                    url = "/projects/#" + url[len("/projects#"):]
                if bp and url.startswith("/") and not url.startswith("//") and not url.startswith(bp + "/"):
                    url = bp + url
                parts[3] = url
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
    site_url: str = "",
) -> None:
    bp = normalize_base_path(base_path)
    resolved_site_url = (
        site_url.strip().rstrip("/")
        or os.environ.get("SITE_URL", "").strip().rstrip("/")
        or (f"https://lugata.github.io{bp}" if bp else "https://lugata.github.io")
    )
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
    home_html = extract_motion_runtime(home_html, bp, out_dir)
    home_html = extract_bench_svg(home_html, bp)
    home_html = minify_inline_html_assets(home_html)
    home_html = inline_main_stylesheet(home_html, bp, public_dir)
    home_html = minify_html_markup(home_html)
    write_bytes(out_dir / "index.html", home_html.encode("utf-8"))
    write_bytes(out_dir / "404.html", render_static_404(bp).encode("utf-8"))

    projects_html = rewrite_html(
        fetch_bytes(base_url, "/projects", accept="text/html").decode("utf-8"),
        bp,
        supabase_url=supabase_url,
        supabase_anon_key=supabase_anon_key,
    )
    projects_html = extract_motion_runtime(projects_html, bp, out_dir)
    projects_html = minify_inline_html_assets(projects_html)
    projects_html = inline_main_stylesheet(projects_html, bp, public_dir)
    projects_html = minify_html_markup(projects_html)
    write_bytes(out_dir / "projects" / "index.html", projects_html.encode("utf-8"))

    # Export /manage login gate + embedded <template id="static-manage-studio-tpl">
    manage_gate_html = rewrite_html(
        fetch_bytes(base_url, "/manage", accept="text/html").decode("utf-8"),
        bp,
        supabase_url=supabase_url,
        supabase_anon_key=supabase_anon_key,
    )
    manage_gate_html = extract_motion_runtime(manage_gate_html, bp, out_dir)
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
    manage_page = minify_inline_html_assets(
        manage_gate_html.replace(
            "</body>",
            f'<template id="static-manage-studio-tpl">{manage_inner}</template></body>',
            1,
        )
    )
    manage_page = inline_main_stylesheet(manage_page, bp, public_dir)
    manage_page = minify_html_markup(manage_page)
    write_bytes(out_dir / "manage" / "index.html", manage_page.encode("utf-8"))

    # 2. Markdown, AI llms.txt, XML sitemap, robots.txt, portrait assets, bench SVG, and lazy JS
    index_md = fetch_bytes(base_url, "/index.md", accept="text/markdown")
    write_bytes(out_dir / "index.md", index_md)
    write_bytes(out_dir / "portfolio.md", index_md)
    write_bytes(out_dir / "llms.txt", fetch_bytes(base_url, "/llms.txt", accept="text/plain"))
    write_bytes(
        out_dir / "llms-full.txt",
        fetch_bytes(base_url, "/llms-full.txt", accept="text/plain"),
    )
    write_bytes(
        out_dir / "sitemap.xml",
        fetch_bytes(base_url, "/sitemap.xml", accept="application/xml"),
    )
    robots_txt = fetch_bytes(base_url, "/robots.txt").decode("utf-8")
    if "Sitemap:" not in robots_txt:
        robots_txt = robots_txt.rstrip() + f"\n\nSitemap: {resolved_site_url}/sitemap.xml\n"
    write_bytes(out_dir / "robots.txt", robots_txt.encode("utf-8"))
    for portrait_file in (
        "portrait.png",
        "portrait-480.webp",
        "portrait-960.webp",
        "portrait-480.avif",
        "portrait-960.avif",
        "portrait-og.jpg",
    ):
        write_bytes(
            out_dir / "assets" / "images" / portrait_file,
            fetch_bytes(base_url, f"/assets/images/{portrait_file}"),
        )
    write_bytes(out_dir / "assets" / "bench.svg", fetch_bytes(base_url, "/assets/bench.svg"))
    for js_asset in ("studio-admin.js", "footer-game.js"):
        raw_js = fetch_bytes(base_url, f"/assets/{js_asset}").decode("utf-8")
        out_js = minify_code(rewrite_js_paths(raw_js, bp), "js")
        write_bytes(out_dir / "assets" / js_asset, out_js.encode("utf-8"))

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

    # 4. Copy public/ -> dist/static/ + minified supabase-bridge.js
    if public_dir.exists():
        shutil.copytree(public_dir, out_dir / "static", dirs_exist_ok=True)
        manifest_path = out_dir / "static" / "manifest.webmanifest"
        if bp and manifest_path.exists():
            manifest_data = json.loads(manifest_path.read_text(encoding="utf-8"))
            if manifest_data.get("start_url") == "/":
                manifest_data["start_url"] = f"{bp}/"
            manifest_path.write_text(json.dumps(manifest_data, indent=2) + "\n", encoding="utf-8")
    bridge_src = Path(__file__).resolve().parent / "supabase_bridge.js"
    bridge_min = minify_code(bridge_src.read_text(encoding="utf-8"), "js")
    write_bytes(out_dir / "static" / "supabase-bridge.js", bridge_min.encode("utf-8"))

    # 5. Disable Jekyll on GitHub Pages
    write_bytes(out_dir / ".nojekyll", b"")


def main() -> None:
    parser = argparse.ArgumentParser(description="Export portfolio-api as a static site.")
    parser.add_argument("--base-url", default="http://127.0.0.1:3000")
    parser.add_argument("--base-path", default="")
    parser.add_argument("--site-url", default="")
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
        site_url=args.site_url,
    )


if __name__ == "__main__":
    main()
