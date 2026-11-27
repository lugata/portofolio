// src/common/components/footer.rs
// Komponen Footer "The footer is the main character now"
// Mendukung Dark/Light Mode + Watermark Raksasa LUGATA + Ilustrasi Kerumunan Editorial Monokrom Berjalan + Scroll Parallax
// Template statis di-cache sekali dengan LazyLock agar bebas alokasi berulang tiap request.

use std::sync::LazyLock;

use crate::domains::studio::SiteCopy;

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

static FOOTER_HTML: LazyLock<String> = LazyLock::new(|| render_footer_with_copy(&SiteCopy::default()));

/// Merender komponen Footer dengan teks & label menu yang dapat dikustomisasi dari `/manage`.
pub fn render_footer_with_copy(copy: &SiteCopy) -> String {
    let explore_links: String = [
        ("/#about", "nav.about"),
        ("/#skills", "nav.skills"),
        ("/projects", "nav.projects"),
        ("/#experience", "nav.experience"),
        ("/api/projects", "nav.api"),
        ("/#contact", "nav.contact"),
    ]
    .into_iter()
    .map(|(href, copy_key)| {
        let label = copy.esc(copy_key);
        format!(
            r###"<a href="{href}" data-copy="{copy_key}" class="hover:text-neutral-950 dark:hover:text-white hover:underline underline-offset-4 transition-colors no-underline">{label}</a>"###
        )
    })
    .collect();
    let wa_href = format_wa_href(copy.get("contact.whatsapp"));

    format!(
        r###"
<!-- Showstopper Footer: Full-Width Animated & Living Cityscape -->
<footer class="w-full relative bg-[#f0f0ec] text-neutral-950 dark:bg-[#08080a] dark:text-white border-t border-black/10 dark:border-white/10 pt-16 pb-0 overflow-x-clip select-none transition-colors duration-300">
    <style>
        /* Gerakan kerumunan berjalan di wrapper <g> dalam — TIDAK bentrok dengan scroll parallax di <g data-footer-layer> luar */
        @keyframes crowdWalkRight {{
            0%, 100% {{ transform: translate3d(-24px, 0px, 0); }}
            25% {{ transform: translate3d(0px, -2.5px, 0); }}
            50% {{ transform: translate3d(24px, 0px, 0); }}
            75% {{ transform: translate3d(0px, -2px, 0); }}
        }}
        @keyframes crowdWalkLeft {{
            0%, 100% {{ transform: translate3d(28px, 0px, 0); }}
            25% {{ transform: translate3d(0px, -3px, 0); }}
            50% {{ transform: translate3d(-28px, 0px, 0); }}
            75% {{ transform: translate3d(0px, -2px, 0); }}
        }}
        @keyframes crowdWalkFront {{
            0%, 100% {{ transform: translate3d(-18px, 0px, 0); }}
            50% {{ transform: translate3d(18px, -2px, 0); }}
        }}
        @keyframes footerMarquee {{
            0% {{ transform: translate3d(0, 0, 0); }}
            100% {{ transform: translate3d(-50%, 0, 0); }}
        }}
        @keyframes watermarkFloat {{
            0%, 100% {{ transform: translate3d(0, 0, 0) scale(1); }}
            50% {{ transform: translate3d(0, -5px, 0) scale(1.006); }}
        }}
        @keyframes skyDrift {{
            0%, 100% {{ transform: translate3d(-16px, 0, 0); }}
            50% {{ transform: translate3d(16px, -2px, 0); }}
        }}
        @keyframes devBreathe {{
            0%, 100% {{ transform: translate3d(0, 0, 0); }}
            50% {{ transform: translate3d(0, -2.5px, 0); }}
        }}
        .crowd-char-sway {{ animation: crowdWalkLeft 18s infinite ease-in-out; }}
        .crowd-char-sway-alt {{ animation: crowdWalkRight 22s infinite ease-in-out; }}
        .crowd-walk-front {{ animation: crowdWalkFront 15s infinite ease-in-out; }}
        .footer-marquee-track {{
            display: flex;
            width: max-content;
            animation: footerMarquee 28s linear infinite;
            will-change: transform;
        }}
        .footer-marquee-shell:hover .footer-marquee-track {{
            animation-play-state: paused;
        }}
        .footer-watermark-float {{
            transform-box: fill-box;
            transform-origin: center;
            animation: watermarkFloat 9s infinite ease-in-out;
        }}
        .footer-sky-drift {{ animation: skyDrift 20s infinite ease-in-out; }}
        .dev-breathe {{ animation: devBreathe 5.5s infinite ease-in-out; }}

        .interactive-speech-bubble {{
            opacity: 0;
            transform: translateY(8px);
            transition: opacity 260ms cubic-bezier(0.22, 1, 0.36, 1),
                        transform 300ms cubic-bezier(0.22, 1, 0.36, 1);
            pointer-events: none;
        }}
        #main-developer:hover .interactive-speech-bubble,
        #main-developer:focus-within .interactive-speech-bubble {{
            opacity: 1;
            transform: translateY(0);
        }}

        [data-footer-watermark],
        [data-footer-layer] {{
            will-change: transform;
        }}
        .footer-anim-paused .crowd-char-sway,
        .footer-anim-paused .crowd-char-sway-alt,
        .footer-anim-paused .crowd-walk-front,
        .footer-anim-paused .footer-marquee-track,
        .footer-anim-paused .footer-watermark-float,
        .footer-anim-paused .footer-sky-drift,
        .footer-anim-paused .dev-breathe {{
            animation-play-state: paused !important;
        }}
    </style>

    <!-- Upper Full-Width Editorial Footer Grid -->
    <div class="w-full px-6 sm:px-10 lg:px-16">
        <div data-reveal="rule" class="h-px w-full bg-black/10 dark:bg-white/10 mb-10"></div>
        <div class="grid grid-cols-1 md:grid-cols-12 gap-8 lg:gap-12 pb-10 text-xs">
            <!-- Brand & Fullstack Role -->
            <div data-reveal="up" style="--delay: 20ms" class="md:col-span-3 space-y-2">
                <a href="/" data-copy="brand.name" class="inline-block font-sans font-bold text-lg tracking-[-0.03em] text-neutral-950 dark:text-white hover:opacity-70 transition-opacity no-underline">
                    {brand}
                </a>
                <p data-copy-lines="footer.tagline" class="text-neutral-600 dark:text-neutral-400 text-xs leading-relaxed">
                    {footer_tagline}
                </p>
            </div>

            <!-- Core Production Systems -->
            <div data-reveal="up" style="--delay: 80ms" class="md:col-span-3 space-y-2.5">
                <p data-copy="footer.systems_heading" class="text-[11px] font-mono uppercase tracking-[0.14em] text-neutral-500">{systems_heading}</p>
                <div class="flex flex-col gap-1.5 text-neutral-800 dark:text-neutral-300 font-medium">
                    <a href="/#projects" data-copy="footer.sys_1" class="hover:text-neutral-950 dark:hover:text-white hover:underline underline-offset-4 transition-colors no-underline">{sys_1}</a>
                    <a href="/#projects" data-copy="footer.sys_2" class="hover:text-neutral-950 dark:hover:text-white hover:underline underline-offset-4 transition-colors no-underline">{sys_2}</a>
                    <a href="/#projects" data-copy="footer.sys_3" class="hover:text-neutral-950 dark:hover:text-white hover:underline underline-offset-4 transition-colors no-underline">{sys_3}</a>
                </div>
            </div>

            <!-- Explore Matrix -->
            <div data-reveal="up" style="--delay: 140ms" class="md:col-span-3 space-y-2.5">
                <p data-copy="footer.explore_heading" class="text-[11px] font-mono uppercase tracking-[0.14em] text-neutral-500">{explore_heading}</p>
                <div class="grid grid-cols-3 gap-x-4 gap-y-2 text-neutral-800 dark:text-neutral-300 font-medium">
                    {explore_links}
                </div>
            </div>

            <!-- Get in touch & Copyright -->
            <div data-reveal="up" style="--delay: 200ms" class="md:col-span-3 md:text-right space-y-2.5">
                <p data-copy="footer.touch_heading" class="text-[11px] font-mono uppercase tracking-[0.14em] text-neutral-500">{touch_heading}</p>
                <div class="flex flex-col md:items-end gap-1">
                    <a href="mailto:{contact_email}" data-copy-mailto="1" class="text-neutral-950 dark:text-white font-medium hover:underline underline-offset-4 transition-colors no-underline">
                        <span data-copy="contact.email">{contact_email}</span> <span class="opacity-60">&nearr;</span>
                    </a>
                    <a href="{wa_href}" target="_blank" rel="noopener noreferrer" data-copy-wa="1" data-copy="contact.whatsapp_label" class="font-mono text-[11px] text-neutral-600 dark:text-neutral-400 hover:underline underline-offset-4 no-underline">
                        {whatsapp_label}
                    </a>
                </div>
                <p data-copy="footer.copyright" class="text-[11px] text-neutral-500 dark:text-neutral-500 pt-1">
                    {copyright}
                </p>
            </div>
        </div>
    </div>

    <!-- Full-Width Continuous Kinetic Marquee Ribbon -->
    <div class="footer-marquee-shell w-full overflow-hidden border-y border-black/10 dark:border-white/10 py-3 bg-black/[0.025] dark:bg-white/[0.025]" aria-hidden="true">
        <div class="footer-marquee-track text-[11px] font-mono uppercase tracking-[0.22em] text-neutral-600 dark:text-neutral-400 whitespace-nowrap">
            <span data-copy="footer.marquee" class="px-6">{marquee}</span>
            <span data-copy="footer.marquee" class="px-6">{marquee}</span>
        </div>
    </div>

    <!-- Full-Width Editorial Close Row: "See you around." & "Back to top ↑" -->
    <div class="w-full px-6 sm:px-10 lg:px-16">
        <div class="flex items-end justify-between pt-8 pb-6">
            <h2 class="text-3xl sm:text-4xl font-bold tracking-[-0.03em] text-neutral-950 dark:text-white leading-none" data-reveal="line">
                <span class="reveal-line-inner" data-copy="footer.see_you">{see_you_around}</span>
            </h2>
            <a
                href="#top"
                onclick="if(window.smoothScrollTo){{window.smoothScrollTo(0);}}else{{window.scrollTo({{top: 0, behavior: 'smooth'}});}} return false;"
                class="group inline-flex items-center gap-1.5 text-xs font-medium text-neutral-600 dark:text-neutral-400 hover:text-neutral-950 dark:hover:text-white transition-colors no-underline"
            >
                <span data-copy="footer.back_to_top">{back_to_top}</span>
                <span class="inline-block transition-transform duration-200 group-hover:-translate-y-1">&uarr;</span>
            </a>
        </div>
    </div>

    <!-- FULL-WIDTH LIVING CITYSCAPE GALLERY STRIP -->
    <div data-footer-stage class="footer-crowd-stage w-full relative bg-white dark:bg-[#f4f4f0] border-t border-black/10 dark:border-white/15 overflow-hidden">
        <svg
            class="w-full h-auto min-h-[240px] sm:min-h-[320px] lg:min-h-[420px] block relative z-10"
            viewBox="0 0 1200 420"
            preserveAspectRatio="xMidYMax slice"
            fill="none"
            xmlns="http://www.w3.org/2000/svg"
            role="img"
            aria-label="Editorial black and white ink illustration of lugata standing calm in the center amidst a strolling crowd in front of the LUGATA wordmark"
        >
            <defs>
                <!-- Editorial Comic Ink Hatching & Fabric Textures -->
                <pattern id="inkStripes" width="7" height="7" patternUnits="userSpaceOnUse">
                    <rect width="7" height="7" fill="#ffffff"/>
                    <line x1="0" y1="3.5" x2="7" y2="3.5" stroke="#0a0a0c" stroke-width="1.35"/>
                </pattern>
                <pattern id="inkHatch" width="8" height="8" patternUnits="userSpaceOnUse" patternTransform="rotate(38)">
                    <rect width="8" height="8" fill="#ffffff"/>
                    <line x1="0" y1="0" x2="0" y2="8" stroke="#0a0a0c" stroke-width="1.25"/>
                </pattern>
                <pattern id="inkCross" width="9" height="9" patternUnits="userSpaceOnUse">
                    <rect width="9" height="9" fill="#f7f7f8"/>
                    <path d="M 0 9 L 9 0 M -2 2 L 2 -2 M 7 11 L 11 7" stroke="#0a0a0c" stroke-opacity="0.35" stroke-width="1"/>
                </pattern>
                <pattern id="inkDots" width="9" height="9" patternUnits="userSpaceOnUse">
                    <rect width="9" height="9" fill="#ffffff"/>
                    <circle cx="4.5" cy="4.5" r="1.15" fill="#0a0a0c"/>
                </pattern>
            </defs>

            <!-- Pure Editorial Paper Backdrop -->
            <rect width="1200" height="420" fill="#ffffff"/>

            <!-- Subtle Horizon Sky Drift -->
            <g class="footer-sky-drift" stroke="#0a0a0c" stroke-opacity="0.12" stroke-width="1.2" fill="none">
                <line x1="60" y1="54" x2="210" y2="54"/>
                <line x1="940" y1="68" x2="1120" y2="68"/>
                <path d="M 310 46 Q 320 38 330 46 Q 340 38 350 46" stroke-linecap="round"/>
                <path d="M 820 52 Q 828 45 836 52 Q 844 45 852 52" stroke-linecap="round"/>
            </g>

            <!-- LAYER 1: GIANT EDITORIAL WATERMARK "LUGATA" (Scroll Parallax + Gentle Float) -->
            <g data-footer-watermark>
                <g class="footer-watermark-float">
                    <text
                        x="600"
                        y="238"
                        text-anchor="middle"
                        fill="#e7e7eb"
                        font-family="Geist, -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif"
                        font-size="228"
                        font-weight="900"
                        letter-spacing="14"
                        data-copy="footer.watermark"
                    >{watermark}</text>
                </g>
            </g>

            <!-- LAYER 2: BACK ROW CROWD (Outer <g> = Scroll Parallax, Inner <g> = Gentle Rightward Stroll) -->
            <g data-footer-layer="back">
                <g class="crowd-char-sway-alt" stroke="#09090b" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                    <!-- Back 0 (Off-left margin buffer so drift never exposes white edge) -->
                    <g transform="translate(-84, 34)">
                        <path d="M 10 350 L 18 258 C 22 232, 92 232, 96 258 L 102 350 Z" fill="#ffffff"/>
                        <path d="M 32 190 C 28 158, 84 156, 80 192 C 84 214, 78 230, 68 234 L 40 234 C 30 230, 26 210, 32 190 Z" fill="#09090b"/>
                        <path d="M 40 192 C 40 174, 74 174, 74 194 C 74 214, 65 228, 56 230 C 46 228, 40 212, 40 192 Z" fill="#ffffff"/>
                        <circle cx="52" cy="202" r="1.5" fill="#09090b"/>
                        <circle cx="65" cy="202" r="1.5" fill="#09090b"/>
                        <path d="M 55 216 Q 60 220 66 215" fill="none" stroke-width="1.5"/>
                    </g>

                    <!-- Back 1: Looking right 3/4 profile with wavy bob -->
                    <g transform="translate(26, 20)">
                        <path d="M 14 360 L 20 264 C 24 234, 98 234, 102 264 L 106 360 Z" fill="url(#inkCross)"/>
                        <path d="M 48 236 L 60 256 L 72 236" fill="#ffffff"/>
                        <path d="M 30 194 C 24 156, 88 152, 86 192 C 92 216, 84 240, 74 246 L 34 246 C 24 238, 22 214, 30 194 Z" fill="#09090b"/>
                        <path d="M 40 194 C 42 174, 76 174, 77 196 C 77 216, 68 232, 59 234 C 49 232, 40 214, 40 194 Z" fill="#ffffff"/>
                        <path d="M 38 190 Q 58 172 78 188" fill="#09090b"/>
                        <!-- 3/4 gaze toward right -->
                        <path d="M 50 196 Q 55 194 59 196 M 65 196 Q 70 194 74 196" fill="none" stroke-width="1.4"/>
                        <circle cx="55" cy="203" r="1.5" fill="#09090b"/>
                        <circle cx="69" cy="203" r="1.5" fill="#09090b"/>
                        <path d="M 63 205 L 65 213 L 61 214" fill="none" stroke-width="1.4"/>
                        <path d="M 55 221 Q 62 225 68 220" fill="none" stroke-width="1.6"/>
                    </g>

                    <!-- Back 2: Joyful curly-afro passerby glancing left -->
                    <g transform="translate(152, 12)">
                        <path d="M 16 365 L 22 268 C 26 238, 104 238, 108 268 L 112 365 Z" fill="#ffffff"/>
                        <path d="M 28 194 C 16 180, 20 156, 38 152 C 44 136, 76 134, 84 150 C 102 154, 104 180, 92 196 C 98 212, 88 230, 76 234 L 44 234 C 30 230, 22 212, 28 194 Z" fill="#09090b"/>
                        <path d="M 41 192 C 41 172, 77 172, 77 194 C 77 214, 67 230, 58 232 C 49 230, 41 214, 41 192 Z" fill="#ffffff"/>
                        <circle cx="49" cy="201" r="1.6" fill="#09090b"/>
                        <circle cx="63" cy="201" r="1.6" fill="#09090b"/>
                        <path d="M 55 203 L 52 211 L 56 212" fill="none" stroke-width="1.4"/>
                        <path d="M 50 218 Q 57 224 64 218 Z" fill="#ffffff" stroke-width="1.5"/>
                    </g>

                    <!-- Back 3: Round-glasses commuter looking forward-right -->
                    <g transform="translate(292, 16)">
                        <path d="M 18 365 L 24 266 C 28 238, 102 238, 106 266 L 110 365 Z" fill="url(#inkHatch)"/>
                        <path d="M 52 238 L 62 256 L 72 238" fill="#ffffff"/>
                        <path d="M 43 190 C 43 166, 81 166, 81 190 C 81 214, 71 230, 62 232 C 52 230, 43 214, 43 190 Z" fill="#ffffff"/>
                        <path d="M 39 190 C 37 162, 62 154, 80 164 C 86 170, 85 184, 82 192 C 74 176, 54 174, 39 190 Z" fill="#09090b"/>
                        <circle cx="55" cy="201" r="6.2" fill="#ffffff" stroke-width="1.7"/>
                        <circle cx="71" cy="201" r="6.2" fill="#ffffff" stroke-width="1.7"/>
                        <line x1="61.2" y1="201" x2="64.8" y2="201" stroke-width="1.5"/>
                        <circle cx="56" cy="201" r="1.4" fill="#09090b"/>
                        <circle cx="72" cy="201" r="1.4" fill="#09090b"/>
                        <path d="M 57 217 Q 63 221 69 216" fill="none" stroke-width="1.6"/>
                    </g>

                    <!-- Back 4: Left-of-center tall jacket silhouette glancing toward lugata -->
                    <g transform="translate(432, 8)">
                        <path d="M 18 370 L 24 266 C 28 238, 104 238, 108 266 L 112 370 Z" fill="#ffffff"/>
                        <path d="M 44 240 L 64 282 L 84 240" fill="none"/>
                        <path d="M 42 190 C 42 164, 82 164, 82 190 C 82 214, 72 230, 62 232 C 52 230, 42 214, 42 190 Z" fill="#ffffff"/>
                        <path d="M 38 190 C 34 160, 62 150, 84 162 C 88 172, 86 184, 83 192 C 74 174, 52 174, 38 190 Z" fill="#09090b"/>
                        <circle cx="56" cy="201" r="1.6" fill="#09090b"/>
                        <circle cx="71" cy="201" r="1.6" fill="#09090b"/>
                        <path d="M 65 203 L 66 212" fill="none" stroke-width="1.4"/>
                        <path d="M 57 218 Q 64 222 70 218" fill="none" stroke-width="1.5"/>
                    </g>

                    <!-- Back 5: Right-of-center scarf/hijab silhouette looking gently left -->
                    <g transform="translate(674, 10)">
                        <path d="M 16 370 L 22 268 C 26 238, 104 238, 108 268 L 112 370 Z" fill="#ffffff"/>
                        <path d="M 34 196 C 30 160, 92 160, 88 196 C 95 228, 88 260, 61 264 C 34 260, 27 228, 34 196 Z" fill="#ffffff"/>
                        <path d="M 44 194 C 44 176, 78 176, 78 196 C 78 216, 69 230, 60 232 C 51 230, 44 216, 44 194 Z" fill="#ffffff"/>
                        <path d="M 35 238 Q 60 256 87 238 M 42 252 Q 61 264 80 252" fill="none" stroke-width="1.5"/>
                        <circle cx="52" cy="203" r="1.5" fill="#09090b"/>
                        <circle cx="66" cy="203" r="1.5" fill="#09090b"/>
                        <path d="M 54 218 Q 59 222 65 218" fill="none" stroke-width="1.6"/>
                    </g>

                    <!-- Back 6: Tousled hair in dark crewneck -->
                    <g transform="translate(816, 14)">
                        <path d="M 18 365 L 24 264 C 28 236, 102 236, 106 264 L 110 365 Z" fill="#09090b"/>
                        <path d="M 49 238 Q 62 252 75 238" stroke="#ffffff" fill="none" stroke-width="1.7"/>
                        <path d="M 43 190 C 43 166, 81 166, 81 190 C 81 214, 71 230, 62 232 C 52 230, 43 214, 43 190 Z" fill="#ffffff"/>
                        <path d="M 36 188 C 34 156, 64 148, 82 162 C 92 170, 88 186, 82 194 C 72 176, 52 174, 36 188 Z" fill="#09090b"/>
                        <circle cx="53" cy="202" r="1.6" fill="#09090b"/>
                        <circle cx="67" cy="202" r="1.6" fill="#09090b"/>
                        <path d="M 55 217 Q 61 221 67 217" fill="none" stroke-width="1.5"/>
                    </g>

                    <!-- Back 7: High top-bun friend in striped tee -->
                    <g transform="translate(968, 16)">
                        <circle cx="62" cy="150" r="15" fill="#09090b"/>
                        <path d="M 18 365 L 24 264 C 28 236, 102 236, 106 264 L 110 365 Z" fill="url(#inkStripes)"/>
                        <path d="M 42 192 C 42 168, 80 168, 80 192 C 80 214, 70 230, 61 232 C 51 230, 42 214, 42 192 Z" fill="#ffffff"/>
                        <path d="M 40 190 C 40 164, 82 164, 82 190 C 70 176, 50 176, 40 190 Z" fill="#09090b"/>
                        <circle cx="52" cy="202" r="1.6" fill="#09090b"/>
                        <circle cx="67" cy="202" r="1.6" fill="#09090b"/>
                        <path d="M 55 218 Q 61 222 67 217" fill="none" stroke-width="1.6"/>
                    </g>

                    <!-- Back 8 (Off-right margin buffer) -->
                    <g transform="translate(1118, 22)">
                        <path d="M 14 360 L 20 264 C 24 236, 98 236, 102 264 L 106 360 Z" fill="#ffffff"/>
                        <path d="M 40 192 C 40 168, 78 168, 78 192 C 78 214, 68 230, 59 232 C 50 230, 40 214, 40 192 Z" fill="#ffffff"/>
                        <path d="M 38 190 C 36 164, 82 164, 80 190 C 68 176, 48 176, 38 190 Z" fill="#09090b"/>
                        <circle cx="50" cy="202" r="1.5" fill="#09090b"/>
                        <circle cx="64" cy="202" r="1.5" fill="#09090b"/>
                        <path d="M 53 217 Q 58 221 63 217" fill="none" stroke-width="1.5"/>
                    </g>
                </g>
            </g>

            <!-- LAYER 3: MIDDLE ROW (Outer <g> = Scroll Parallax; Strolling Crowd + STILL Center Main Character) -->
            <g data-footer-layer="mid">
                <!-- Strolling Midground Crowd (Drifts calmly around Lugata) -->
                <g class="crowd-char-sway" stroke="#09090b" stroke-width="2.35" stroke-linecap="round" stroke-linejoin="round">
                    <!-- Mid 0 (Off-left margin buffer) -->
                    <g transform="translate(-128, 70)">
                        <path d="M 12 360 L 18 266 C 24 232, 118 232, 124 266 L 130 360 Z" fill="#09090b"/>
                        <rect x="61" y="212" width="20" height="24" fill="#ffffff"/>
                        <path d="M 46 176 C 46 148, 96 148, 96 176 C 96 204, 84 220, 71 222 C 58 220, 46 204, 46 176 Z" fill="#ffffff"/>
                        <path d="M 42 174 C 40 144, 102 144, 100 174 C 88 158, 54 158, 42 174 Z" fill="#09090b"/>
                        <circle cx="64" cy="186" r="1.8" fill="#09090b"/>
                        <circle cx="80" cy="186" r="1.8" fill="#09090b"/>
                        <path d="M 66 204 Q 73 210 80 204" fill="none" stroke-width="1.8"/>
                    </g>

                    <!-- Mid 1: Cardigan + thick glasses looking right -->
                    <g transform="translate(-4, 62)">
                        <path d="M 14 366 L 20 266 C 24 230, 122 230, 126 266 L 132 366 Z" fill="#ffffff"/>
                        <path d="M 52 234 L 74 280 L 94 234" fill="none"/>
                        <path d="M 74 280 L 74 364" fill="none" stroke-width="1.7"/>
                        <rect x="63" y="212" width="20" height="24" fill="#ffffff"/>
                        <path d="M 45 174 C 45 146, 101 146, 101 174 C 101 204, 89 222, 74 224 C 58 222, 45 204, 45 174 Z" fill="#ffffff"/>
                        <path d="M 38 184 C 34 142, 108 136, 106 182 C 98 158, 72 154, 54 164 C 46 168, 42 176, 38 184 Z" fill="#09090b"/>
                        <rect x="55" y="178" width="16" height="12" rx="3" fill="#ffffff" stroke-width="2"/>
                        <rect x="78" y="178" width="16" height="12" rx="3" fill="#ffffff" stroke-width="2"/>
                        <line x1="71" y1="184" x2="78" y2="184" stroke-width="1.8"/>
                        <circle cx="64" cy="184" r="1.7" fill="#09090b"/>
                        <circle cx="87" cy="184" r="1.7" fill="#09090b"/>
                        <path d="M 76 186 L 78 196 L 73 197" fill="none" stroke-width="1.6"/>
                        <path d="M 67 206 Q 75 212 83 205" fill="none" stroke-width="1.9"/>
                    </g>

                    <!-- Mid 2: Expressive smiling woman with flowing wavy dark hair & polka blouse -->
                    <g transform="translate(124, 54)">
                        <path d="M 20 370 L 26 270 C 30 232, 126 232, 130 270 L 136 370 Z" fill="url(#inkDots)"/>
                        <path d="M 56 236 Q 78 258 100 236" fill="#ffffff"/>
                        <path d="M 34 178 C 28 130, 128 130, 122 178 C 130 218, 122 256, 108 266 L 46 266 C 32 256, 26 218, 34 178 Z" fill="#09090b"/>
                        <path d="M 42 150 Q 78 136 112 152" stroke="#ffffff" stroke-opacity="0.28" stroke-width="1.6" fill="none"/>
                        <rect x="68" y="216" width="20" height="24" fill="#ffffff"/>
                        <path d="M 51 178 C 51 152, 105 152, 105 178 C 105 206, 93 222, 78 224 C 63 222, 51 206, 51 178 Z" fill="#ffffff"/>
                        <path d="M 50 176 Q 72 150 105 178 C 98 154, 58 152, 50 176 Z" fill="#09090b"/>
                        <path d="M 61 178 Q 67 173 73 177 M 84 177 Q 90 173 96 178" fill="none" stroke-width="1.6"/>
                        <circle cx="67" cy="186" r="2" fill="#09090b"/>
                        <circle cx="90" cy="186" r="2" fill="#09090b"/>
                        <path d="M 79 188 L 78 197 L 82 198" fill="none" stroke-width="1.5"/>
                        <!-- Warm laughing smile -->
                        <path d="M 68 205 Q 79 216 90 205 Z" fill="#ffffff" stroke-width="1.9"/>
                    </g>

                    <!-- Mid 3: Draped hijab + crisp collared overshirt (setia gaya video) -->
                    <g transform="translate(264, 58)">
                        <path d="M 16 368 L 22 272 C 26 234, 126 234, 130 272 L 136 368 Z" fill="#ffffff"/>
                        <path d="M 38 250 L 116 336" fill="none" stroke-width="2.4"/>
                        <path d="M 42 180 C 34 134, 120 134, 114 180 C 124 224, 118 268, 77 278 C 36 268, 30 224, 42 180 Z" fill="#ffffff"/>
                        <path d="M 53 182 C 53 160, 101 160, 101 182 C 101 206, 90 220, 77 222 C 64 220, 53 206, 53 182 Z" fill="#ffffff"/>
                        <path d="M 40 236 Q 77 262 114 236 M 50 256 Q 77 272 104 256" fill="none" stroke-width="1.7"/>
                        <circle cx="68" cy="189" r="1.8" fill="#09090b"/>
                        <circle cx="88" cy="189" r="1.8" fill="#09090b"/>
                        <path d="M 78 191 L 79 199" fill="none" stroke-width="1.5"/>
                        <path d="M 70 207 Q 78 214 86 207" fill="none" stroke-width="1.9"/>
                    </g>

                    <!-- Mid 4: Left of center — bearded friend in open overshirt glancing right -->
                    <g transform="translate(396, 50)">
                        <path d="M 16 374 L 22 270 C 26 230, 132 230, 136 270 L 142 374 Z" fill="#ffffff"/>
                        <path d="M 56 234 L 62 372 M 96 234 L 90 372" fill="none" stroke-width="2"/>
                        <path d="M 60 236 L 92 236 L 88 372 L 64 372 Z" fill="#09090b"/>
                        <rect x="66" y="212" width="22" height="26" fill="#ffffff"/>
                        <path d="M 50 174 C 50 146, 104 146, 104 174 C 104 204, 92 222, 77 224 C 62 222, 50 204, 50 174 Z" fill="#ffffff"/>
                        <path d="M 44 172 C 42 136, 112 134, 108 172 C 98 154, 58 152, 44 172 Z" fill="#09090b"/>
                        <!-- Full ink beard -->
                        <path d="M 52 196 C 54 222, 100 222, 102 196 C 96 211, 86 217, 77 217 C 68 217, 58 211, 52 196 Z" fill="#09090b"/>
                        <circle cx="69" cy="183" r="1.9" fill="#09090b"/>
                        <circle cx="89" cy="183" r="1.9" fill="#09090b"/>
                        <path d="M 79 185 L 80 195 L 76 196" fill="none" stroke-width="1.6"/>
                        <path d="M 70 204 Q 78 210 86 204" stroke="#ffffff" fill="none" stroke-width="1.9"/>
                    </g>

                    <!-- Mid 5: Right of center — editorial wavy light bob & round glasses (persis kanan karakter utama di video!) -->
                    <g transform="translate(668, 52)">
                        <path d="M 18 370 L 24 272 C 28 234, 130 234, 134 272 L 140 370 Z" fill="#ffffff"/>
                        <path d="M 56 236 L 78 270 L 100 236" fill="none"/>
                        <!-- Soft Wavy Editorial Bob Hair -->
                        <path d="M 36 180 C 30 138, 62 124, 84 128 C 112 130, 130 152, 122 194 C 124 214, 114 232, 104 238 L 52 238 C 40 232, 32 212, 36 180 Z" fill="#f4f4f5"/>
                        <path d="M 46 150 Q 70 140 94 150 M 40 174 Q 54 164 64 166 M 96 162 Q 112 168 118 184" fill="none" stroke-width="1.5"/>
                        <rect x="68" y="214" width="20" height="24" fill="#ffffff"/>
                        <path d="M 51 176 C 51 152, 105 152, 105 176 C 105 204, 93 220, 78 222 C 63 220, 51 204, 51 176 Z" fill="#ffffff"/>
                        <path d="M 51 172 Q 66 156 84 158 Q 98 160 105 172" fill="none" stroke-width="2"/>
                        <circle cx="65" cy="184" r="8.5" fill="#ffffff" stroke-width="1.9"/>
                        <circle cx="89" cy="184" r="8.5" fill="#ffffff" stroke-width="1.9"/>
                        <line x1="73.5" y1="184" x2="80.5" y2="184" stroke-width="1.8"/>
                        <circle cx="64" cy="184" r="1.8" fill="#09090b"/>
                        <circle cx="88" cy="184" r="1.8" fill="#09090b"/>
                        <path d="M 76 186 L 74 195 L 78 196" fill="none" stroke-width="1.5"/>
                        <path d="M 68 205 Q 78 213 88 204" fill="none" stroke-width="2"/>
                    </g>

                    <!-- Mid 6: Hoodie & drawstrings looking left -->
                    <g transform="translate(812, 56)">
                        <path d="M 16 368 L 22 270 C 26 232, 130 232, 134 270 L 140 368 Z" fill="#09090b"/>
                        <path d="M 56 244 L 56 294 M 98 244 L 98 294" stroke="#ffffff" stroke-width="1.8" fill="none"/>
                        <path d="M 52 246 Q 77 268 102 246" stroke="#ffffff" stroke-width="2" fill="none"/>
                        <rect x="67" y="214" width="20" height="24" fill="#ffffff"/>
                        <path d="M 51 174 C 51 148, 103 148, 103 174 C 103 204, 91 222, 77 224 C 63 222, 51 204, 51 174 Z" fill="#ffffff"/>
                        <path d="M 46 174 C 44 140, 110 140, 108 174 C 95 156, 59 156, 46 174 Z" fill="#09090b"/>
                        <circle cx="65" cy="184" r="1.8" fill="#09090b"/>
                        <circle cx="85" cy="184" r="1.8" fill="#09090b"/>
                        <path d="M 74 186 L 72 195" fill="none" stroke-width="1.5"/>
                        <path d="M 67 205 Q 75 211 83 205" fill="none" stroke-width="1.9"/>
                    </g>

                    <!-- Mid 7: Curly puff hair & hoop earrings -->
                    <g transform="translate(952, 54)">
                        <path d="M 16 368 L 22 270 C 26 232, 128 232, 132 270 L 138 368 Z" fill="#ffffff"/>
                        <path d="M 54 236 Q 77 254 100 236" fill="none"/>
                        <path d="M 40 182 C 26 170, 30 142, 48 138 C 56 120, 96 120, 104 138 C 122 142, 128 170, 114 182 C 120 200, 112 222, 100 228 L 54 228 C 42 222, 34 200, 40 182 Z" fill="#09090b"/>
                        <rect x="67" y="214" width="20" height="24" fill="#ffffff"/>
                        <path d="M 52 176 C 52 150, 102 150, 102 176 C 102 204, 91 220, 77 222 C 63 220, 52 204, 52 176 Z" fill="#ffffff"/>
                        <circle cx="49" cy="195" r="4.2" fill="none" stroke-width="1.7"/>
                        <circle cx="105" cy="195" r="4.2" fill="none" stroke-width="1.7"/>
                        <circle cx="66" cy="185" r="1.8" fill="#09090b"/>
                        <circle cx="86" cy="185" r="1.8" fill="#09090b"/>
                        <path d="M 67 204 Q 77 212 87 204 Z" fill="#ffffff" stroke-width="1.8"/>
                    </g>

                    <!-- Mid 8: Far-right beanie commuter -->
                    <g transform="translate(1086, 62)">
                        <path d="M 14 362 L 20 268 C 24 232, 122 232, 126 268 L 132 362 Z" fill="url(#inkStripes)"/>
                        <rect x="63" y="212" width="20" height="24" fill="#ffffff"/>
                        <path d="M 48 176 C 48 150, 98 150, 98 176 C 98 204, 87 220, 73 222 C 59 220, 48 204, 48 176 Z" fill="#ffffff"/>
                        <path d="M 45 168 C 44 136, 102 136, 101 168 Z" fill="#09090b"/>
                        <rect x="44" y="164" width="58" height="10" rx="5" fill="#ffffff"/>
                        <circle cx="62" cy="186" r="1.8" fill="#09090b"/>
                        <circle cx="80" cy="186" r="1.8" fill="#09090b"/>
                        <path d="M 65 204 Q 72 210 79 204" fill="none" stroke-width="1.9"/>
                    </g>

                    <!-- Mid 9 (Off-right margin buffer) -->
                    <g transform="translate(1204, 68)">
                        <path d="M 14 356 L 20 266 C 24 232, 118 232, 122 266 L 128 356 Z" fill="#ffffff"/>
                        <path d="M 46 176 C 46 150, 96 150, 96 176 C 96 204, 85 220, 71 222 C 57 220, 46 204, 46 176 Z" fill="#ffffff"/>
                        <path d="M 42 174 C 40 144, 102 144, 100 174 C 88 158, 54 158, 42 174 Z" fill="#09090b"/>
                    </g>
                </g>

                <!-- ================= CENTER MAIN CHARACTER: LUGATA (Subtle Living Breath + Hover Speech Bubble) ================= -->
                <g id="main-developer" tabindex="0" class="cursor-pointer focus:outline-none" stroke="#09090b" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round">
                    <g class="dev-breathe">
                        <!-- Main Body: Solid Jet-Black T-Shirt -->
                        <path d="M 528 424 L 537 278 C 542 238, 658 238, 663 278 L 672 424 Z" fill="#09090b" stroke="#09090b" stroke-width="2.6"/>
                        <path d="M 554 300 L 550 392" stroke="#ffffff" stroke-opacity="0.22" stroke-width="1.6" fill="none"/>
                        <path d="M 646 300 L 650 392" stroke="#ffffff" stroke-opacity="0.22" stroke-width="1.6" fill="none"/>

                        <!-- Proportional Neck & Clean Crew Neckline -->
                        <path d="M 588 218 L 588 242 Q 600 254 612 242 L 612 218 Z" fill="#ffffff"/>
                        <path d="M 583 241 Q 600 259 617 241" stroke="#ffffff" stroke-width="2.2" fill="none"/>

                        <!-- Ears -->
                        <path d="M 567 186 C 561 186, 561 202, 568 202" fill="#ffffff"/>
                        <path d="M 633 186 C 639 186, 639 202, 632 202" fill="#ffffff"/>

                        <!-- Head & Organic Jawline -->
                        <path d="M 568 176 C 568 142, 632 142, 632 176 C 632 208, 619 227, 600 230 C 581 227, 568 208, 568 176 Z" fill="#ffffff"/>

                        <!-- Signature Asymmetric Parted Wavy Dark Hair -->
                        <path d="M 563 182 C 555 144, 574 122, 603 124 C 630 126, 646 146, 637 182 C 631 164, 622 155, 610 153 C 598 162, 582 158, 571 166 C 567 171, 565 176, 563 182 Z" fill="#09090b"/>
                        <path d="M 576 144 Q 596 132 620 144" stroke="#ffffff" stroke-opacity="0.34" stroke-width="1.6" fill="none"/>

                        <!-- Expressive Brows, Calm Eyes, Nose & Confident Smile -->
                        <path d="M 578 178 Q 586 174 594 177" fill="none" stroke-width="2"/>
                        <path d="M 606 177 Q 614 174 622 178" fill="none" stroke-width="2"/>
                        <circle cx="587" cy="187" r="2.3" fill="#09090b"/>
                        <circle cx="613" cy="187" r="2.3" fill="#09090b"/>
                        <path d="M 600 188 L 598 200 L 603 201" fill="none" stroke-width="1.8"/>
                        <path d="M 588 210 Q 600 218 612 210" fill="none" stroke-width="2.2"/>
                    </g>

                    <!-- Editorial Hover Speech Bubble -->
                    <g class="interactive-speech-bubble">
                        <rect x="466" y="68" width="268" height="36" rx="18" fill="#09090b" stroke="#09090b" stroke-width="2"/>
                        <polygon points="600,104 593,115 607,104" fill="#09090b" stroke="none"/>
                        <text
                            x="600"
                            y="90"
                            fill="#ffffff"
                            font-family="Geist, -apple-system, BlinkMacSystemFont, sans-serif"
                            font-size="11.5"
                            font-weight="600"
                            text-anchor="middle"
                            stroke="none"
                            data-copy="footer.speech_bubble"
                        >{speech_bubble}</text>
                    </g>
                </g>
            </g>

            <!-- LAYER 4: FOREGROUND CLOSE-UP BUSTS (Framing left & right sides, gentle counter-stroll, flush to bottom y=420) -->
            <g data-footer-layer="front">
                <g class="crowd-walk-front" stroke="#09090b" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round">
                    <!-- Front 1: Left foreground side-parted wavy hair & collared shirt -->
                    <g transform="translate(32, 152)">
                        <path d="M 10 272 L 18 194 C 24 150, 148 150, 154 194 L 162 272 Z" fill="#ffffff"/>
                        <path d="M 64 154 L 78 182 L 86 168 L 94 182 L 108 154" fill="none"/>
                        <line x1="86" y1="168" x2="86" y2="270" stroke-width="1.6"/>
                        <circle cx="86" cy="198" r="2" fill="#09090b"/>
                        <circle cx="86" cy="224" r="2" fill="#09090b"/>
                        <path d="M 42 108 C 34 56, 70 44, 98 48 C 134 52, 144 84, 136 128 C 140 148, 128 168, 118 176 L 112 136 L 60 136 L 52 174 C 42 164, 36 136, 42 108 Z" fill="#09090b"/>
                        <rect x="75" y="132" width="22" height="26" fill="#ffffff"/>
                        <path d="M 56 96 C 56 66, 116 66, 116 96 C 116 126, 102 144, 86 146 C 70 144, 56 126, 56 96 Z" fill="#ffffff"/>
                        <path d="M 54 96 C 66 72, 92 70, 117 94 C 110 64, 62 62, 54 96 Z" fill="#09090b"/>
                        <path d="M 74 72 Q 94 78 112 90" stroke="#ffffff" stroke-opacity="0.35" stroke-width="1.6" fill="none"/>
                        <circle cx="75" cy="105" r="2.2" fill="#09090b"/>
                        <circle cx="101" cy="105" r="2.2" fill="#09090b"/>
                        <path d="M 88 107 L 90 118 L 85 119" fill="none" stroke-width="1.8"/>
                        <path d="M 76 128 Q 88 137 100 127" fill="none" stroke-width="2.2"/>
                    </g>

                    <!-- Front 2: Left-mid foreground thick glasses + jet-black sweater -->
                    <g transform="translate(216, 168)">
                        <path d="M 12 256 L 20 184 C 26 144, 146 144, 152 184 L 160 256 Z" fill="#09090b"/>
                        <path d="M 64 148 Q 86 168 108 148" stroke="#ffffff" fill="none" stroke-width="2"/>
                        <rect x="75" y="128" width="22" height="24" fill="#ffffff"/>
                        <path d="M 56 92 C 56 64, 116 64, 116 92 C 116 122, 103 140, 86 142 C 69 140, 56 122, 56 92 Z" fill="#ffffff"/>
                        <path d="M 52 92 C 48 56, 124 54, 120 92 C 110 72, 62 72, 52 92 Z" fill="#09090b"/>
                        <rect x="63" y="96" width="18" height="14" rx="4" fill="#ffffff" stroke-width="2"/>
                        <rect x="91" y="96" width="18" height="14" rx="4" fill="#ffffff" stroke-width="2"/>
                        <line x1="81" y1="103" x2="91" y2="103" stroke-width="2"/>
                        <circle cx="72" cy="103" r="1.9" fill="#09090b"/>
                        <circle cx="100" cy="103" r="1.9" fill="#09090b"/>
                        <path d="M 76 125 Q 86 132 96 125" fill="none" stroke-width="2.1"/>
                    </g>

                    <!-- Front 3: Center-left close foreground (framing left of Lugata without blocking center) -->
                    <g transform="translate(402, 200)">
                        <path d="M 14 224 L 22 158 C 28 122, 140 122, 146 158 L 154 224 Z" fill="#ffffff"/>
                        <path d="M 58 126 L 84 160 L 110 126" fill="none"/>
                        <rect x="73" y="106" width="22" height="24" fill="#ffffff"/>
                        <path d="M 56 76 C 56 48, 112 48, 112 76 C 112 106, 100 122, 84 124 C 68 122, 56 106, 56 76 Z" fill="#ffffff"/>
                        <path d="M 52 76 C 49 42, 119 42, 116 76 C 105 58, 63 58, 52 76 Z" fill="#09090b"/>
                        <circle cx="75" cy="86" r="2.1" fill="#09090b"/>
                        <circle cx="97" cy="86" r="2.1" fill="#09090b"/>
                        <path d="M 86 88 L 87 97" fill="none" stroke-width="1.6"/>
                        <path d="M 76 107 Q 86 114 96 106" fill="none" stroke-width="2.1"/>
                    </g>

                    <!-- Front 4: Center-right close foreground — short wavy bob + bright laugh -->
                    <g transform="translate(636, 198)">
                        <path d="M 14 226 L 22 160 C 28 124, 144 124, 150 160 L 158 226 Z" fill="#ffffff"/>
                        <path d="M 60 128 Q 86 148 112 128" fill="none"/>
                        <path d="M 46 86 C 36 68, 48 42, 74 44 C 84 38, 106 42, 114 54 C 132 62, 132 92, 120 108 C 122 120, 112 128, 104 126 L 68 126 C 58 128, 46 118, 50 104 C 42 98, 42 92, 46 86 Z" fill="#09090b"/>
                        <rect x="75" y="110" width="22" height="24" fill="#ffffff"/>
                        <path d="M 58 78 C 58 52, 114 52, 114 78 C 114 106, 102 122, 86 124 C 70 122, 58 106, 58 78 Z" fill="#ffffff"/>
                        <path d="M 58 76 Q 74 62 90 66 Q 104 62 114 76 C 108 52, 64 52, 58 76 Z" fill="#09090b"/>
                        <circle cx="74" cy="88" r="2" fill="#09090b"/>
                        <circle cx="96" cy="88" r="2" fill="#09090b"/>
                        <path d="M 74 106 Q 85 117 96 106 Z" fill="#ffffff"/>
                    </g>

                    <!-- Front 5: Right-mid foreground round glasses & hatched sweater -->
                    <g transform="translate(816, 166)">
                        <path d="M 12 258 L 20 186 C 26 146, 148 146, 154 186 L 162 258 Z" fill="url(#inkHatch)"/>
                        <path d="M 62 150 Q 87 174 112 150" fill="#ffffff"/>
                        <rect x="76" y="128" width="22" height="26" fill="#ffffff"/>
                        <path d="M 57 92 C 57 64, 117 64, 117 92 C 117 122, 104 140, 87 142 C 70 140, 57 122, 57 92 Z" fill="#ffffff"/>
                        <path d="M 52 94 C 46 56, 128 54, 122 94 C 112 72, 62 72, 52 94 Z" fill="#09090b"/>
                        <circle cx="73" cy="102" r="9.5" fill="#ffffff" stroke-width="2"/>
                        <circle cx="99" cy="102" r="9.5" fill="#ffffff" stroke-width="2"/>
                        <line x1="82.5" y1="102" x2="89.5" y2="102" stroke-width="2"/>
                        <circle cx="72" cy="102" r="2" fill="#09090b"/>
                        <circle cx="98" cy="102" r="2" fill="#09090b"/>
                        <path d="M 76 124 Q 86 132 96 124" fill="none" stroke-width="2.1"/>
                    </g>

                    <!-- Front 6: Far-right foreground tousled hair + crisp open blazer -->
                    <g transform="translate(1004, 154)">
                        <path d="M 10 270 L 18 192 C 24 150, 148 150, 154 192 L 162 270 Z" fill="#09090b"/>
                        <path d="M 64 154 L 86 202 L 108 154 Z" fill="#ffffff"/>
                        <path d="M 54 154 L 74 202 L 64 210 L 44 166" fill="#09090b" stroke="#ffffff" stroke-width="1.4"/>
                        <path d="M 118 154 L 98 202 L 108 210 L 128 166" fill="#09090b" stroke="#ffffff" stroke-width="1.4"/>
                        <rect x="75" y="132" width="22" height="24" fill="#ffffff"/>
                        <path d="M 58 96 C 58 68, 114 68, 114 96 C 114 126, 102 144, 86 146 C 70 144, 58 126, 58 96 Z" fill="#ffffff"/>
                        <path d="M 52 98 C 48 64, 72 48, 98 54 C 118 58, 126 78, 118 100 C 110 82, 98 76, 86 80 C 74 74, 62 82, 52 98 Z" fill="#09090b"/>
                        <path d="M 64 68 Q 84 58 106 68" stroke="#ffffff" stroke-opacity="0.3" stroke-width="1.6" fill="none"/>
                        <circle cx="72" cy="105" r="2.1" fill="#09090b"/>
                        <circle cx="96" cy="105" r="2.1" fill="#09090b"/>
                        <path d="M 84 107 L 82 117" fill="none" stroke-width="1.6"/>
                        <path d="M 74 127 Q 85 135 96 126" fill="none" stroke-width="2.2"/>
                    </g>
                </g>
            </g>

            <!-- Crisp Bottom Framing Baseline -->
            <line x1="0" y1="419" x2="1200" y2="419" stroke="#09090b" stroke-width="2"/>
        </svg>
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
        explore_links = explore_links,
        touch_heading = copy.esc("footer.touch_heading"),
        contact_email = copy.esc("contact.email"),
        wa_href = wa_href,
        whatsapp_label = copy.esc("contact.whatsapp_label"),
        copyright = copy.esc("footer.copyright"),
        marquee = copy.esc("footer.marquee"),
        see_you_around = copy.esc("footer.see_you"),
        back_to_top = copy.esc("footer.back_to_top"),
        watermark = copy.esc("footer.watermark"),
        speech_bubble = copy.esc("footer.speech_bubble"),
    )
}

/// Mengembalikan HTML footer ter-cache (zero allocation pada render halaman).
pub fn footer_html() -> &'static str {
    &FOOTER_HTML
}

/// Merender komponen Footer editorial monokrom dengan ilustrasi kerumunan tinta berlapis & scroll parallax
pub fn render_footer() -> String {
    footer_html().to_string()
}
