// src/apps/studio/views/texts_panel.rs
// Panel 4 of `/manage`: All UI Copy & Menu Tabs Customizer (GET/POST /api/texts).

use crate::models::copy::{SiteCopy, COPY_GROUPS, COPY_SPECS};
use crate::models::escape_html;
use crate::pages::manage::INPUT_CLS;

fn render_copy_group_tabs(active_group: &str) -> String {
    let total_count = COPY_SPECS.len();
    let mut tabs: Vec<String> = COPY_GROUPS
        .iter()
        .map(|grp| {
            let count = COPY_SPECS.iter().filter(|s| s.group == grp.slug).count();
            let active = grp.slug == active_group;
            let cls = if active {
                "copy-group-tab is-active px-3 py-1.5 rounded-full text-[11px] font-medium bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 cursor-pointer transition-all"
            } else {
                "copy-group-tab px-3 py-1.5 rounded-full text-[11px] font-medium border border-black/15 dark:border-white/15 text-neutral-700 dark:text-neutral-300 hover:border-black/40 dark:hover:border-white/40 cursor-pointer transition-all"
            };
            // proa-perf-ok: pre-escaped static copy group tab template
            format!(
                r###"<button type="button" role="tab" aria-selected="{active}" data-copy-group-btn="{slug}" onclick="switchCopyGroupTab('{slug}')" class="{cls}">{label} <span class="font-mono text-[10px] opacity-60">{count}</span></button>"###,
                slug = grp.slug,
                label = escape_html(grp.label),
            )
        })
        .collect();

    // proa-perf-ok: pre-escaped static all-fields copy tab template
    tabs.push(format!(
        r###"<button type="button" role="tab" aria-selected="false" data-copy-group-btn="all" onclick="switchCopyGroupTab('all')" class="copy-group-tab px-3 py-1.5 rounded-full text-[11px] font-medium border border-black/15 dark:border-white/15 text-neutral-700 dark:text-neutral-300 hover:border-black/40 dark:hover:border-white/40 cursor-pointer transition-all">All Fields <span class="font-mono text-[10px] opacity-60">{total_count}</span></button>"###
    ));
    tabs.join("")
}

fn render_copy_editor_fields(copy: &SiteCopy, active_group: &str) -> String {
    COPY_SPECS
        .iter()
        .map(|spec| {
            let val = escape_html(copy.get(spec.key));
            let key = spec.key;
            let label = escape_html(spec.label);
            let search_haystack = escape_html(&format!(
                "{} {} {}",
                key.to_ascii_lowercase(),
                spec.label.to_ascii_lowercase(),
                copy.get(key).to_ascii_lowercase()
            ));
            let hidden_cls = if active_group == "all" || spec.group == active_group {
                ""
            } else {
                " hidden"
            };
            let span_cls = if spec.multiline { " sm:col-span-2" } else { "" };
            let control = if spec.multiline {
                // proa-perf-ok: pre-escaped static textarea template
                format!(
                    r###"<textarea rows="2" data-copy-editor="{key}" class="{INPUT_CLS} resize-y">{val}</textarea>"###
                )
            } else {
                // proa-perf-ok: pre-escaped static text input template
                format!(
                    r###"<input type="text" data-copy-editor="{key}" value="{val}" class="{INPUT_CLS}">"###
                )
            };

            // proa-perf-ok: pre-escaped static copy editor item template
            format!(
                r###"
                <div data-copy-item="1" data-copy-group="{group}" data-copy-search="{search_haystack}" class="rounded-xl border border-black/10 dark:border-white/10 bg-[#f7f7f5] dark:bg-[#0c0c0f] p-3 space-y-1.5{span_cls}{hidden_cls}">
                    <div class="flex items-center justify-between gap-2">
                        <label class="text-[11px] font-semibold text-neutral-900 dark:text-neutral-100">{label}</label>
                        <span class="text-[10px] font-mono text-neutral-500">{key}</span>
                    </div>
                    {control}
                </div>
                "###,
                group = spec.group,
            )
        })
        .collect()
}

pub fn render(copy: &SiteCopy) -> String {
    let copy_group_tabs = render_copy_group_tabs("menus");
    let copy_fields = render_copy_editor_fields(copy, "menus");

    // proa-perf-ok: pre-escaped static texts panel template
    format!(
        r###"
        <div id="manage-texts-panel" data-manage-panel="texts" class="rounded-2xl border border-black/10 dark:border-white/12 bg-white dark:bg-[#111114] p-6 space-y-5">
            <div class="flex flex-col md:flex-row md:items-center justify-between gap-4">
                <div>
                    <h2 class="text-lg font-bold tracking-tight">4. Site Texts &amp; Menu Tabs Customizer</h2>
                    <p class="text-[11px] font-mono text-neutral-500">Edit navbar drawer items, filter/station tabs, headings, stack tags, ask replies &amp; footer copy (GET/POST /api/texts)</p>
                </div>
                <div class="flex items-center gap-2 flex-wrap">
                    <input id="copy-search-input" type="search" placeholder="Search key/label..." oninput="filterCopyFields()" class="w-48 rounded-full bg-[#f7f7f5] dark:bg-[#0c0c0f] border border-black/15 dark:border-white/15 px-3 py-1.5 text-[11px] font-mono focus:outline-none">
                    <button type="button" onclick="resetSiteTextsToDb()" class="px-3 py-1.5 rounded-full border border-black/15 dark:border-white/15 text-[11px] font-medium hover:opacity-75 cursor-pointer">Reset Texts</button>
                </div>
            </div>

            <div role="tablist" aria-label="Text customization categories" class="flex flex-wrap gap-1.5">
                {copy_group_tabs}
            </div>

            <form id="manage-texts-form" onsubmit="saveSiteTextsToDb(event)" class="space-y-4">
                <div class="grid grid-cols-1 sm:grid-cols-2 gap-3 max-h-[520px] overflow-y-auto pr-1">
                    {copy_fields}
                </div>
                <div class="flex items-center justify-between gap-3 pt-2 border-t border-black/10 dark:border-white/10">
                    <a href="/api/texts" class="text-[11px] font-mono text-neutral-500 hover:underline">GET /api/texts &nearr;</a>
                    <button type="submit" class="px-5 py-2 rounded-full bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 text-xs font-semibold hover:opacity-85 cursor-pointer">Save All Texts</button>
                </div>
            </form>
        </div>
        "###
    )
}
