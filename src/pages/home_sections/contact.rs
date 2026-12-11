// src/apps/home/contact.rs
// UI 6: Minimal Contact section + compact floating Quick-Ask drawer.

use crate::layouts::seo::{
    DEFAULT_GITHUB_URL, DEFAULT_LINKEDIN_URL, DEFAULT_SCHOLAR_URL, GOOGLE_DEV_PROFILE_URL,
};
use crate::models::{escape_html, SiteCopy};

const FORM_FIELD_CLASS: &str = "w-full rounded-xl bg-white dark:bg-[#111114] border border-black/15 dark:border-white/15 px-3.5 py-2.5 text-sm text-neutral-950 dark:text-white placeholder:text-neutral-600 dark:placeholder:text-neutral-400 focus:outline-none focus:border-neutral-950 dark:focus:border-white focus-visible:ring-2 focus-visible:ring-neutral-950 dark:focus-visible:ring-white transition-colors";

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

pub fn render_with_copy(copy: &SiteCopy) -> String {
    let presets: String = [
        ("banking", "tab.ask_banking"),
        ("doc", "tab.ask_doc"),
        ("projects", "tab.ask_projects"),
        ("stack", "tab.ask_stack"),
        ("contact", "tab.ask_contact"),
    ]
    .into_iter()
    .map(|(key, copy_key)| {
        let label = copy.esc(copy_key);
        // proa-perf-ok: pre-escaped static quick-ask preset button template
        format!(
            r###"<button type="button" data-copy="{copy_key}" onclick="askPreset('{key}')" class="px-2.5 py-1 rounded-full border border-black/15 dark:border-white/15 text-[11px] hover:bg-black/[0.05] dark:hover:bg-white/[0.08] transition-colors cursor-pointer">{label}</button>"###
        )
    })
    .collect();

    let contact_email = copy.esc("contact.email");
    let wa_href = format_wa_href(copy.get("contact.whatsapp"));
    let github_url = escape_html(
        &copy
            .safe_https_url("social.github_url")
            .unwrap_or_else(|| DEFAULT_GITHUB_URL.to_string()),
    );
    let linkedin_url = escape_html(
        &copy
            .safe_https_url("social.linkedin_url")
            .unwrap_or_else(|| DEFAULT_LINKEDIN_URL.to_string()),
    );
    let scholar_url = escape_html(
        &copy
            .safe_https_url("social.scholar_url")
            .unwrap_or_else(|| DEFAULT_SCHOLAR_URL.to_string()),
    );

    // proa-perf-ok: pre-escaped static contact section template
    format!(
        r###"
        <section id="contact" class="w-full max-w-[1120px] mx-auto px-5 sm:px-8 pt-10 pb-16 sm:pt-14 sm:pb-20">
            <div data-reveal="rule" class="h-px w-full bg-black/10 dark:bg-white/15 mb-12"></div>
            <div class="grid grid-cols-1 md:grid-cols-12 gap-12 items-start">
                <div class="md:col-span-5 space-y-6">
                    <div>
                        <h2 class="text-4xl sm:text-5xl font-bold tracking-[-0.035em] text-neutral-950 dark:text-white leading-none" data-reveal="line">
                            <span class="reveal-line-inner" data-copy="contact.heading">{heading}</span>
                        </h2>
                        <p data-reveal="up" data-copy="contact.subtitle" style="--delay: 70ms" class="text-sm text-neutral-600 dark:text-neutral-400 mt-3 leading-relaxed">
                            {subtitle}
                        </p>
                    </div>
                    <div data-reveal="up" style="--delay: 120ms" class="space-y-4">
                        <div class="inline-flex items-center gap-3 pb-1 border-b border-black/20 dark:border-white/20">
                            <a href="mailto:{contact_email}" data-copy-mailto="1" data-copy="contact.email" class="text-base font-medium text-neutral-950 dark:text-white no-underline hover:opacity-70 transition-opacity">{contact_email}</a>
                            <button type="button" id="copy-email-btn" data-copy="contact.copy_btn" onclick="copyContactEmail()" class="text-[11px] font-mono px-2 py-0.5 rounded bg-black/[0.06] dark:bg-white/[0.08] text-neutral-700 dark:text-neutral-300 hover:bg-black/10 dark:hover:bg-white/15 transition-colors cursor-pointer">{copy_btn}</button>
                        </div>
                        <div class="flex flex-wrap items-center gap-4 text-xs font-mono text-neutral-600 dark:text-neutral-400">
                            <a href="{wa_href}" target="_blank" rel="noopener noreferrer" data-copy-wa="1" data-copy="contact.whatsapp_label" class="hover:text-neutral-950 dark:hover:text-white transition-colors no-underline">{wa_label}</a>
                        </div>
                        <div class="flex flex-wrap items-center gap-5 text-xs font-medium text-neutral-600 dark:text-neutral-400 pt-1">
                            <a href="{github_url}" target="_blank" rel="noopener noreferrer" aria-label="GitHub profile" class="hover:text-neutral-950 dark:hover:text-white transition-colors no-underline"><span data-copy="nav.github">{nav_github}</span> <span aria-hidden="true">&nearr;</span></a>
                            <a href="{linkedin_url}" target="_blank" rel="noopener noreferrer" aria-label="LinkedIn profile" class="hover:text-neutral-950 dark:hover:text-white transition-colors no-underline"><span data-copy="nav.linkedin">{nav_linkedin}</span> <span aria-hidden="true">&nearr;</span></a>
                            <a href="{scholar_url}" target="_blank" rel="noopener noreferrer" aria-label="Google Scholar profile" class="hover:text-neutral-950 dark:hover:text-white transition-colors no-underline">Google Scholar <span aria-hidden="true">&nearr;</span></a>
                            <a href="{GOOGLE_DEV_PROFILE_URL}" target="_blank" rel="noopener noreferrer" aria-label="Google Developers profile" class="hover:text-neutral-950 dark:hover:text-white transition-colors no-underline">Google Developers <span aria-hidden="true">&nearr;</span></a>
                        </div>
                    </div>
                </div>

                <form data-reveal="up" style="--delay: 120ms" id="contact-form" class="md:col-span-7 space-y-4" onsubmit="handleContactSubmit(event)">
                    <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
                        <div>
                            <label for="contact-name" data-copy="contact.label_name" class="block text-xs font-medium text-neutral-700 dark:text-neutral-300 mb-1.5">{label_name}</label>
                            <input id="contact-name" name="name" type="text" data-copy-placeholder="contact.ph_name" placeholder="{ph_name}" required class="{field_class}">
                        </div>
                        <div>
                            <label for="contact-email" data-copy="contact.label_email" class="block text-xs font-medium text-neutral-700 dark:text-neutral-300 mb-1.5">{label_email}</label>
                            <input id="contact-email" name="email" type="email" data-copy-placeholder="contact.ph_email" placeholder="{ph_email}" required class="{field_class}">
                        </div>
                    </div>
                    <div>
                        <label for="contact-msg" data-copy="contact.label_msg" class="block text-xs font-medium text-neutral-700 dark:text-neutral-300 mb-1.5">{label_msg}</label>
                        <textarea id="contact-msg" name="message" rows="3" data-copy-placeholder="contact.ph_msg" placeholder="{ph_msg}" required class="{field_class} resize-y"></textarea>
                    </div>
                    <div class="flex items-center justify-between gap-4 flex-wrap">
                        <button type="submit" class="inline-flex items-center gap-2 px-6 py-2.5 rounded-full bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 text-xs font-semibold hover:opacity-85 active:scale-95 transition-all cursor-pointer">
                            <span data-copy="contact.submit_btn">{submit_btn}</span>
                            <span aria-hidden="true">&rarr;</span>
                        </button>
                        <p id="contact-status" class="text-xs text-neutral-600 dark:text-neutral-400" aria-live="polite"></p>
                    </div>
                </form>
            </div>
        </section>

        <!-- Compact Quick-Ask Drawer -->
        <div id="assistant-widget" class="fixed bottom-3 right-3 sm:bottom-5 sm:right-5 z-40">
            <button type="button" id="assistant-toggle-btn" onclick="toggleAssistant()" aria-expanded="false" aria-controls="assistant-drawer" class="h-10 px-4 rounded-full bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 border border-black/15 dark:border-white/15 shadow-[0_12px_32px_-8px_rgba(0,0,0,0.45)] flex items-center gap-2 text-xs font-medium hover:opacity-90 active:scale-95 transition-all cursor-pointer">
                <span class="w-1.5 h-1.5 rounded-full bg-current"></span>
                <span data-copy="ask.toggle_label">{ask_toggle}</span>
            </button>

            <div id="assistant-drawer" class="hidden absolute bottom-12 right-0 w-[min(calc(100vw-1.5rem),320px)] sm:w-[376px] max-h-[calc(100dvh-5rem)] flex flex-col rounded-2xl bg-white dark:bg-[#111114] text-neutral-950 dark:text-white border border-black/15 dark:border-white/15 shadow-[0_24px_60px_-14px_rgba(0,0,0,0.45)] overflow-hidden">
                <div class="flex items-center justify-between gap-2 px-4 py-3 border-b border-black/10 dark:border-white/10">
                    <div class="flex items-center gap-2 min-w-0">
                        <p data-copy="ask.drawer_title" class="text-xs font-semibold truncate">{ask_title}</p>
                        <span id="assistant-engine-badge" class="px-2 py-0.5 rounded-full bg-black/[0.06] dark:bg-white/[0.1] font-mono text-[10px] text-neutral-600 dark:text-neutral-300 shrink-0">Rust WASM</span>
                    </div>
                    <div class="flex items-center gap-1 shrink-0">
                        <button type="button" onclick="clearAssistantChat()" aria-label="Clear conversation" class="px-2 py-1 rounded-full text-[10px] font-mono text-neutral-500 hover:text-neutral-950 dark:hover:text-white hover:bg-black/[0.06] dark:hover:bg-white/[0.08] transition-colors cursor-pointer">Clear</button>
                        <button type="button" onclick="toggleAssistant(false)" aria-label="Close assistant" class="w-6 h-6 rounded-full flex items-center justify-center text-neutral-500 hover:text-neutral-950 dark:hover:text-white hover:bg-black/[0.06] dark:hover:bg-white/[0.08] text-xs transition-colors cursor-pointer">&times;</button>
                    </div>
                </div>
                <div id="assistant-llm-status" class="hidden px-4 py-1.5 text-[10px] font-mono text-neutral-500 dark:text-neutral-400 border-b border-black/10 dark:border-white/10 bg-black/[0.02] dark:bg-white/[0.03]"></div>
                <div id="assistant-log" class="flex-1 min-h-0 p-4 space-y-2.5 max-h-72 overflow-y-auto text-xs leading-relaxed">
                    <p data-copy="ask.prompt" data-ask-keep="1" class="text-neutral-600 dark:text-neutral-400">{ask_prompt}</p>
                    <div data-ask-keep="1" class="flex flex-wrap gap-1.5">{presets}<button type="button" onclick="askPreset('research')" class="px-2.5 py-1 rounded-full border border-black/15 dark:border-white/15 text-[11px] hover:bg-black/[0.05] dark:hover:bg-white/[0.08] transition-colors cursor-pointer">Research</button><button type="button" onclick="askPreset('certs')" class="px-2.5 py-1 rounded-full border border-black/15 dark:border-white/15 text-[11px] hover:bg-black/[0.05] dark:hover:bg-white/[0.08] transition-colors cursor-pointer">Certificates</button></div>
                </div>
                <form onsubmit="handleAssistantInput(event)" class="p-2.5 border-t border-black/10 dark:border-white/10 flex items-center gap-2">
                    <label for="assistant-input" class="sr-only">Ask about Dauw Bastha Fiastat Lugata</label>
                    <input id="assistant-input" type="text" data-copy-placeholder="ask.input_ph" placeholder="{ask_ph}" class="flex-1 bg-black/[0.04] dark:bg-white/[0.06] rounded-full px-3 py-1.5 text-xs focus:outline-none focus-visible:ring-2 focus-visible:ring-neutral-950 dark:focus-visible:ring-white text-neutral-950 dark:text-white placeholder:text-neutral-600 dark:placeholder:text-neutral-400">
                    <button id="assistant-send-btn" type="submit" aria-label="Send question" class="w-7 h-7 rounded-full bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 flex items-center justify-center text-xs shrink-0 hover:opacity-85 cursor-pointer">&rarr;</button>
                </form>
            </div>
        </div>
        "###,
        field_class = FORM_FIELD_CLASS,
        heading = copy.esc("contact.heading"),
        subtitle = copy.esc("contact.subtitle"),
        copy_btn = copy.esc("contact.copy_btn"),
        wa_label = copy.esc("contact.whatsapp_label"),
        nav_github = copy.esc("nav.github"),
        nav_linkedin = copy.esc("nav.linkedin"),
        label_name = copy.esc("contact.label_name"),
        ph_name = copy.esc("contact.ph_name"),
        label_email = copy.esc("contact.label_email"),
        ph_email = copy.esc("contact.ph_email"),
        label_msg = copy.esc("contact.label_msg"),
        ph_msg = copy.esc("contact.ph_msg"),
        submit_btn = copy.esc("contact.submit_btn"),
        ask_toggle = copy.esc("ask.toggle_label"),
        ask_title = copy.esc("ask.drawer_title"),
        ask_prompt = copy.esc("ask.prompt"),
        ask_ph = copy.esc("ask.input_ph"),
        presets = presets,
    )
}
