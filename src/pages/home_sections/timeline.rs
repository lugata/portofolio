// src/apps/home/timeline.rs
// UI 5: Scroll-drawn sine-wave milestones tied to real local projects.

use crate::models::SiteCopy;

fn render_item(copy: &SiteCopy, pk: &str, rk: &str, fk: &str, dk: &str, primary: bool) -> String {
    let dot_cls = if primary {
        "bg-neutral-950 dark:bg-white"
    } else {
        "bg-neutral-500 dark:bg-neutral-500"
    };
    let period = copy.esc(pk);
    let role = copy.esc(rk);
    let focus = copy.esc(fk);
    let summary = copy.esc_lines(dk);
    // proa-perf-ok: pre-escaped static timeline item template
    format!(
        r###"
        <div class="exp-item relative md:text-center">
            <span class="md:hidden absolute -left-[30px] top-1.5 w-2.5 h-2.5 rounded-full {dot_cls}"></span>
            <p data-copy="{pk}" class="text-[11px] font-mono text-neutral-500 dark:text-neutral-400 mb-2">{period}</p>
            <h3 data-copy="{rk}" class="text-lg font-bold tracking-[-0.02em] text-neutral-950 dark:text-white leading-snug mb-1">{role}</h3>
            <p data-copy="{fk}" class="text-xs font-medium text-neutral-700 dark:text-neutral-300 mb-2">{focus}</p>
            <p data-copy-lines="{dk}" class="text-xs text-neutral-600 dark:text-neutral-400 leading-relaxed">{summary}</p>
        </div>
        "###
    )
}

pub fn render_with_copy(copy: &SiteCopy) -> String {
    let items: String = [
        (
            "track.m1_period",
            "track.m1_role",
            "track.m1_focus",
            "track.m1_desc",
            true,
        ),
        (
            "track.m2_period",
            "track.m2_role",
            "track.m2_focus",
            "track.m2_desc",
            false,
        ),
        (
            "track.m3_period",
            "track.m3_role",
            "track.m3_focus",
            "track.m3_desc",
            false,
        ),
        (
            "track.m4_period",
            "track.m4_role",
            "track.m4_focus",
            "track.m4_desc",
            false,
        ),
    ]
    .into_iter()
    .map(|(pk, rk, fk, dk, primary)| render_item(copy, pk, rk, fk, dk, primary))
    .collect();

    let heading = copy.esc("track.heading");
    let subtitle = copy.esc("track.subtitle");

    // proa-perf-ok: pre-escaped static timeline section template
    format!(
        r###"
        <section id="experience" data-wave-timeline class="w-full max-w-[1120px] mx-auto px-5 sm:px-8 pt-10 pb-16 sm:pt-14 sm:pb-24">
            <div data-reveal="rule" class="h-px w-full bg-black/10 dark:bg-white/15 mb-12"></div>
            <div class="flex flex-col sm:flex-row sm:items-end justify-between gap-4 mb-12">
                <h2 class="text-4xl sm:text-5xl font-bold tracking-[-0.035em] text-neutral-950 dark:text-white leading-none" data-reveal="line">
                    <span class="reveal-line-inner" data-copy="track.heading">{heading}</span>
                </h2>
                <p data-reveal="up" data-copy="track.subtitle" style="--delay: 70ms" class="text-xs sm:text-sm text-neutral-600 dark:text-neutral-400 sm:text-right">
                    {subtitle}
                </p>
            </div>

            <div class="hidden md:block w-full mb-4" aria-hidden="true">
                <svg viewBox="0 0 1000 104" class="w-full h-auto block overflow-visible" fill="none" xmlns="http://www.w3.org/2000/svg">
                    <path d="M 18 56 C 58 24, 82 24, 115 24 C 195 24, 290 82, 372 82 C 454 82, 546 24, 628 24 C 710 24, 805 82, 885 82 C 925 82, 955 68, 982 50" class="exp-wave-track stroke-black/15 dark:stroke-white/15" stroke-width="2" stroke-linecap="round"/>
                    <path id="experience-wave-progress" d="M 18 56 C 58 24, 82 24, 115 24 C 195 24, 290 82, 372 82 C 454 82, 546 24, 628 24 C 710 24, 805 82, 885 82 C 925 82, 955 68, 982 50" class="stroke-neutral-950 dark:stroke-white" stroke-width="2.6" stroke-linecap="round"/>
                    <line x1="115" y1="30" x2="115" y2="104" class="exp-node-stem" stroke-width="1.5" stroke-dasharray="3 3"/>
                    <line x1="372" y1="88" x2="372" y2="104" class="exp-node-stem" stroke-width="1.5" stroke-dasharray="3 3"/>
                    <line x1="628" y1="30" x2="628" y2="104" class="exp-node-stem" stroke-width="1.5" stroke-dasharray="3 3"/>
                    <line x1="885" y1="88" x2="885" y2="104" class="exp-node-stem" stroke-width="1.5" stroke-dasharray="3 3"/>
                    <circle cx="115" cy="24" r="6" class="exp-node-dot fill-[#f7f7f5] dark:fill-[#08080a] stroke-neutral-950 dark:stroke-white" stroke-width="2.5"/>
                    <circle cx="372" cy="82" r="6" class="exp-node-dot fill-[#f7f7f5] dark:fill-[#08080a] stroke-neutral-950 dark:stroke-white" stroke-width="2.5"/>
                    <circle cx="628" cy="24" r="6" class="exp-node-dot fill-[#f7f7f5] dark:fill-[#08080a] stroke-neutral-950 dark:stroke-white" stroke-width="2.5"/>
                    <circle cx="885" cy="82" r="6" class="exp-node-dot fill-[#f7f7f5] dark:fill-[#08080a] stroke-neutral-950 dark:stroke-white" stroke-width="2.5"/>
                </svg>
            </div>

            <div class="relative border-l border-black/15 dark:border-white/15 pl-6 space-y-8 md:border-l-0 md:pl-0 md:space-y-0 md:grid md:grid-cols-4 md:gap-7">
                <span id="experience-mobile-rail" aria-hidden="true" class="md:hidden absolute -left-px top-0 bottom-0 w-[2px] bg-neutral-950 dark:bg-white"></span>
                {items}
            </div>
        </section>
        "###
    )
}
