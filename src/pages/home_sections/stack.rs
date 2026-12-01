// src/apps/home/stack.rs
// UI 4: Stepped 3-Column Tech Stack grounded in real local builds.

use crate::models::escape_html;
use crate::models::SiteCopy;

fn render_column(copy: &SiteCopy, idx: usize, delay_ms: u16, col_offset: &str) -> String {
    let title_key = format!("stack.col{idx}_title");
    let desc_key = format!("stack.col{idx}_desc");
    let tags_key = format!("stack.col{idx}_tags");
    let title = copy.esc(&title_key);
    let summary = copy.esc(&desc_key);
    let pills: String = copy
        .get(&tags_key)
        .split(',')
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(|token| {
            let (name, primary) = match token.strip_suffix('*') {
                Some(stripped) => (stripped.trim(), true),
                None => (token, false),
            };
            let safe_name = escape_html(name);
            let cls = if primary {
                "px-3 py-1 rounded-md text-xs font-medium bg-neutral-950 text-white dark:bg-white dark:text-neutral-950"
            } else {
                "px-3 py-1 rounded-md text-xs font-medium border border-black/15 dark:border-white/15 text-neutral-800 dark:text-neutral-200"
            };
            // proa-perf-ok: pre-escaped static stack pill template
            format!(r###"<span class="{cls}">{safe_name}</span>"###)
        })
        .collect();

    // proa-perf-ok: pre-escaped static stack column template
    format!(
        r###"
        <div data-stack-col class="will-change-transform {col_offset}">
            <div data-reveal="up" style="--delay: {delay_ms}ms" class="pt-5 border-t border-black/15 dark:border-white/15">
                <h3 data-copy="{title_key}" class="text-xl font-bold tracking-[-0.02em] text-neutral-950 dark:text-white leading-snug mb-1.5">
                    {title}
                </h3>
                <p data-copy="{desc_key}" class="text-xs text-neutral-600 dark:text-neutral-400 leading-relaxed mb-5">
                    {summary}
                </p>
                <div class="flex flex-wrap gap-2" data-stack-pills="{tags_key}">{pills}</div>
            </div>
        </div>
        "###
    )
}

pub fn render_with_copy(copy: &SiteCopy) -> String {
    let cols: String = [
        (1usize, 30u16, ""),
        (2usize, 90u16, "lg:mt-8"),
        (3usize, 150u16, "lg:mt-16"),
        (4usize, 210u16, "lg:mt-24"),
    ]
    .into_iter()
    .map(|(idx, d, o)| render_column(copy, idx, d, o))
    .collect();

    let heading = copy.esc("stack.heading");
    let subtitle = copy.esc("stack.subtitle");

    // proa-perf-ok: pre-escaped static tech stack section template
    format!(
        r###"
        <section id="skills" class="w-full max-w-[1120px] mx-auto px-5 sm:px-8 pt-10 pb-16 sm:pt-14 sm:pb-24">
            <div data-reveal="rule" class="h-px w-full bg-black/10 dark:bg-white/15 mb-12"></div>
            <div class="flex flex-col sm:flex-row sm:items-end justify-between gap-4 mb-14">
                <h2 class="text-4xl sm:text-5xl font-bold tracking-[-0.035em] text-neutral-950 dark:text-white leading-none" data-reveal="line">
                    <span class="reveal-line-inner" data-copy="stack.heading">{heading}</span>
                </h2>
                <p data-reveal="up" data-copy="stack.subtitle" style="--delay: 70ms" class="text-xs sm:text-sm text-neutral-600 dark:text-neutral-400 sm:text-right">
                    {subtitle}
                </p>
            </div>
            <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-8 items-start">
                {cols}
            </div>
        </section>
        "###
    )
}
