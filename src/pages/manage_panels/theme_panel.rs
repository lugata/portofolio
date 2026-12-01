use crate::models::copy::{sanitize_hex_color, SiteCopy};
use crate::models::escape_html;
use crate::pages::manage::INPUT_CLS;

const DARK_KEYS: [(&str, &str, &str); 4] = [
    ("theme.dark_bg", "Background", "#08080a"),
    ("theme.dark_surface", "Surface / Card", "#111114"),
    ("theme.dark_text", "Primary Text", "#f5f5f7"),
    ("theme.dark_accent", "Accent / Primary", "#ffffff"),
];

const LIGHT_KEYS: [(&str, &str, &str); 4] = [
    ("theme.light_bg", "Background", "#f7f7f5"),
    ("theme.light_surface", "Surface / Card", "#ffffff"),
    ("theme.light_text", "Primary Text", "#0a0a0c"),
    ("theme.light_accent", "Accent / Primary", "#0a0a0c"),
];

const PRESET_BTNS: [(&str, &str); 5] = [
    ("editorial-mono", "Editorial Mono"),
    ("midnight-slate", "Midnight Slate"),
    ("warm-paper", "Warm Paper"),
    ("forest-ink", "Forest Ink"),
    ("nordic-cobalt", "Nordic Cobalt"),
];

const HARMONY_RULES: [(&str, &str); 7] = [
    ("analogous", "Analogous"),
    ("monochromatic", "Monochromatic"),
    ("complementary", "Complementary"),
    ("triad", "Triad"),
    ("split-complementary", "Split Comp."),
    ("compound", "Compound"),
    ("golden-phi", "Golden φ"),
];

const WHEEL_TARGETS: [(&str, &str); 3] = [
    ("both", "Both Modes"),
    ("dark", "Dark Only"),
    ("light", "Light Only"),
];

fn render_color_rows(copy: &SiteCopy, specs: &[(&str, &str, &str)]) -> String {
    specs
        .iter()
        .map(|(key, label, fallback)| {
            let val = sanitize_hex_color(copy.get(key)).unwrap_or_else(|| (*fallback).to_string());
            let label_esc = escape_html(label);
            // proa-perf-ok: pre-escaped static theme color control row
            format!(
                r###"
                <div class="flex items-center justify-between gap-3 rounded-xl border border-black/10 dark:border-white/10 bg-[#f7f7f5] dark:bg-[#0c0c0f] p-2.5">
                    <div class="min-w-0">
                        <p class="text-[11px] font-semibold text-neutral-900 dark:text-neutral-100">{label_esc}</p>
                        <p class="text-[10px] font-mono text-neutral-500">{key}</p>
                    </div>
                    <div class="flex items-center gap-2 shrink-0">
                        <input
                            type="color"
                            aria-label="{label_esc} color picker"
                            data-theme-color-picker="{key}"
                            value="{val}"
                            oninput="onThemeColorInput('{key}', this.value)"
                            class="w-8 h-8 rounded-lg border border-black/15 dark:border-white/15 bg-transparent p-0.5 cursor-pointer"
                        >
                        <input
                            type="text"
                            aria-label="{label_esc} hex"
                            data-theme-color-hex="{key}"
                            value="{val}"
                            maxlength="7"
                            oninput="onThemeColorInput('{key}', this.value)"
                            class="{INPUT_CLS} !w-24 font-mono lowercase"
                        >
                    </div>
                </div>
                "###
            )
        })
        .collect()
}

pub fn render(copy: &SiteCopy) -> String {
    let dark_rows = render_color_rows(copy, &DARK_KEYS);
    let light_rows = render_color_rows(copy, &LIGHT_KEYS);

    let harmony_buttons: String = HARMONY_RULES
        .iter()
        .map(|(slug, label)| {
            let active = *slug == "analogous";
            let cls = if active {
                "px-3 py-1.5 rounded-full text-[11px] font-medium bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 cursor-pointer transition-colors"
            } else {
                "px-3 py-1.5 rounded-full text-[11px] font-medium border border-black/15 dark:border-white/15 text-neutral-700 dark:text-neutral-300 hover:border-black/45 dark:hover:border-white/45 cursor-pointer transition-colors"
            };
            // proa-perf-ok: pre-escaped static harmony rule button
            format!(
                r###"<button type="button" data-harmony-rule="{slug}" aria-pressed="{active}" onclick="setThemeHarmonyRule('{slug}')" class="{cls}">{label}</button>"###
            )
        })
        .collect();

    let target_buttons: String = WHEEL_TARGETS
        .iter()
        .map(|(slug, label)| {
            let active = *slug == "both";
            let cls = if active {
                "px-2.5 py-1 rounded-full text-[10px] font-mono bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 cursor-pointer transition-colors"
            } else {
                "px-2.5 py-1 rounded-full text-[10px] font-mono border border-black/15 dark:border-white/15 text-neutral-600 dark:text-neutral-300 cursor-pointer transition-colors"
            };
            // proa-perf-ok: pre-escaped static wheel target toggle
            format!(
                r###"<button type="button" data-wheel-target="{slug}" aria-pressed="{active}" onclick="setWheelTargetMode('{slug}')" class="{cls}">{label}</button>"###
            )
        })
        .collect();

    let preset_buttons: String = PRESET_BTNS
        .iter()
        .map(|(slug, label)| {
            let label_esc = escape_html(label);
            // proa-perf-ok: pre-escaped static theme palette preset button
            format!(
                r###"<button type="button" onclick="applyThemePreset('{slug}')" class="px-3 py-1.5 rounded-full border border-black/15 dark:border-white/15 text-[11px] font-medium hover:border-black/45 dark:hover:border-white/45 cursor-pointer transition-colors">{label_esc}</button>"###
            )
        })
        .collect();

    let init_d_bg =
        sanitize_hex_color(copy.get("theme.dark_bg")).unwrap_or_else(|| "#08080a".into());
    let init_d_sf =
        sanitize_hex_color(copy.get("theme.dark_surface")).unwrap_or_else(|| "#111114".into());
    let init_d_tx =
        sanitize_hex_color(copy.get("theme.dark_text")).unwrap_or_else(|| "#f5f5f7".into());
    let init_d_ac =
        sanitize_hex_color(copy.get("theme.dark_accent")).unwrap_or_else(|| "#ffffff".into());

    // proa-perf-ok: pre-escaped Adobe Color Workbench panel template
    format!(
        r###"
        <div id="manage-theme-panel" data-manage-panel="theme" class="rounded-2xl border border-black/10 dark:border-white/12 bg-white dark:bg-[#111114] p-6 space-y-6">
            <div class="flex flex-col md:flex-row md:items-center justify-between gap-4">
                <div>
                    <h2 class="text-lg font-bold tracking-tight">3b. Adobe Color Wheel &amp; Live Theme Studio</h2>
                    <p class="text-[11px] font-mono text-neutral-500">Drag color wheel pins for real-time harmony generation, inspect live portfolio preview, and save to PostgreSQL (/api/texts)</p>
                </div>
                <div class="flex items-center gap-2 flex-wrap">
                    <button type="button" onclick="toggleTheme()" class="px-3 py-1.5 rounded-full border border-black/15 dark:border-white/15 text-[11px] font-mono hover:opacity-75 cursor-pointer">Preview Dark/Light</button>
                    <button type="button" onclick="resetThemeColorsToDb()" class="px-3 py-1.5 rounded-full border border-black/15 dark:border-white/15 text-[11px] font-medium hover:opacity-75 cursor-pointer">Reset Theme</button>
                </div>
            </div>

            <!-- Harmony Rule & Target Selector Bar -->
            <div class="flex flex-col lg:flex-row lg:items-center justify-between gap-3 p-3.5 rounded-xl border border-black/10 dark:border-white/10 bg-[#f7f7f5] dark:bg-[#0c0c0f]">
                <div class="flex flex-wrap items-center gap-1.5">
                    <span class="text-[10px] font-mono uppercase tracking-[0.14em] text-neutral-500 mr-1">Harmony Rule:</span>
                    {harmony_buttons}
                </div>
                <div class="flex flex-wrap items-center gap-1.5">
                    <span class="text-[10px] font-mono uppercase tracking-[0.14em] text-neutral-500 mr-1">Apply Wheel To:</span>
                    {target_buttons}
                </div>
            </div>

            <!-- Interactive Adobe Color Wheel (Left) + Realtime Portfolio Preview & Swatch Strip (Right) -->
            <div class="grid grid-cols-1 lg:grid-cols-12 gap-5 items-stretch">
                <!-- Left: HSL Color Wheel & Tone Sliders -->
                <div class="lg:col-span-5 rounded-2xl border border-black/10 dark:border-white/10 bg-[#f7f7f5] dark:bg-[#0c0c0f] p-4 flex flex-col justify-between gap-4">
                    <div class="flex items-center justify-between text-[10px] font-mono text-neutral-500">
                        <span class="uppercase tracking-[0.14em]">Color Harmony Wheel</span>
                        <span id="wheel-hsl-readout" class="text-neutral-900 dark:text-neutral-200">H 210&deg; - S 72% - L 58%</span>
                    </div>

                    <div class="flex items-center justify-center py-1">
                        <canvas
                            id="adobe-color-wheel"
                            width="240"
                            height="240"
                            aria-label="Interactive Adobe Color Harmony Wheel"
                            class="w-60 h-60 rounded-full cursor-crosshair touch-none block select-none"
                        ></canvas>
                    </div>

                    <div class="space-y-2.5 text-[11px] font-mono">
                        <div class="space-y-1">
                            <div class="flex justify-between text-neutral-600 dark:text-neutral-400">
                                <span>Tone / Brightness</span>
                                <span id="wheel-lightness-val">58%</span>
                            </div>
                            <input id="wheel-lightness" type="range" min="18" max="88" step="1" value="58" oninput="onWheelControlChange()" class="w-full accent-neutral-950 dark:accent-white cursor-pointer">
                        </div>
                        <div class="space-y-1">
                            <div class="flex justify-between text-neutral-600 dark:text-neutral-400">
                                <span>Surface Tint Strength</span>
                                <span id="wheel-tint-val">35%</span>
                            </div>
                            <input id="wheel-tint" type="range" min="0" max="100" step="1" value="35" oninput="onWheelControlChange()" class="w-full accent-neutral-950 dark:accent-white cursor-pointer">
                        </div>
                    </div>
                </div>

                <!-- Right: Miniature Live Portfolio Preview + 4-Strip Adobe Swatch Bar -->
                <div class="lg:col-span-7 flex flex-col justify-between gap-4">
                    <div class="rounded-2xl border border-black/10 dark:border-white/10 p-4 flex-1 flex flex-col justify-between gap-3 transition-colors" id="theme-live-preview" style="background-color:{init_d_bg};color:{init_d_tx};">
                        <div class="flex items-center justify-between gap-2">
                            <span id="preview-nav-pill" class="px-3 py-1 rounded-full text-[11px] font-bold tracking-tight border border-current/20" style="background-color:{init_d_sf};color:{init_d_tx};">lugata. - Live Preview</span>
                            <span id="theme-contrast-badge" class="px-2.5 py-0.5 rounded-full text-[10px] font-mono border border-current/20">WCAG AA - Contrast --</span>
                        </div>

                        <div class="space-y-2 py-2">
                            <p class="text-[10px] font-mono uppercase tracking-[0.16em] opacity-65">Realtime Palette Simulation</p>
                            <p class="text-xl sm:text-2xl font-black tracking-[-0.03em] leading-tight">&lt; FULLSTACK DEVELOPER /&gt;</p>
                            <p class="text-xs opacity-75">Rust (Proa, Loco, Axum) - Laravel - Flutter</p>
                        </div>

                        <div id="preview-card" class="rounded-xl p-3.5 border border-current/15 flex items-center justify-between gap-3" style="background-color:{init_d_sf};color:{init_d_tx};">
                            <div class="min-w-0">
                                <p class="text-xs font-bold truncate">Surface / Card Token</p>
                                <p class="text-[10px] font-mono opacity-65 truncate">Instant DOM + SSR sync</p>
                            </div>
                            <span id="preview-accent-cta" class="shrink-0 px-3.5 py-1.5 rounded-full text-[11px] font-semibold" style="background-color:{init_d_ac};color:{init_d_bg};">Accent CTA &rarr;</span>
                        </div>
                    </div>

                    <!-- 4-Strip Adobe Swatch Palette Bar -->
                    <div id="theme-swatch-strip" class="grid grid-cols-4 gap-2">
                        <div data-swatch-slot="bg" class="rounded-xl border border-black/10 dark:border-white/12 p-2.5 space-y-2">
                            <div data-swatch-box class="h-9 rounded-lg border border-black/10 dark:border-white/15" style="background-color:{init_d_bg};"></div>
                            <p class="text-[10px] font-mono text-neutral-500">BG <span data-swatch-hex class="text-neutral-900 dark:text-neutral-200">{init_d_bg}</span></p>
                        </div>
                        <div data-swatch-slot="surface" class="rounded-xl border border-black/10 dark:border-white/12 p-2.5 space-y-2">
                            <div data-swatch-box class="h-9 rounded-lg border border-black/10 dark:border-white/15" style="background-color:{init_d_sf};"></div>
                            <p class="text-[10px] font-mono text-neutral-500">SRF <span data-swatch-hex class="text-neutral-900 dark:text-neutral-200">{init_d_sf}</span></p>
                        </div>
                        <div data-swatch-slot="text" class="rounded-xl border border-black/10 dark:border-white/12 p-2.5 space-y-2">
                            <div data-swatch-box class="h-9 rounded-lg border border-black/10 dark:border-white/15" style="background-color:{init_d_tx};"></div>
                            <p class="text-[10px] font-mono text-neutral-500">TXT <span data-swatch-hex class="text-neutral-900 dark:text-neutral-200">{init_d_tx}</span></p>
                        </div>
                        <div data-swatch-slot="accent" class="rounded-xl border border-black/10 dark:border-white/12 p-2.5 space-y-2">
                            <div data-swatch-box class="h-9 rounded-lg border border-black/10 dark:border-white/15" style="background-color:{init_d_ac};"></div>
                            <p class="text-[10px] font-mono text-neutral-500">ACC <span data-swatch-hex class="text-neutral-900 dark:text-neutral-200">{init_d_ac}</span></p>
                        </div>
                    </div>
                </div>
            </div>

            <div class="flex flex-wrap items-center gap-2">
                <span class="text-[10px] font-mono uppercase tracking-[0.14em] text-neutral-500 mr-1">Curated Palettes:</span>
                {preset_buttons}
            </div>

            <form id="manage-theme-form" onsubmit="saveThemeColorsToDb(event)" class="space-y-4">
                <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                    <div class="space-y-2">
                        <p class="text-[11px] font-mono uppercase tracking-[0.14em] text-neutral-500">Dark Mode Palette</p>
                        {dark_rows}
                    </div>
                    <div class="space-y-2">
                        <p class="text-[11px] font-mono uppercase tracking-[0.14em] text-neutral-500">Light Mode Palette</p>
                        {light_rows}
                    </div>
                </div>
                <div class="flex items-center justify-between gap-3 pt-2 border-t border-black/10 dark:border-white/10">
                    <span data-studio-status class="text-[11px] font-mono text-neutral-500">Ready</span>
                    <button type="submit" class="px-5 py-2 rounded-full bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 text-xs font-semibold hover:opacity-85 cursor-pointer">Save Theme Colors</button>
                </div>
            </form>
        </div>
        "###
    )
}
