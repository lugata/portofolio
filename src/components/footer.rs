// src/components/footer.rs
// Full-width editorial close + interactive Stack Breaker Canvas 2D mini-game arena.

use std::sync::LazyLock;

use crate::models::SiteCopy;

fn format_wa_href(raw: &str) -> String {
    let digits: String = raw.chars().filter(char::is_ascii_digit).collect();
    if let Some(rest) = digits.strip_prefix('0') {
        format!("https://wa.me/62{rest}")
    } else if digits.is_empty() {
        "https://wa.me/6283134831328".to_string()
    } else {
        format!("https://wa.me/{digits}")
    }
}

static FOOTER_HTML: LazyLock<String> =
    LazyLock::new(|| render_footer_with_copy(&SiteCopy::default()));

/// Renders the editorial footer and Stack Breaker interactive mini-game stage.
pub fn render_footer_with_copy(copy: &SiteCopy) -> String {
    let explore_links: String = [
        ("/#about", "nav.about", ""),
        ("/#skills", "nav.skills", ""),
        ("/projects", "nav.projects", r#" aria-label="Open all projects archive""#),
        ("/#experience", "nav.experience", ""),
        ("/#credentials", "nav.credentials", ""),
        ("/#contact", "nav.contact", ""),
    ]
    .into_iter()
    .map(|(href, copy_key, aria_attr)| {
        let label = copy.esc(copy_key);
        // proa-perf-ok: pre-escaped static footer slot-roll link template
        format!(
            r###"<a href="{href}"{aria_attr} class="footer-roll-link hover:text-neutral-950 dark:hover:text-white transition-colors no-underline"><span class="footer-roll-mask"><span class="footer-roll-track"><span data-copy="{copy_key}">{label}</span><span aria-hidden="true" data-copy="{copy_key}">{label}</span></span></span></a>"###
        )
    })
    .collect();
    let wa_href = format_wa_href(copy.get("contact.whatsapp"));

    // proa-perf-ok: pre-escaped static editorial footer & stack breaker stage
    format!(
        r###"
<!-- Editorial Close & Interactive Stack Breaker Mini-Game Stage -->
<footer data-site-footer class="w-full relative bg-[#eeeeea] text-neutral-950 dark:bg-[#08080a] dark:text-white border-t border-black/10 dark:border-white/10 pt-16 sm:pt-20 pb-0 overflow-x-clip select-none transition-colors duration-300">
    <style>
        @keyframes watermarkFloat {{
            0%, 100% {{ transform: translate3d(0px, 0px, 0); }}
            50% {{ transform: translate3d(0px, -6px, 0); }}
        }}
        .footer-watermark-float {{
            animation: watermarkFloat 9s infinite ease-in-out;
        }}
        .footer-stage-dots {{
            background-image: radial-gradient(currentColor 1px, transparent 1px);
            background-size: 22px 22px;
        }}

        /* Kinetic slot-roll link choreography */
        .footer-roll-link {{
            position: relative;
            display: inline-flex;
            align-items: center;
            line-height: 1.35;
        }}
        .footer-roll-mask {{
            position: relative;
            display: inline-block;
            height: 1.35em;
            overflow: hidden;
        }}
        .footer-roll-track {{
            display: flex;
            flex-direction: column;
            transition: transform 320ms cubic-bezier(0.22, 1, 0.36, 1);
            will-change: transform;
        }}
        .footer-roll-track > span {{
            display: block;
            height: 1.35em;
            line-height: 1.35em;
        }}
        .footer-roll-track > span:last-child {{
            opacity: 0.72;
        }}

        /* Tactile Back-to-Top magnetic capsule */
        .footer-top-btn {{
            transition: transform 240ms cubic-bezier(0.22, 1, 0.36, 1),
                        border-color 220ms ease,
                        background-color 220ms ease,
                        color 220ms ease;
            will-change: transform;
        }}
        .footer-top-arrow {{
            transition: transform 260ms cubic-bezier(0.22, 1, 0.36, 1);
        }}

        @media (hover: hover) and (pointer: fine) {{
            .footer-roll-link:hover .footer-roll-track,
            .footer-roll-link:focus-visible .footer-roll-track {{
                transform: translate3d(0, -50%, 0);
            }}
            .footer-top-btn:hover .footer-top-arrow {{
                transform: translate3d(0, -2.5px, 0);
            }}
        }}

        [data-footer-curtain],
        [data-footer-watermark],
        [data-footer-layer] {{
            will-change: transform;
        }}

        /* Pause offscreen or unfocused animations */
        .footer-offscreen .footer-watermark-float,
        .footer-anim-paused .footer-watermark-float {{
            animation-play-state: paused !important;
        }}

        @media (prefers-reduced-motion: reduce) {{
            .footer-watermark-float {{
                animation: none !important;
            }}
            .footer-roll-track,
            .footer-top-btn,
            .footer-top-arrow {{
                transition: none !important;
            }}
        }}
    </style>

    <!-- Upper Curtain Band: Oversized Statement, Live Studio Clock & 4-Column Editorial Grid -->
    <div data-footer-curtain class="w-full px-6 sm:px-10 lg:px-16">
        <div class="flex flex-col md:flex-row md:items-end justify-between gap-8 pb-10">
            <div class="space-y-3">
                <p class="font-mono text-[10px] uppercase tracking-[0.22em] text-neutral-700 dark:text-neutral-400">
                    00 // Closing Statement
                </p>
                <p class="text-4xl sm:text-6xl lg:text-[4.75rem] font-bold tracking-[-0.04em] text-neutral-950 dark:text-white leading-[0.95]" data-reveal="line">
                    <span class="reveal-line-inner" data-copy="footer.see_you">{see_you_around}</span>
                </p>
            </div>

            <div class="flex flex-wrap items-center gap-6 md:justify-end">
                <div class="text-left md:text-right">
                    <p class="font-mono text-[10px] uppercase tracking-[0.18em] text-neutral-700 dark:text-neutral-400">Local Time</p>
                    <p data-footer-clock class="font-mono text-xs font-medium tabular-nums text-neutral-800 dark:text-neutral-200 mt-0.5">
                        ID - --:-- WIB
                    </p>
                </div>
                <a
                    href="#top"
                    data-magnetic-btn
                    onclick="if(window.smoothScrollTo){{window.smoothScrollTo(0);}}else{{window.scrollTo({{top: 0, behavior: 'smooth'}});}} return false;"
                    class="footer-top-btn inline-flex items-center gap-2.5 rounded-full border border-black/20 dark:border-white/20 px-5 py-2.5 text-xs font-medium text-neutral-900 dark:text-neutral-100 hover:bg-neutral-950 hover:text-white hover:border-neutral-950 dark:hover:bg-white dark:hover:text-neutral-950 dark:hover:border-white no-underline"
                >
                    <span data-copy="footer.back_to_top">{back_to_top}</span>
                    <span class="footer-top-arrow inline-block text-sm leading-none">&uarr;</span>
                </a>
            </div>
        </div>

        <div data-reveal="rule" class="h-px w-full bg-black/10 dark:bg-white/10 mb-10"></div>

        <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-12 gap-8 lg:gap-12 pb-12 text-xs">
            <!-- Brand & Fullstack Stack Role -->
            <div data-reveal="up" style="--delay: 20ms" class="lg:col-span-3 space-y-2.5">
                <a href="/" data-copy="brand.name" class="inline-block font-sans font-bold text-lg tracking-[-0.03em] text-neutral-950 dark:text-white hover:opacity-70 transition-opacity no-underline">
                    {brand}
                </a>
                <p data-copy-lines="footer.tagline" class="text-neutral-600 dark:text-neutral-400 text-xs leading-relaxed">
                    {footer_tagline}
                </p>
            </div>

            <!-- Core Tech Stack -->
            <div data-reveal="up" style="--delay: 80ms" class="lg:col-span-3 space-y-2.5">
                <p data-copy="footer.systems_heading" class="text-[11px] font-mono uppercase tracking-[0.14em] text-neutral-700 dark:text-neutral-400">{systems_heading}</p>
                <div class="flex flex-col items-start gap-1.5 text-neutral-800 dark:text-neutral-300 font-medium">
                    <a href="/#skills" class="footer-roll-link hover:text-neutral-950 dark:hover:text-white transition-colors no-underline">
                        <span class="footer-roll-mask"><span class="footer-roll-track"><span data-copy="footer.sys_1">{sys_1}</span><span data-copy="footer.sys_1" aria-hidden="true">{sys_1}</span></span></span>
                    </a>
                    <a href="/#skills" class="footer-roll-link hover:text-neutral-950 dark:hover:text-white transition-colors no-underline">
                        <span class="footer-roll-mask"><span class="footer-roll-track"><span data-copy="footer.sys_2">{sys_2}</span><span data-copy="footer.sys_2" aria-hidden="true">{sys_2}</span></span></span>
                    </a>
                    <a href="/#skills" class="footer-roll-link hover:text-neutral-950 dark:hover:text-white transition-colors no-underline">
                        <span class="footer-roll-mask"><span class="footer-roll-track"><span data-copy="footer.sys_3">{sys_3}</span><span data-copy="footer.sys_3" aria-hidden="true">{sys_3}</span></span></span>
                    </a>
                </div>
            </div>

            <!-- Explore Matrix -->
            <div data-reveal="up" style="--delay: 140ms" class="lg:col-span-3 space-y-2.5">
                <p data-copy="footer.explore_heading" class="text-[11px] font-mono uppercase tracking-[0.14em] text-neutral-700 dark:text-neutral-400">{explore_heading}</p>
                <div class="grid grid-cols-3 gap-x-4 gap-y-2 text-neutral-800 dark:text-neutral-300 font-medium">
                    {explore_links}
                </div>
            </div>

            <!-- Get in touch & Copyright -->
            <div data-reveal="up" style="--delay: 200ms" class="lg:col-span-3 lg:text-right space-y-2.5">
                <p data-copy="footer.touch_heading" class="text-[11px] font-mono uppercase tracking-[0.14em] text-neutral-700 dark:text-neutral-400">{touch_heading}</p>
                <div class="flex flex-col lg:items-end gap-1.5">
                    <a href="mailto:{contact_email}" data-copy-mailto="1" class="text-neutral-950 dark:text-white font-medium hover:underline underline-offset-4 transition-colors no-underline">
                        <span data-copy="contact.email">{contact_email}</span> <span aria-hidden="true" class="opacity-75">&nearr;</span>
                    </a>
                    <a href="{wa_href}" target="_blank" rel="noopener noreferrer" data-copy-wa="1" data-copy="contact.whatsapp_label" class="font-mono text-[11px] text-neutral-600 dark:text-neutral-400 hover:underline underline-offset-4 no-underline">
                        {whatsapp_label}
                    </a>
                </div>
                <p data-copy="footer.copyright" class="text-[11px] text-neutral-700 dark:text-neutral-400 pt-1">
                    {copyright}
                </p>
            </div>
        </div>
    </div>

    <!-- FULL-WIDTH INTERACTIVE STACK SLASH MINI-GAME STAGE -->
    <div data-footer-stage data-reveal="footer-stage" class="footer-game-stage w-full relative bg-black/[0.03] dark:bg-[#0b0b0f] border-t border-black/10 dark:border-white/15 overflow-hidden">
        <!-- Parallax Dot Grid & Giant Watermark Backdrop -->
        <div data-footer-layer="back" aria-hidden="true" class="footer-stage-dots pointer-events-none absolute inset-0 text-neutral-950/[0.08] dark:text-white/[0.07]"></div>
        <div data-footer-watermark aria-hidden="true" class="pointer-events-none absolute inset-0 flex items-center justify-center overflow-hidden">
            <span data-copy="footer.watermark" class="footer-watermark-float font-sans font-black text-[clamp(4.5rem,18vw,13.5rem)] tracking-[-0.045em] leading-none text-neutral-950/[0.05] dark:text-white/[0.05] select-none">{watermark}</span>
        </div>

        <!-- Minimalist Editorial Game HUD Header -->
        <div data-footer-layer="mid" class="relative z-20 w-full px-6 sm:px-10 lg:px-16 pt-4 pb-2.5 flex flex-wrap items-center justify-end gap-3 border-b border-black/10 dark:border-white/10">
            <div class="flex flex-wrap items-center gap-4 text-[11px] font-mono tabular-nums">
                <span class="text-neutral-700 dark:text-neutral-400">SCORE <strong data-game-score class="text-neutral-950 dark:text-white font-semibold">0</strong></span>
                <span class="text-neutral-700 dark:text-neutral-400">BEST <strong data-game-best class="text-neutral-950 dark:text-white font-semibold">0</strong></span>
                <span class="text-neutral-700 dark:text-neutral-400">FIB <strong data-game-combo class="text-neutral-950 dark:text-white font-semibold">F1 - x1</strong></span>
                <div class="flex items-center gap-1.5">
                    <button type="button" data-game-sfx onclick="if(window.toggleFooterGameSfx)window.toggleFooterGameSfx();" class="px-2.5 py-1 rounded-full border border-black/15 dark:border-white/15 text-[10px] font-mono hover:bg-neutral-950 hover:text-white dark:hover:bg-white dark:hover:text-neutral-950 transition-colors cursor-pointer">SFX ON</button>
                    <button type="button" data-game-toggle onclick="if(window.toggleFooterGame)window.toggleFooterGame();" class="px-2.5 py-1 rounded-full border border-black/15 dark:border-white/15 text-[10px] font-mono hover:bg-neutral-950 hover:text-white dark:hover:bg-white dark:hover:text-neutral-950 transition-colors cursor-pointer">Pause</button>
                    <button type="button" data-game-reset onclick="if(window.resetFooterGame)window.resetFooterGame();" class="px-2.5 py-1 rounded-full border border-black/15 dark:border-white/15 text-[10px] font-mono hover:bg-neutral-950 hover:text-white dark:hover:bg-white dark:hover:text-neutral-950 transition-colors cursor-pointer">Reset</button>
                </div>
            </div>
        </div>

        <!-- Interactive Full-Width Canvas 2D Katana Swipe Arena -->
        <canvas
            id="footer-game-canvas"
            data-footer-game
            tabindex="0"
            aria-label="Stack Slash interactive katana-swipe tech mini-game"
            class="w-full h-[clamp(180px,46svh,340px)] sm:h-[390px] lg:h-[440px] block relative z-10 cursor-crosshair touch-pan-y md:touch-none focus-visible:outline-2 focus-visible:outline-neutral-950 dark:focus-visible:outline-white"
        ></canvas>
    </div>
</footer>
"###,
        brand = copy.esc("brand.name"),
        footer_tagline = copy.esc_lines("footer.tagline"),
        systems_heading = copy.esc("footer.systems_heading"),
        sys_1 = copy.esc("footer.sys_1"),
        sys_2 = copy.esc("footer.sys_2"),
        sys_3 = copy.esc("footer.sys_3"),
        explore_heading = copy.esc("footer.explore_heading"),
        touch_heading = copy.esc("footer.touch_heading"),
        contact_email = copy.esc("contact.email"),
        whatsapp_label = copy.esc("contact.whatsapp_label"),
        copyright = copy.esc("footer.copyright"),
        see_you_around = copy.esc("footer.see_you"),
        back_to_top = copy.esc("footer.back_to_top"),
        watermark = copy.esc("footer.watermark"),
    )
}

/// Renders the footer using default `SiteCopy` (cached once via `LazyLock`).
pub fn render_footer() -> &'static str {
    FOOTER_HTML.as_str()
}
