// src/apps/home/hero.rs
// UI 1: Connected Hero -> About 3D Flip Scroll Stage.
// Softcoded via ProfileConfig: FULLSTACK DEVELOPER, Dauw Bastha FL, ultra-minimal copy.

use crate::models::{escape_html, text};
use crate::models::{ProfileConfig, SiteCopy};

pub fn render_with_state(profile: &ProfileConfig, copy: &SiteCopy) -> String {
    let role_raw = {
        let from_copy = copy.get("hero.role_tag").trim();
        if !from_copy.is_empty() {
            from_copy
        } else if profile.role_tag.trim().is_empty() {
            text::HERO_FULLSTACK_TAG
        } else {
            profile.role_tag.as_str()
        }
    };
    let (hero_top, hero_bottom) = role_raw.split_once(' ').unwrap_or((role_raw, ""));
    let hero_top = escape_html(hero_top);
    let hero_bottom = escape_html(hero_bottom);
    let full_name = if profile.full_name.trim().is_empty() {
        escape_html("Dauw Bastha Fiastat Lugata")
    } else {
        escape_html(profile.full_name.trim())
    };
    let display_name = copy.esc("hero.display_name");
    let period = copy.esc("hero.period");
    let sub_badge = copy.esc("hero.sub_badge");
    let bio = copy.esc_lines("hero.bio");
    let quote = copy.esc("hero.quote");
    let campus = copy.esc("hero.campus");
    let scroll_cue = copy.esc("hero.scroll_cue");
    let eyebrow = copy.esc("hero.eyebrow");
    let core_line = copy.esc("hero.core_line");
    let portrait_badge = copy.esc("hero.portrait_badge");
    let back_subtitle = copy.esc("hero.back_subtitle");
    let cta_projects = copy.esc("hero.cta_projects");
    let cta_systems = copy.esc("hero.cta_systems");
    let cta_catalog = copy.esc("hero.cta_catalog");
    let brand = copy.esc("brand.name");
    let avatar_url = escape_html(&profile.avatar_url);
    let avatar_back_url = escape_html(&profile.avatar_back_url);
    let is_svg_mode = profile.avatar_filter == "vector-svg" || profile.avatar_url.trim().is_empty();
    let is_default_portrait = profile.avatar_url.trim().is_empty()
        || profile
            .avatar_url
            .trim()
            .split('?')
            .next()
            .unwrap_or("")
            .ends_with("/assets/images/portrait.png");
    let img_cls = match (is_svg_mode, profile.avatar_filter.as_str()) {
        (true, _) => "hidden",
        (false, "full-color") => "w-full h-full object-cover object-top grayscale-0 transition-all duration-500",
        _ => "w-full h-full object-cover object-top grayscale contrast-[1.08] hover:grayscale-0 transition-all duration-500",
    };
    let picture_cls = if is_svg_mode {
        "hidden w-full h-full"
    } else {
        "block w-full h-full"
    };
    let portrait_picture_html = if is_default_portrait {
        // proa-perf-ok: pre-escaped responsive AVIF + WebP hero LCP picture template
        format!(
            r###"<picture id="hero-portrait-picture" class="{picture_cls}"><source type="image/avif" srcset="/assets/images/portrait-480.avif 480w, /assets/images/portrait-960.avif 960w" sizes="(max-width: 639px) 196px, (max-width: 767px) 214px, 244px"><source type="image/webp" srcset="/assets/images/portrait-480.webp 480w, /assets/images/portrait-960.webp 960w" sizes="(max-width: 639px) 196px, (max-width: 767px) 214px, 244px"><img id="hero-portrait-img" src="/assets/images/portrait-480.webp" srcset="/assets/images/portrait-480.webp 480w, /assets/images/portrait-960.webp 960w" sizes="(max-width: 639px) 196px, (max-width: 767px) 214px, 244px" width="480" height="600" fetchpriority="high" decoding="async" alt="Portrait of {full_name} ({display_name}) - Fullstack Developer" class="{img_cls}"></picture>"###
        )
    } else {
        // proa-perf-ok: pre-escaped custom hero portrait picture template
        format!(
            r###"<picture id="hero-portrait-picture" class="{picture_cls}"><img id="hero-portrait-img" src="{avatar_url}" width="480" height="600" fetchpriority="high" decoding="async" alt="Portrait of {full_name} ({display_name}) - Fullstack Developer" class="{img_cls}"></picture>"###
        )
    };
    let svg_cls = if is_svg_mode {
        "w-full h-full block"
    } else {
        "hidden w-full h-full block"
    };
    let back_img_html = if profile.avatar_back_url.trim().is_empty() {
        String::new()
    } else {
        // proa-perf-ok: pre-escaped back portrait image tag
        format!(
            r###"<img id="hero-portrait-back-img" src="{avatar_back_url}" width="480" height="600" loading="lazy" decoding="async" alt="" class="block absolute inset-0 w-full h-full object-cover opacity-35">"###
        )
    };

    // proa-perf-ok: pre-escaped static hero section & 3D stage template
    format!(
        r###"
        <section id="top" data-hero-stage class="relative w-full hero-draft-lines">
            <div id="about" class="absolute top-[55%] md:top-[95vh] left-0 w-px h-px pointer-events-none" aria-hidden="true"></div>

            <div data-hero-sticky class="w-full max-w-[1120px] mx-auto px-5 sm:px-8 pt-24 pb-16 flex flex-col justify-center overflow-x-clip">
                <div data-hero-title class="z-10 text-center will-change-transform">
                    <h1 class="select-none">
                        <span class="block font-mono text-[11px] sm:text-xs font-medium tracking-[0.16em] uppercase text-neutral-700 dark:text-neutral-300 mb-2 sm:mb-2.5">
                            {full_name} <span aria-hidden="true" class="opacity-70">/</span> Pasuruan, ID
                        </span>
                        <span class="block text-[clamp(1.75rem,min(8.5vw,9.5vh),5.4rem)] font-black tracking-[-0.045em] leading-[0.92] text-neutral-950 dark:text-white uppercase">
                            <span class="block">&lt; <span data-copy-hero-top="hero.role_tag">{hero_top}</span></span>
                            <span class="block"><span data-copy-hero-bottom="hero.role_tag">{hero_bottom}</span> /&gt;</span>
                        </span>
                    </h1>
                </div>

                <div data-hero-meta class="hidden md:flex absolute inset-x-8 bottom-20 items-center justify-between text-xs font-mono text-neutral-600 dark:text-neutral-400 pointer-events-none z-10 will-change-transform">
                    <span data-copy="hero.period" class="font-semibold tracking-wider">{period}</span>
                    <span data-copy="hero.sub_badge" class="tracking-wide">{sub_badge}</span>
                </div>

                <div data-hero-cue class="flex absolute bottom-5 md:bottom-7 left-1/2 -translate-x-1/2 items-center gap-2 text-[11px] font-mono text-neutral-600 dark:text-neutral-400 pointer-events-none z-10">
                    <span data-copy="hero.scroll_cue">{scroll_cue}</span>
                    <span aria-hidden="true">&darr;</span>
                </div>

                <div class="relative z-20 mt-8 md:mt-0 grid grid-cols-1 md:grid-cols-12 items-center gap-4 sm:gap-5 md:gap-10">
                    <div data-hero-about-left class="md:col-span-4 order-2 md:order-1 space-y-4 will-change-transform">
                        <div class="space-y-1.5">
                            <p data-copy="hero.eyebrow" class="text-[11px] font-mono uppercase tracking-[0.16em] text-neutral-600 dark:text-neutral-400">{eyebrow}</p>
                            <h2 class="text-3xl sm:text-4xl font-bold tracking-[-0.035em] leading-[1.04] text-neutral-950 dark:text-white">
                                <span data-copy="hero.display_name">{display_name}</span><span class="opacity-50">.</span>
                            </h2>
                            <p class="text-xs italic text-neutral-600 dark:text-neutral-400 pt-0.5">
                                &ldquo;<span data-copy="hero.quote">{quote}</span>&rdquo;
                            </p>
                        </div>
                        <div class="pt-3.5 border-t border-black/10 dark:border-white/10 space-y-1 text-xs">
                            <p data-copy="hero.core_line" class="font-semibold text-neutral-900 dark:text-neutral-100">{core_line}</p>
                            <p data-copy="hero.campus" class="text-neutral-600 dark:text-neutral-400">{campus}</p>
                        </div>
                    </div>

                    <div class="md:col-span-4 order-1 md:order-2 flex justify-center portrait-3d-scene">
                        <div
                            data-hero-portrait
                            class="portrait-3d-card relative w-[clamp(124px,min(46vw,21vh),196px)] sm:w-[clamp(168px,23vh,214px)] md:w-[clamp(184px,27vh,244px)] aspect-[4/5] rounded-2xl shadow-[0_24px_60px_-20px_rgba(0,0,0,0.35)] dark:shadow-[0_28px_70px_-16px_rgba(0,0,0,0.85)]"
                        >
                            <div class="portrait-3d-face portrait-3d-front absolute inset-0 rounded-2xl overflow-hidden bg-white dark:bg-[#141418] border border-black/15 dark:border-white/15 flex flex-col justify-end">
                                {portrait_picture_html}
                                <span id="hero-portrait-tag" data-copy="hero.portrait_badge" class="pointer-events-none absolute top-3 left-3 px-2 py-0.5 rounded-full bg-white/85 dark:bg-black/65 backdrop-blur-md text-[9px] font-mono tracking-[0.14em] text-neutral-900 dark:text-neutral-200 border border-black/10 dark:border-white/10">{portrait_badge}</span>
                                <svg id="hero-portrait-svg" viewBox="0 0 280 350" class="{svg_cls}" fill="none" xmlns="http://www.w3.org/2000/svg" role="img" aria-label="Monochrome editorial portrait of Dauw Bastha FL">
                                    <rect width="280" height="350" fill="#f2f2ee"/>
                                    <line x1="20" y1="20" x2="260" y2="20" stroke="#0a0a0c" stroke-opacity="0.09" stroke-width="1"/>
                                    <text x="24" y="38" fill="#0a0a0c" fill-opacity="0.48" font-family="Geist Mono, monospace" font-size="9" letter-spacing="1.4">LUGATA // FULLSTACK</text>
                                    <path d="M 34 352 L 46 264 C 54 222, 226 222, 234 264 L 246 352 Z" fill="#09090b"/>
                                    <path d="M 86 286 L 80 350 M 194 286 L 200 350" stroke="#ffffff" stroke-opacity="0.22" stroke-width="2"/>
                                    <path d="M 122 192 L 122 230 Q 140 246 158 230 L 158 192 Z" fill="#ffffff" stroke="#09090b" stroke-width="2.6"/>
                                    <path d="M 116 230 Q 140 252 164 230" stroke="#ffffff" stroke-width="2.4" fill="none" stroke-linecap="round"/>
                                    <path d="M 94 146 C 85 146, 85 168, 96 168" fill="#ffffff" stroke="#09090b" stroke-width="2.5"/>
                                    <path d="M 186 146 C 195 146, 195 168, 184 168" fill="#ffffff" stroke="#09090b" stroke-width="2.5"/>
                                    <path d="M 96 134 C 96 86, 184 86, 184 134 C 184 176, 166 204, 140 208 C 114 204, 96 176, 96 134 Z" fill="#ffffff" stroke="#09090b" stroke-width="2.8"/>
                                    <path d="M 89 142 C 77 92, 102 58, 144 60 C 184 62, 204 94, 191 144 C 184 120, 174 106, 158 104 C 142 114, 118 110, 104 120 C 98 126, 93 134, 89 142 Z" fill="#09090b"/>
                                    <path d="M 108 90 Q 134 74 168 90" stroke="#ffffff" stroke-opacity="0.34" stroke-width="2" fill="none" stroke-linecap="round"/>
                                    <path d="M 122 102 Q 144 94 164 100" stroke="#ffffff" stroke-opacity="0.22" stroke-width="1.6" fill="none" stroke-linecap="round"/>
                                    <path d="M 110 135 Q 121 130 132 134" stroke="#09090b" stroke-width="2.5" stroke-linecap="round"/>
                                    <path d="M 148 134 Q 159 130 170 135" stroke="#09090b" stroke-width="2.5" stroke-linecap="round"/>
                                    <circle cx="122" cy="147" r="3.2" fill="#09090b"/>
                                    <circle cx="158" cy="147" r="3.2" fill="#09090b"/>
                                    <path d="M 140 148 L 137 165 L 145 167" stroke="#09090b" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>
                                    <path d="M 123 181 Q 140 193 157 181" stroke="#09090b" stroke-width="2.6" stroke-linecap="round" fill="none"/>
                                </svg>
                            </div>
                            <div class="portrait-3d-face portrait-3d-back absolute inset-0 rounded-2xl overflow-hidden bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 border border-black/15 dark:border-white/15 flex flex-col items-center justify-center p-6 text-center">
                                {back_img_html}
                                <span data-copy="brand.name" class="relative z-10 font-sans font-black text-4xl tracking-[-0.04em]">{brand}</span>
                                <span data-copy="hero.back_subtitle" class="relative z-10 font-mono text-[11px] opacity-60 mt-2 uppercase tracking-widest">{back_subtitle}</span>
                            </div>
                        </div>
                    </div>

                    <div data-hero-about-right class="md:col-span-4 order-3 space-y-5 will-change-transform">
                        <p data-copy-lines="hero.bio" class="text-sm sm:text-base leading-relaxed text-neutral-800 dark:text-neutral-200 font-normal">
                            {bio}
                        </p>
                        <div class="flex items-center gap-2.5 flex-wrap">
                            <a href="#projects" aria-label="Scroll to featured projects" class="inline-flex items-center gap-2 px-4 py-2.5 rounded-full bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 text-xs font-semibold tracking-wide hover:opacity-85 active:scale-95 transition-all no-underline">
                                <span data-copy="hero.cta_projects">{cta_projects}</span>
                                <span aria-hidden="true">&rarr;</span>
                            </a>
                            <a href="#motion" class="inline-flex items-center gap-1.5 px-3.5 py-2.5 rounded-full border border-black/15 dark:border-white/15 text-xs font-mono text-neutral-800 dark:text-neutral-200 hover:bg-black/[0.05] dark:hover:bg-white/[0.08] transition-colors no-underline">
                                <span data-copy="hero.cta_systems">{cta_systems}</span> <span aria-hidden="true">&rarr;</span>
                            </a>
                            <a href="/projects" aria-label="Open all projects archive" class="inline-flex items-center gap-1.5 px-3.5 py-2.5 rounded-full border border-black/15 dark:border-white/15 text-xs font-mono text-neutral-700 dark:text-neutral-300 hover:bg-black/[0.05] dark:hover:bg-white/[0.08] transition-colors no-underline">
                                <span data-copy="hero.cta_catalog">{cta_catalog}</span> <span aria-hidden="true">&nearr;</span>
                            </a>
                        </div>
                    </div>
                </div>
            </div>
        </section>
        "###,
    )
}
