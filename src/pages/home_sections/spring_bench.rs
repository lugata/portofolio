// src/domains/home/views/spring_bench.rs
// UI 2: Anatomy Isometric Animato RK4 Bench.
// Interactive physical spring calibrator driven by the built-in RK4 spring solver.

use crate::models::SiteCopy;

const BENCH_SVG: &str = include_str!("bench.svg");

pub fn render_with_copy(copy: &SiteCopy) -> String {
    let presets = [
        ("smooth", "tab.preset_smooth"),
        ("snappy", "tab.preset_snappy"),
        ("wobbly", "tab.preset_wobbly"),
    ];

    let preset_buttons: String = presets
        .into_iter()
        .map(|(key, copy_key)| {
            let label = copy.esc(copy_key);
            let active = key == "smooth";
            let cls = if active {
                "bench-preset-btn is-active px-3.5 py-1.5 rounded-full text-xs font-medium bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 transition-all cursor-pointer"
            } else {
                "bench-preset-btn px-3.5 py-1.5 rounded-full text-xs font-medium border border-black/15 dark:border-white/15 text-neutral-700 dark:text-neutral-300 hover:border-black/40 dark:hover:border-white/40 transition-all cursor-pointer"
            };
            // proa-perf-ok: pre-escaped static preset button template
            format!(
                r###"<button type="button" data-preset-btn="{key}" data-copy="{copy_key}" onclick="setAnimatoPreset('{key}')" aria-pressed="{active}" class="{cls}">{label}</button>"###
            )
        })
        .collect();

    let stop_keys = ["tab.stop_0", "tab.stop_1", "tab.stop_2", "tab.stop_3"];
    let stop_buttons: String = stop_keys
        .into_iter()
        .enumerate()
        .map(|(idx, copy_key)| {
            let label = copy.esc(copy_key);
            let active = idx == 0;
            let cls = if active {
                "bench-stop-btn is-active px-2.5 py-1 rounded-md text-[11px] font-mono bg-black/[0.08] dark:bg-white/[0.12] text-neutral-950 dark:text-white cursor-pointer"
            } else {
                "bench-stop-btn px-2.5 py-1 rounded-md text-[11px] font-mono text-neutral-600 dark:text-neutral-400 hover:bg-black/[0.05] dark:hover:bg-white/[0.07] cursor-pointer"
            };
            // proa-perf-ok: pre-escaped static station button template
            format!(
                r###"<button type="button" data-stop-btn="{idx}" data-copy="{copy_key}" onclick="selectBenchStop({idx})" aria-pressed="{active}" class="{cls}">{label}</button>"###
            )
        })
        .collect();

    // proa-perf-ok: pre-escaped static spring bench SVG section template
    format!(
        r###"
        <section id="motion" class="w-full max-w-[1120px] mx-auto px-5 sm:px-8 pt-10 pb-16 sm:pt-14 sm:pb-24">
            <div data-reveal="rule" class="h-px w-full bg-black/10 dark:bg-white/15 mb-12"></div>

            <div class="grid grid-cols-1 lg:grid-cols-12 gap-8 lg:gap-10 items-center">
                <!-- Left Control Column -->
                <div class="lg:col-span-4 space-y-6">
                    <div>
                        <h2 class="text-4xl sm:text-5xl font-bold tracking-[-0.035em] text-neutral-950 dark:text-white leading-none" data-reveal="line">
                            <span class="reveal-line-inner" data-copy-lines="bench.heading">{heading}</span>
                        </h2>
                        <p data-reveal="up" data-copy-lines="bench.subtitle" style="--delay: 70ms" class="text-sm text-neutral-600 dark:text-neutral-400 mt-3 leading-relaxed">
                            {subtitle}
                        </p>
                    </div>

                    <div data-reveal="up" style="--delay: 120ms" class="space-y-4">
                        <div class="space-y-2">
                            <p data-copy="bench.physics_label" class="text-[11px] font-mono text-neutral-500 dark:text-neutral-400">{physics_label}</p>
                            <div role="group" aria-label="Animato spring preset" class="flex flex-wrap gap-2">
                                {preset_buttons}
                            </div>
                        </div>

                        <div class="space-y-2">
                            <p data-copy="bench.station_label" class="text-[11px] font-mono text-neutral-500 dark:text-neutral-400">{station_label}</p>
                            <div role="group" aria-label="Tech stack carriage station" class="flex flex-wrap gap-1.5">
                                {stop_buttons}
                            </div>
                            <p data-bench-skill class="text-[11px] font-mono text-neutral-500 dark:text-neutral-400">{skill_0}</p>
                        </div>

                        <div class="pt-3 border-t border-black/10 dark:border-white/10 flex items-center justify-between text-[11px] font-mono text-neutral-600 dark:text-neutral-400">
                            <span data-animato-badge>ui-motion - ready</span>
                            <span>RK4 - 60fps</span>
                        </div>
                    </div>
                </div>

                <!-- Right Anatomy Isometric Hardware Plate -->
                <div class="lg:col-span-8" data-reveal="up" style="--delay: 100ms">
                    <figure class="iso-bench-shell m-0">
                        <div
                            data-spring-bench
                            tabindex="0"
                            role="slider"
                            aria-label="Interactive Animato spring calibrator bench"
                            aria-valuemin="0"
                            aria-valuemax="100"
                            aria-valuenow="14"
                            class="iso-bench-plate relative rounded-2xl border border-black/12 dark:border-white/14 bg-[#fbfbfa] dark:bg-[#111114] px-4 sm:px-6 pt-11 pb-12 select-none cursor-ew-resize focus:outline-none focus:ring-2 focus:ring-neutral-950/30 dark:focus:ring-white/30 transition-colors duration-300"
                        >
                            <div class="pointer-events-none absolute inset-x-4 sm:inset-x-5 top-3.5 flex items-center justify-between text-[10px] font-mono text-neutral-600 dark:text-neutral-400">
                                <span data-copy="bench.plate_fig">{plate_fig}</span>
                                <span data-copy="bench.plate_title" class="tracking-widest uppercase">{plate_title}</span>
                            </div>

                            <div class="w-full max-w-[620px] mx-auto">
                                {bench_svg}
                            </div>

                            <div class="pointer-events-none absolute inset-x-4 sm:inset-x-5 bottom-3.5 flex items-center justify-end sm:justify-between gap-2 text-[10px] font-mono text-neutral-600 dark:text-neutral-400">
                                <span data-copy="bench.plate_hint" class="hidden sm:inline uppercase tracking-wider">{plate_hint}</span>
                                <span data-bench-readout class="tabular-nums text-neutral-800 dark:text-neutral-200 truncate">smooth - k=140 - {stop_0} - x=14.0</span>
                            </div>
                        </div>
                    </figure>
                </div>
            </div>

            <!-- Concise Core Production Experience Highlights -->
            <div class="mt-12 grid grid-cols-1 md:grid-cols-3 gap-5">
                <div data-reveal="up" style="--delay: 40ms" class="rounded-2xl border border-black/10 dark:border-white/12 bg-white dark:bg-[#111114] p-5 space-y-2">
                    <p data-copy="bench.exp1_tag" class="text-[10px] font-mono uppercase tracking-[0.16em] text-neutral-600 dark:text-neutral-400">{exp1_tag}</p>
                    <h3 data-copy="bench.exp1_title" class="text-base font-bold tracking-tight text-neutral-950 dark:text-white">{exp1_title}</h3>
                    <p data-copy-lines="bench.exp1_desc" class="text-xs text-neutral-600 dark:text-neutral-400 leading-relaxed">{exp1_desc}</p>
                </div>
                <div data-reveal="up" style="--delay: 100ms" class="rounded-2xl border border-black/10 dark:border-white/12 bg-white dark:bg-[#111114] p-5 space-y-2">
                    <p data-copy="bench.exp2_tag" class="text-[10px] font-mono uppercase tracking-[0.16em] text-neutral-600 dark:text-neutral-400">{exp2_tag}</p>
                    <h3 data-copy="bench.exp2_title" class="text-base font-bold tracking-tight text-neutral-950 dark:text-white">{exp2_title}</h3>
                    <p data-copy-lines="bench.exp2_desc" class="text-xs text-neutral-600 dark:text-neutral-400 leading-relaxed">{exp2_desc}</p>
                </div>
                <div data-reveal="up" style="--delay: 160ms" class="rounded-2xl border border-black/10 dark:border-white/12 bg-white dark:bg-[#111114] p-5 space-y-2">
                    <p data-copy="bench.exp3_tag" class="text-[10px] font-mono uppercase tracking-[0.16em] text-neutral-600 dark:text-neutral-400">{exp3_tag}</p>
                    <h3 data-copy="bench.exp3_title" class="text-base font-bold tracking-tight text-neutral-950 dark:text-white">{exp3_title}</h3>
                    <p data-copy-lines="bench.exp3_desc" class="text-xs text-neutral-600 dark:text-neutral-400 leading-relaxed">{exp3_desc}</p>
                </div>
            </div>
        </section>
        "###,
        heading = copy.esc_lines("bench.heading"),
        subtitle = copy.esc_lines("bench.subtitle"),
        physics_label = copy.esc("bench.physics_label"),
        preset_buttons = preset_buttons,
        station_label = copy.esc("bench.station_label"),
        stop_buttons = stop_buttons,
        skill_0 = copy.esc("bench.skill_0"),
        plate_fig = copy.esc("bench.plate_fig"),
        plate_title = copy.esc("bench.plate_title"),
        bench_svg = BENCH_SVG,
        plate_hint = copy.esc("bench.plate_hint"),
        stop_0 = copy.esc("tab.stop_0"),
        exp1_tag = copy.esc("bench.exp1_tag"),
        exp1_title = copy.esc("bench.exp1_title"),
        exp1_desc = copy.esc_lines("bench.exp1_desc"),
        exp2_tag = copy.esc("bench.exp2_tag"),
        exp2_title = copy.esc("bench.exp2_title"),
        exp2_desc = copy.esc_lines("bench.exp2_desc"),
        exp3_tag = copy.esc("bench.exp3_tag"),
        exp3_title = copy.esc("bench.exp3_title"),
        exp3_desc = copy.esc_lines("bench.exp3_desc"),
    )
}
