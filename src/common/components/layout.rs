// src/common/components/layout.rs
// Clean HTML Shell — Composes Navbar, Main Content, Footer, Theme Bootstrap, and Motion Engine.

use super::footer::render_footer_with_copy;
use super::motion::{motion_script, motion_styles};
use super::navbar::render_navbar_with_copy;
use crate::domains::studio::{render_floating_studio_drawer_with_copy, SiteCopy};
use crate::common::escape_html;

pub fn base_layout(title: &str, content: &str) -> String {
    base_layout_with_copy(title, content, &SiteCopy::default())
}

pub fn base_layout_with_copy(title: &str, content: &str, copy: &SiteCopy) -> String {
    let safe_title = escape_html(title);
    let navbar_html = render_navbar_with_copy(copy);
    let footer_html = render_footer_with_copy(copy);
    let studio_drawer_html = render_floating_studio_drawer_with_copy(copy);
    let styles = motion_styles();
    let script = motion_script();

    format!(
        r###"<!DOCTYPE html>
<html lang="id" class="dark scroll-smooth">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>{title} — {app_title}</title>
    <link rel="icon" type="image/svg+xml" href="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 32 32'%3E%3Crect width='32' height='32' rx='8' fill='%230a0a0c'/%3E%3Ctext x='16' y='22' text-anchor='middle' fill='%23ffffff' font-family='sans-serif' font-size='17' font-weight='800'%3EL.%3C/text%3E%3C/svg%3E">

    <!-- Modern Editorial Fonts: Geist & Geist Mono -->
    <link rel="preconnect" href="https://fonts.googleapis.com">
    <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
    <link href="https://fonts.googleapis.com/css2?family=Geist:wght@300;400;500;600;700;800;900&family=Geist+Mono:wght@400;500;600;700&display=swap" rel="stylesheet">

    <script>
        document.documentElement.classList.add('js');
        try {{
            if (localStorage.theme === 'light') {{
                document.documentElement.classList.remove('dark');
            }} else {{
                document.documentElement.classList.add('dark');
            }}
        }} catch (_) {{
            document.documentElement.classList.add('dark');
        }}
    </script>

    <script src="https://cdn.tailwindcss.com"></script>
    <script>
        tailwind.config = {{
            darkMode: 'class',
            theme: {{
                extend: {{
                    colors: {{
                        ground: {{ light: '#f7f7f5', dark: '#08080a' }},
                        surface: {{ light: '#ffffff', dark: '#111114' }},
                        muted: {{ light: '#5a5a64', dark: '#8e8e98' }},
                    }},
                    fontFamily: {{
                        sans: ['Geist', '-apple-system', 'BlinkMacSystemFont', '"Segoe UI"', 'Roboto', 'sans-serif'],
                        mono: ['"Geist Mono"', 'ui-monospace', 'SFMono-Regular', 'Menlo', 'Monaco', 'monospace'],
                    }}
                }}
            }}
        }}
    </script>

    <style>{styles}</style>
    <script>{script}</script>
</head>
<body class="bg-[#f7f7f5] text-[#0a0a0c] dark:bg-[#08080a] dark:text-[#f5f5f7] font-sans m-0 p-0 min-h-screen flex flex-col justify-between overflow-x-clip antialiased selection:bg-neutral-950 selection:text-white dark:selection:bg-white dark:selection:text-neutral-950 transition-colors duration-300">
    <!-- Continuous Top Scroll Progress Hairline -->
    <div class="fixed top-0 left-0 right-0 h-[2px] z-[60] pointer-events-none bg-transparent">
        <div id="scroll-progress-bar" class="h-full w-full bg-neutral-950 dark:bg-white"></div>
    </div>

    {navbar_html}

    <main class="w-full flex-1">{content}</main>

    {studio_drawer_html}

    {footer_html}
</body>
</html>"###,
        title = safe_title,
        app_title = copy.esc("brand.app_title"),
        styles = styles,
        script = script,
        navbar_html = navbar_html,
        content = content,
        studio_drawer_html = studio_drawer_html,
        footer_html = footer_html,
    )
}
