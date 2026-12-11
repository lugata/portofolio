// src/pages/home_sections/credentials.rs
// Academic publication (DOI 10.53567/spirit.v15i1.279), official Google Play Academy quote,
// and verifiable certificates/awards panel with HTTPS credential verification links.

use crate::layouts::seo::{GOOGLE_DEV_PROFILE_URL, PRESS_GOOGLE_BLOG_URL, PRESS_RADAR_BROMO_URL};
use crate::models::{escape_html, SiteCopy};

fn render_cert_card(idx: usize, copy: &SiteCopy) -> Option<String> {
    let title_key = format!("cred.c{idx}_title");
    if copy.get(&title_key).trim().is_empty() {
        return None;
    }
    let issuer_key = format!("cred.c{idx}_issuer");
    let meta_key = format!("cred.c{idx}_meta");
    let url_key = format!("cred.c{idx}_url");

    let title = copy.esc(&title_key);
    let issuer = copy.esc(&issuer_key);
    let meta = copy.esc(&meta_key);

    let action_html = match copy.safe_https_url(&url_key) {
        Some(url) => {
            let safe_href = escape_html(&url);
            // proa-perf-ok: pre-escaped static credential verification anchor template
            format!(
                r###"<a href="{safe_href}" target="_blank" rel="noopener noreferrer" data-cert-verify="{idx}" aria-label="Verify {title} credential" class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 text-[11px] font-semibold hover:opacity-85 transition-opacity no-underline shrink-0">Verify Credential <span aria-hidden="true">&nearr;</span></a>"###
            )
        }
        None => {
            // proa-perf-ok: static verified public record badge template
            r###"<span class="inline-flex items-center px-2.5 py-1 rounded-full border border-black/15 dark:border-white/15 text-[10px] font-mono text-neutral-600 dark:text-neutral-400 shrink-0">Verified Public Record</span>"###.to_string()
        }
    };

    // proa-perf-ok: pre-escaped static credential card template
    Some(format!(
        r###"
        <article data-reveal="up" style="--delay: {delay}ms" class="rounded-2xl border border-black/10 dark:border-white/12 bg-white dark:bg-[#111114] p-5 flex flex-col justify-between gap-4">
            <div class="space-y-1.5">
                <p data-copy="{issuer_key}" class="text-[11px] font-mono uppercase tracking-[0.12em] text-neutral-600 dark:text-neutral-400">{issuer}</p>
                <h3 data-copy="{title_key}" class="text-base font-bold tracking-[-0.02em] text-neutral-950 dark:text-white leading-snug">{title}</h3>
                <p data-copy="{meta_key}" class="text-xs text-neutral-600 dark:text-neutral-400 leading-relaxed">{meta}</p>
            </div>
            <div class="pt-3 border-t border-black/10 dark:border-white/10 flex items-center justify-between gap-3">
                <span class="font-mono text-[10px] uppercase tracking-[0.14em] text-neutral-600 dark:text-neutral-400">#{idx:02} // Credential</span>
                {action_html}
            </div>
        </article>
        "###,
        delay = idx * 45,
    ))
}

pub fn render_with_copy(copy: &SiteCopy) -> String {
    let heading = copy.esc_lines("cred.heading");
    let subtitle = copy.esc("cred.subtitle");
    let paper_badge = copy.esc("cred.paper_badge");
    let paper_title = copy.esc("cred.paper_title");
    let paper_authors = copy.esc("cred.paper_authors");
    let paper_summary = copy.esc_lines("cred.paper_summary");
    let paper_doi = copy.esc("cred.paper_doi");
    let quote_source = copy.esc("cred.quote_source");
    let quote_text = copy.esc_lines("cred.quote_text");
    let quote_author = copy.esc("cred.quote_author");

    let scholar_link = copy
        .safe_https_url("social.scholar_url")
        .map(|u| {
            let href = escape_html(&u);
            // proa-perf-ok: pre-escaped static scholar verification anchor
            format!(
                r###"<a href="{href}" target="_blank" rel="noopener noreferrer" class="px-3.5 py-1.5 rounded-full border border-black/15 dark:border-white/15 text-xs font-medium text-neutral-800 dark:text-neutral-200 hover:bg-neutral-950 hover:text-white dark:hover:bg-white dark:hover:text-neutral-950 transition-colors no-underline">Google Scholar &nearr;</a>"###
            )
        })
        .unwrap_or_default();

    let linkedin_link = copy
        .safe_https_url("social.linkedin_url")
        .map(|u| {
            let href = escape_html(&u);
            // proa-perf-ok: pre-escaped static linkedin anchor
            format!(
                r###"<a href="{href}" target="_blank" rel="noopener noreferrer" aria-label="LinkedIn profile" class="px-3.5 py-1.5 rounded-full border border-black/15 dark:border-white/15 text-xs font-medium text-neutral-800 dark:text-neutral-200 hover:bg-neutral-950 hover:text-white dark:hover:bg-white dark:hover:text-neutral-950 transition-colors no-underline">LinkedIn <span aria-hidden="true">&nearr;</span></a>"###
            )
        })
        .unwrap_or_default();

    let paper_verify_btn = copy
        .safe_https_url("cred.paper_url")
        .map(|u| {
            let href = escape_html(&u);
            // proa-perf-ok: pre-escaped static DOI verification anchor
            format!(
                r###"<a href="{href}" target="_blank" rel="noopener noreferrer" data-research-doi-link class="inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-full bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 text-[11px] font-semibold hover:opacity-85 transition-opacity no-underline shrink-0">Verify DOI &nearr;</a>"###
            )
        })
        .unwrap_or_default();

    let cert_cards: String = (1..=6).filter_map(|i| render_cert_card(i, copy)).collect();

    // proa-perf-ok: pre-escaped static research & credentials section template
    format!(
        r###"
        <section id="credentials" data-credentials-section class="w-full max-w-[1120px] mx-auto px-5 sm:px-8 pt-10 pb-16 sm:pt-14 sm:pb-24">
            <div data-reveal="rule" class="h-px w-full bg-black/10 dark:bg-white/15 mb-12"></div>

            <div class="flex flex-col sm:flex-row sm:items-end justify-between gap-4 mb-10">
                <div>
                    <h2 class="text-4xl sm:text-5xl font-bold tracking-[-0.035em] text-neutral-950 dark:text-white leading-none" data-reveal="line">
                        <span class="reveal-line-inner" data-copy-lines="cred.heading">{heading}</span>
                    </h2>
                    <p data-reveal="up" data-copy="cred.subtitle" style="--delay: 70ms" class="text-xs sm:text-sm text-neutral-600 dark:text-neutral-400 mt-3 leading-relaxed">
                        {subtitle}
                    </p>
                </div>
                <div class="flex flex-wrap items-center gap-2 shrink-0">
                    {scholar_link}
                    {linkedin_link}
                    <a href="{GOOGLE_DEV_PROFILE_URL}" target="_blank" rel="noopener noreferrer" aria-label="Google Developers profile" class="px-3.5 py-1.5 rounded-full border border-black/15 dark:border-white/15 text-xs font-medium text-neutral-800 dark:text-neutral-200 hover:bg-neutral-950 hover:text-white dark:hover:bg-white dark:hover:text-neutral-950 transition-colors no-underline">Google Developers <span aria-hidden="true">&nearr;</span></a>
                </div>
            </div>

            <div class="grid grid-cols-1 lg:grid-cols-12 gap-6">
                <article data-reveal="up" style="--delay: 40ms" class="lg:col-span-7 rounded-2xl border border-black/10 dark:border-white/12 bg-white dark:bg-[#111114] p-6 sm:p-7 flex flex-col justify-between gap-5">
                    <div class="space-y-3">
                        <p data-copy="cred.paper_badge" class="text-[11px] font-mono uppercase tracking-[0.14em] text-neutral-600 dark:text-neutral-400">{paper_badge}</p>
                        <h3 lang="id" data-copy-lines="cred.paper_title" class="text-lg sm:text-xl font-bold tracking-[-0.025em] text-neutral-950 dark:text-white leading-snug">{paper_title}</h3>
                        <p data-copy="cred.paper_authors" class="text-xs font-medium text-neutral-700 dark:text-neutral-300">{paper_authors}</p>
                        <p data-copy-lines="cred.paper_summary" class="text-xs text-neutral-600 dark:text-neutral-400 leading-relaxed">{paper_summary}</p>
                    </div>
                    <div class="pt-4 border-t border-black/10 dark:border-white/10 flex flex-wrap items-center justify-between gap-3">
                        <span data-copy="cred.paper_doi" class="px-2.5 py-1 rounded-md border border-black/15 dark:border-white/15 font-mono text-[11px] text-neutral-700 dark:text-neutral-300">{paper_doi}</span>
                        {paper_verify_btn}
                    </div>
                </article>

                <blockquote lang="id" data-reveal="up" style="--delay: 90ms" class="lg:col-span-5 rounded-2xl border border-black/10 dark:border-white/12 bg-white dark:bg-[#111114] p-6 sm:p-7 flex flex-col justify-between gap-5 m-0">
                    <div class="space-y-3">
                        <p lang="en" data-copy="cred.quote_source" class="text-[11px] font-mono uppercase tracking-[0.14em] text-neutral-600 dark:text-neutral-400">{quote_source}</p>
                        <p data-copy-lines="cred.quote_text" class="text-sm sm:text-[15px] italic text-neutral-900 dark:text-neutral-100 leading-relaxed">
                            &ldquo;{quote_text}&rdquo;
                        </p>
                    </div>
                    <footer class="pt-4 border-t border-black/10 dark:border-white/10 flex flex-wrap items-center justify-between gap-2 text-xs font-medium text-neutral-700 dark:text-neutral-300">
                        <span>- <span data-copy="cred.quote_author">{quote_author}</span></span>
                        <a lang="en" href="{PRESS_GOOGLE_BLOG_URL}" target="_blank" rel="noopener noreferrer" class="font-mono text-[11px] underline underline-offset-4 hover:text-neutral-950 dark:hover:text-white">Google Blog <span aria-hidden="true">&nearr;</span></a>
                    </footer>
                </blockquote>
            </div>

            <div class="grid grid-cols-1 md:grid-cols-2 gap-4 mt-6">
                {cert_cards}
            </div>

            <div data-reveal="up" style="--delay: 140ms" class="mt-6 rounded-2xl border border-black/10 dark:border-white/12 bg-white dark:bg-[#111114] p-5 flex flex-col sm:flex-row sm:items-center justify-between gap-4">
                <div class="space-y-1">
                    <p class="text-[11px] font-mono uppercase tracking-[0.14em] text-neutral-600 dark:text-neutral-400">Public Press &amp; Academic Recognition</p>
                    <p class="text-xs text-neutral-700 dark:text-neutral-300">Verified articles featuring Dauw Bastha Fiastat Lugata (Wisudawan Terbaik ITB Yadika Pasuruan &amp; Google Play Academy Alumni).</p>
                </div>
                <div class="flex flex-wrap items-center gap-2 shrink-0">
                    <a href="{PRESS_GOOGLE_BLOG_URL}" target="_blank" rel="noopener noreferrer" class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full border border-black/15 dark:border-white/15 text-[11px] font-medium text-neutral-800 dark:text-neutral-200 hover:bg-neutral-950 hover:text-white dark:hover:bg-white dark:hover:text-neutral-950 transition-colors no-underline">Google Indonesia Blog <span aria-hidden="true">&nearr;</span></a>
                    <a href="{PRESS_RADAR_BROMO_URL}" target="_blank" rel="noopener noreferrer" class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full border border-black/15 dark:border-white/15 text-[11px] font-medium text-neutral-800 dark:text-neutral-200 hover:bg-neutral-950 hover:text-white dark:hover:bg-white dark:hover:text-neutral-950 transition-colors no-underline">Radar Bromo (Jawa Pos) <span aria-hidden="true">&nearr;</span></a>
                </div>
            </div>
        </section>
        "###
    )
}
