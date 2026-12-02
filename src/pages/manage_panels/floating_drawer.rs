// src/apps/studio/views/floating_drawer.rs
// Floating Softcode Motion Studio Drawer embedded via `base_layout` (shown only to authenticated `root`).

use crate::models::SiteCopy;

pub fn render_floating_studio_drawer() -> String {
    render_floating_studio_drawer_with_copy(&SiteCopy::default())
}

pub fn render_floating_studio_drawer_with_copy(_copy: &SiteCopy) -> String {
    r###"
        <div id="motion-studio-widget" class="hidden fixed bottom-3 left-3 sm:bottom-5 sm:left-5 z-40">
            <button
                type="button"
                id="motion-studio-toggle-btn"
                onclick="toggleMotionStudio()"
                aria-expanded="false"
                aria-controls="motion-studio-drawer"
                class="h-10 px-4 rounded-full bg-white/95 dark:bg-[#111114]/95 text-neutral-950 dark:text-white border border-black/15 dark:border-white/15 shadow-[0_12px_32px_-8px_rgba(0,0,0,0.22)] dark:shadow-[0_12px_32px_-8px_rgba(0,0,0,0.7)] flex items-center gap-2 text-xs font-medium hover:opacity-90 active:scale-95 transition-all cursor-pointer"
            >
                <span class="w-1.5 h-1.5 rounded-full bg-emerald-500"></span>
                <span>Studio</span>
                <span data-inbox-badge class="hidden inline-flex items-center justify-center min-w-[18px] h-[18px] px-1 rounded-full bg-red-500 text-white text-[10px] font-mono font-bold leading-none">0</span>
            </button>

            <div
                id="motion-studio-drawer"
                aria-hidden="true"
                class="hidden absolute bottom-12 left-0 w-[min(calc(100vw-1.5rem),304px)] sm:w-[352px] max-h-[calc(100dvh-5rem)] overflow-y-auto rounded-2xl bg-white dark:bg-[#111114] text-neutral-950 dark:text-white border border-black/15 dark:border-white/15 shadow-[0_24px_60px_-14px_rgba(0,0,0,0.45)] p-4 space-y-4"
            >
                <div class="flex items-center justify-between pb-2.5 border-b border-black/10 dark:border-white/10">
                    <div>
                        <p class="text-xs font-bold">Animato Motion Studio</p>
                        <p class="text-[10px] font-mono text-neutral-500">Softcode Physics Live</p>
                    </div>
                    <div class="flex items-center gap-1.5">
                        <a href="/manage" class="inline-flex items-center gap-1 px-2.5 py-1 rounded-full bg-black/[0.06] dark:bg-white/[0.08] text-[10px] font-mono no-underline hover:opacity-80"><span>Full /manage &rarr;</span><span data-inbox-badge class="hidden inline-flex items-center justify-center min-w-[16px] h-4 px-1 rounded-full bg-red-500 text-white text-[9px] font-mono font-bold leading-none">0</span></a>
                        <button type="button" onclick="handleRootLogout()" class="px-2 py-1 rounded-full border border-black/15 dark:border-white/15 text-[10px] font-mono hover:opacity-75 cursor-pointer">Logout</button>
                        <button type="button" onclick="toggleMotionStudio(false)" aria-label="Close motion studio" class="w-6 h-6 rounded-full flex items-center justify-center text-neutral-500 hover:text-neutral-950 dark:hover:text-white hover:bg-black/[0.06] dark:hover:bg-white/[0.08] text-xs cursor-pointer">&times;</button>
                    </div>
                </div>

                <!-- Live RK4 Step Oscilloscope -->
                <div class="rounded-xl border border-black/10 dark:border-white/10 bg-[#f7f7f5] dark:bg-[#08080a] p-2.5 space-y-1.5">
                    <div class="flex items-center justify-between text-[10px] font-mono text-neutral-500">
                        <span>RK4 Step Curve</span>
                        <span data-osc-badge class="text-neutral-900 dark:text-neutral-200">zeta=1.00 - Critical</span>
                    </div>
                    <svg viewBox="0 0 300 72" class="w-full h-16 block" aria-hidden="true">
                        <line x1="0" y1="22" x2="300" y2="22" stroke="currentColor" stroke-opacity="0.18" stroke-dasharray="3 3" />
                        <path data-osc-path d="M 0 64 L 300 22" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" />
                    </svg>
                </div>

                <div class="space-y-2.5 text-[11px]">
                    <div class="space-y-1">
                        <div class="flex justify-between font-mono"><span>Stiffness (k)</span><span data-studio-val="scroll_k">140</span></div>
                        <input type="range" min="15" max="600" step="5" value="140" data-studio-field="scroll_k" oninput="onStudioSliderChange()" class="w-full accent-neutral-950 dark:accent-white cursor-pointer">
                    </div>
                    <div class="space-y-1">
                        <div class="flex justify-between font-mono"><span>Damping (c)</span><span data-studio-val="scroll_c">23.7</span></div>
                        <input type="range" min="2" max="80" step="0.5" value="23.66" data-studio-field="scroll_c" oninput="onStudioSliderChange()" class="w-full accent-neutral-950 dark:accent-white cursor-pointer">
                    </div>
                    <div class="space-y-1">
                        <div class="flex justify-between font-mono"><span>Hero 3D Flip (&deg;)</span><span data-studio-val="hero_flip_deg">360</span></div>
                        <input type="range" min="0" max="720" step="15" value="360" data-studio-field="hero_flip_deg" oninput="onStudioSliderChange()" class="w-full accent-neutral-950 dark:accent-white cursor-pointer">
                    </div>
                    <div class="space-y-1">
                        <div class="flex justify-between font-mono"><span>Parallax Scale</span><span data-studio-val="parallax_scale">1.00</span></div>
                        <input type="range" min="0" max="2" step="0.1" value="1.0" data-studio-field="parallax_scale" oninput="onStudioSliderChange()" class="w-full accent-neutral-950 dark:accent-white cursor-pointer">
                    </div>
                    <div class="space-y-1">
                        <div class="flex justify-between font-mono"><span>Stagger Delay (ms)</span><span data-studio-val="stagger_ms">40</span></div>
                        <input type="range" min="0" max="200" step="5" value="40" data-studio-field="stagger_ms" oninput="onStudioSliderChange()" class="w-full accent-neutral-950 dark:accent-white cursor-pointer">
                    </div>
                </div>

                <!-- Quick Portrait & Project Image Customizer -->
                <div class="pt-2.5 border-t border-black/10 dark:border-white/10 space-y-2.5 text-[11px]">
                    <div class="flex items-center justify-between gap-2">
                        <span class="font-mono text-[10px] uppercase tracking-wider text-neutral-500">Portrait &amp; Images</span>
                        <div class="flex items-center gap-1">
                            <button type="button" data-portrait-filter-btn="editorial-mono" onclick="setPortraitFilter('editorial-mono')" class="px-2 py-0.5 rounded-full text-[10px] font-mono border border-black/15 dark:border-white/15 cursor-pointer">Mono</button>
                            <button type="button" data-portrait-filter-btn="full-color" onclick="setPortraitFilter('full-color')" class="px-2 py-0.5 rounded-full text-[10px] font-mono border border-black/15 dark:border-white/15 cursor-pointer">Color</button>
                            <button type="button" data-portrait-filter-btn="vector-svg" onclick="setPortraitFilter('vector-svg')" class="px-2 py-0.5 rounded-full text-[10px] font-mono border border-black/15 dark:border-white/15 cursor-pointer">SVG</button>
                        </div>
                    </div>
                    <div class="flex items-center gap-2">
                        <label class="flex-1 text-center px-2.5 py-1.5 rounded-xl border border-black/15 dark:border-white/15 text-[10px] font-mono cursor-pointer hover:bg-black/[0.04] dark:hover:bg-white/[0.06]">
                            Upload Portrait
                            <input type="file" id="drawer-portrait-file" accept="image/*" class="hidden" onchange="uploadStudioImage(event, 'portrait')">
                        </label>
                        <button type="button" onclick="resetPortraitImage()" class="px-2.5 py-1.5 rounded-xl border border-black/15 dark:border-white/15 text-[10px] font-mono hover:opacity-75 cursor-pointer">Default</button>
                    </div>
                    <div class="flex items-center gap-2">
                        <select id="drawer-project-id" aria-label="Select project for image upload" class="flex-1 min-w-0 rounded-xl bg-white dark:bg-[#0c0c0f] border border-black/15 dark:border-white/15 px-2.5 py-1.5 text-[10px] font-mono">
                            <option value="1">#01 core_banking_system</option>
                        </select>
                        <label class="shrink-0 px-2.5 py-1.5 rounded-xl bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 text-[10px] font-mono cursor-pointer hover:opacity-85">
                            Cover
                            <input type="file" accept="image/*" class="hidden" onchange="uploadDrawerProjectImage(event)">
                        </label>
                    </div>
                </div>

                <div class="flex items-center justify-between gap-2 pt-2 border-t border-black/10 dark:border-white/10">
                    <button type="button" onclick="resetStudioConfig()" class="px-3 py-1.5 rounded-full border border-black/15 dark:border-white/15 text-[11px] font-medium hover:opacity-75 cursor-pointer">Reset</button>
                    <span data-studio-status class="text-[10px] font-mono text-neutral-500 truncate">Ready</span>
                    <button type="button" onclick="saveStudioConfigToDb()" class="px-3.5 py-1.5 rounded-full bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 text-[11px] font-semibold hover:opacity-85 cursor-pointer">Save DB</button>
                </div>
            </div>
        </div>
        "###
        .to_string()
}
