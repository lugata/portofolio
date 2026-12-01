// src/apps/studio/views/physics_panel.rs
// Panels 1-3 of `/manage`: Live RK4 Physics Oscilloscope, Custom Preset Builder & Per-Section Matrix.

use crate::models::escape_html;
use crate::models::SUPPORTED_EASINGS;
use crate::models::{AnimationPreset, SectionAnimation, StudioSnapshot};
use crate::pages::manage::INPUT_CLS;

fn render_easing_options(selected: &str) -> String {
    SUPPORTED_EASINGS
        .iter()
        .map(|(value, label)| {
            let sel = if *value == selected { " selected" } else { "" };
            // proa-perf-ok: pre-escaped static select option template
            format!(r###"<option value="{value}"{sel}>{label}</option>"###)
        })
        .collect()
}

fn render_preset_pills(presets: &[AnimationPreset], active_slug: &str) -> String {
    presets
        .iter()
        .map(|p| {
            let slug = escape_html(&p.slug);
            let label = escape_html(&p.label);
            let active = p.slug == active_slug;
            let cls = if active {
                "studio-preset-pill is-active px-3 py-1.5 rounded-full text-xs font-medium bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 transition-all cursor-pointer"
            } else {
                "studio-preset-pill px-3 py-1.5 rounded-full text-xs font-medium border border-black/15 dark:border-white/15 text-neutral-700 dark:text-neutral-300 hover:border-black/40 dark:hover:border-white/40 transition-all cursor-pointer"
            };
            // proa-perf-ok: pre-escaped static preset pill template
            format!(
                r###"<button type="button" data-studio-preset="{slug}" onclick="applyStudioPreset('{slug}')" class="{cls}">{label} <span class="font-mono text-[10px] opacity-60">k={:.0}</span></button>"###,
                p.stiffness_k
            )
        })
        .collect()
}

fn render_section_row(sec: &SectionAnimation, presets: &[AnimationPreset]) -> String {
    let key = escape_html(&sec.section);
    let label = escape_html(&sec.label);
    let checked = if sec.enabled { " checked" } else { "" };
    let preset_opts: String = presets
        .iter()
        .map(|p| {
            let s = escape_html(&p.slug);
            let sel = if p.slug == sec.preset {
                " selected"
            } else {
                ""
            };
            // proa-perf-ok: pre-escaped static preset option template
            format!(
                r###"<option value="{s}"{sel}>{}</option>"###,
                escape_html(&p.label)
            )
        })
        .collect();

    // proa-perf-ok: pre-escaped static section row template
    format!(
        r###"
        <div data-section-row="{key}" class="rounded-2xl border border-black/10 dark:border-white/12 bg-white dark:bg-[#111114] p-4 space-y-3">
            <div class="flex items-center justify-between gap-2">
                <div>
                    <p class="text-xs font-bold text-neutral-950 dark:text-white">{label}</p>
                    <p class="text-[10px] font-mono text-neutral-500">#{key}</p>
                </div>
                <label class="inline-flex items-center gap-1.5 text-[11px] font-mono cursor-pointer">
                    <input type="checkbox" data-sec-enabled="{key}"{checked} class="accent-neutral-950 dark:accent-white">
                    <span>On</span>
                </label>
            </div>
            <div class="grid grid-cols-2 gap-2 text-[11px]">
                <select data-sec-preset="{key}" class="{INPUT_CLS} py-1.5">{preset_opts}</select>
                <input type="number" step="5" min="15" max="800" data-sec-k="{key}" value="{k:.0}" title="Stiffness k" class="{INPUT_CLS} py-1.5 font-mono">
                <input type="number" step="1" min="2" max="160" data-sec-c="{key}" value="{c:.1}" title="Damping c" class="{INPUT_CLS} py-1.5 font-mono">
                <input type="number" step="5" min="0" max="300" data-sec-stagger="{key}" value="{stagger}" title="Stagger ms" class="{INPUT_CLS} py-1.5 font-mono">
            </div>
            <div class="flex items-center justify-between pt-1">
                <span class="text-[10px] font-mono text-neutral-500">Parallax {par:.1}x</span>
                <button type="button" onclick="saveSectionMotion('{key}')" class="px-3 py-1 rounded-full bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 text-[11px] font-medium hover:opacity-85 cursor-pointer">Save</button>
            </div>
        </div>
        "###,
        k = sec.stiffness_k,
        c = sec.damping_c,
        stagger = sec.stagger_ms,
        par = sec.parallax_scale
    )
}

pub fn render(snapshot: &StudioSnapshot) -> String {
    let g = &snapshot.global;
    let preset_pills = render_preset_pills(&snapshot.presets, &g.active_preset);
    let easing_opts = render_easing_options(&g.easing);
    let section_rows: String = snapshot
        .sections
        .iter()
        .map(|s| render_section_row(s, &snapshot.presets))
        .collect();

    // proa-perf-ok: pre-escaped static physics panel template
    format!(
        r###"
        <div data-manage-panel="motion" class="space-y-12">
            <!-- 1. Global RK4 Oscilloscope & Custom Presets -->
            <div class="grid grid-cols-1 lg:grid-cols-12 gap-8 items-start">
                <div class="lg:col-span-7 rounded-2xl border border-black/10 dark:border-white/12 bg-white dark:bg-[#111114] p-6 space-y-5">
                    <div class="flex items-center justify-between gap-2">
                        <h2 class="text-lg font-bold tracking-tight">1. Live Animato Physics (Softcode)</h2>
                        <span data-osc-badge class="text-[11px] font-mono px-2.5 py-1 rounded-full bg-black/[0.05] dark:bg-white/[0.08]">zeta=1.00 - Critical</span>
                    </div>

                    <div class="rounded-xl border border-black/10 dark:border-white/10 bg-[#f7f7f5] dark:bg-[#08080a] p-4">
                        <svg viewBox="0 0 420 110" class="w-full h-28 block" aria-label="RK4 Spring Step Curve">
                            <line x1="0" y1="30" x2="420" y2="30" stroke="currentColor" stroke-opacity="0.18" stroke-dasharray="4 4" />
                            <path data-osc-path d="M 0 96 L 420 30" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" />
                        </svg>
                    </div>

                    <div id="studio-presets-list" class="flex flex-wrap gap-2">{preset_pills}</div>

                    <form onsubmit="saveStudioConfigToDb(event)" class="grid grid-cols-1 sm:grid-cols-2 gap-4 text-xs pt-2">
                        <label class="space-y-1">
                            <span class="flex justify-between font-mono text-[11px]"><span>Scroll Stiffness k</span><span data-studio-val="scroll_k">{scroll_k:.0}</span></span>
                            <input type="range" min="15" max="800" step="5" value="{scroll_k:.0}" data-studio-field="scroll_k" oninput="onStudioSliderChange()" class="w-full accent-neutral-950 dark:accent-white">
                        </label>
                        <label class="space-y-1">
                            <span class="flex justify-between font-mono text-[11px]"><span>Scroll Damping c</span><span data-studio-val="scroll_c">{scroll_c:.1}</span></span>
                            <input type="range" min="2" max="160" step="0.5" value="{scroll_c:.1}" data-studio-field="scroll_c" oninput="onStudioSliderChange()" class="w-full accent-neutral-950 dark:accent-white">
                        </label>
                        <label class="space-y-1">
                            <span class="flex justify-between font-mono text-[11px]"><span>Hero 3D Flip (&deg;)</span><span data-studio-val="hero_flip_deg">{flip:.0}</span></span>
                            <input type="range" min="0" max="720" step="15" value="{flip:.0}" data-studio-field="hero_flip_deg" oninput="onStudioSliderChange()" class="w-full accent-neutral-950 dark:accent-white">
                        </label>
                        <label class="space-y-1">
                            <span class="flex justify-between font-mono text-[11px]"><span>Parallax Scale</span><span data-studio-val="parallax_scale">{parallax:.2}</span></span>
                            <input type="range" min="0" max="2.5" step="0.1" value="{parallax:.2}" data-studio-field="parallax_scale" oninput="onStudioSliderChange()" class="w-full accent-neutral-950 dark:accent-white">
                        </label>
                        <label class="space-y-1">
                            <span class="flex justify-between font-mono text-[11px]"><span>Stagger Delay (ms)</span><span data-studio-val="stagger_ms">{stagger}</span></span>
                            <input type="range" min="0" max="300" step="5" value="{stagger}" data-studio-field="stagger_ms" oninput="onStudioSliderChange()" class="w-full accent-neutral-950 dark:accent-white">
                        </label>
                        <label class="space-y-1">
                            <span class="font-mono text-[11px]">Easing Curve</span>
                            <select data-studio-field="easing" onchange="onStudioSliderChange()" class="{INPUT_CLS}">{easing_opts}</select>
                        </label>
                        <div class="sm:col-span-2 flex items-center justify-end gap-3 pt-2">
                            <button type="submit" class="px-5 py-2 rounded-full bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 text-xs font-semibold hover:opacity-85 cursor-pointer">Save Animation Config</button>
                        </div>
                    </form>
                </div>

                <!-- 2. Custom Preset Builder -->
                <div class="lg:col-span-5 rounded-2xl border border-black/10 dark:border-white/12 bg-white dark:bg-[#111114] p-6 space-y-4">
                    <h2 class="text-lg font-bold tracking-tight">2. Custom Preset Builder</h2>
                    <form onsubmit="createCustomPreset(event)" class="space-y-3 text-xs">
                        <div class="grid grid-cols-2 gap-3">
                            <input id="preset-slug" type="text" placeholder="Slug (e.g. bounce-pro)" required class="{INPUT_CLS}">
                            <input id="preset-label" type="text" placeholder="Label (Bounce Pro)" required class="{INPUT_CLS}">
                        </div>
                        <div class="grid grid-cols-2 gap-3">
                            <input id="preset-k" type="number" step="5" min="15" max="800" value="240" placeholder="Stiffness k" class="{INPUT_CLS} font-mono">
                            <input id="preset-c" type="number" step="0.5" min="2" max="160" value="14" placeholder="Damping c" class="{INPUT_CLS} font-mono">
                        </div>
                        <select id="preset-easing" class="{INPUT_CLS}">{easing_opts}</select>
                        <button type="submit" class="w-full py-2.5 rounded-full bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 font-semibold hover:opacity-85 cursor-pointer">+ Save Custom Preset &amp; Apply</button>
                    </form>
                </div>
            </div>

            <!-- 3. Per-Section Softcode Matrix -->
            <div class="space-y-4">
                <div class="flex items-baseline justify-between">
                    <h2 class="text-lg font-bold tracking-tight">3. Per-Section Animation Matrix</h2>
                    <span class="text-xs font-mono text-neutral-500">GET /api/animations</span>
                </div>
                <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">{section_rows}</div>
            </div>
        </div>
        "###,
        scroll_k = g.scroll_k,
        scroll_c = g.scroll_c,
        flip = g.hero_flip_deg,
        parallax = g.parallax_scale,
        stagger = g.stagger_ms,
    )
}
