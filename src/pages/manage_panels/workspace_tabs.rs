// src/apps/studio/views/workspace_tabs.rs
// Top Studio header strip + workspace section filter tabs for `/manage`.

use crate::models::SiteCopy;

pub fn render(copy: &SiteCopy) -> String {
    let manage_eyebrow = copy.esc("manage.eyebrow");
    let manage_heading = copy.esc("manage.heading");
    let workspace_tabs: String = [
        ("all", "tab.manage_all"),
        ("inbox", "tab.manage_inbox"),
        ("analytics", "tab.manage_analytics"),
        ("motion", "tab.manage_motion"),
        ("theme", "tab.manage_theme"),
        ("texts", "tab.manage_texts"),
        ("projects", "tab.manage_projects"),
        ("media", "tab.manage_media"),
    ]
    .into_iter()
    .map(|(slug, key)| {
        let active = slug == "all";
        let label = copy.esc(key);
        let cls = if active {
            "manage-workspace-tab is-active px-3.5 py-1.5 rounded-full text-xs font-medium bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 cursor-pointer transition-all inline-flex items-center"
        } else {
            "manage-workspace-tab px-3.5 py-1.5 rounded-full text-xs font-medium border border-black/15 dark:border-white/15 text-neutral-700 dark:text-neutral-300 hover:border-black/40 dark:hover:border-white/40 cursor-pointer transition-all inline-flex items-center"
        };
        let badge = if slug == "inbox" {
            r#"<span data-inbox-badge class="hidden ml-1.5 inline-flex items-center justify-center min-w-[18px] h-[18px] px-1 rounded-full bg-red-500 text-white text-[10px] font-mono font-bold leading-none">0</span>"#
        } else {
            ""
        };
        // proa-perf-ok: pre-escaped static workspace tab template
        format!(
            r###"<button type="button" role="tab" aria-selected="{active}" data-manage-tab="{slug}" onclick="switchManageTab('{slug}')" class="{cls}"><span data-copy="{key}">{label}</span>{badge}</button>"###
        )
    })
    .collect();

    // proa-perf-ok: pre-escaped static workspace header template
    format!(
        r###"
        <div class="flex flex-col sm:flex-row sm:items-end justify-between gap-4 pb-6 border-b border-black/10 dark:border-white/10">
            <div>
                <p data-copy="manage.eyebrow" class="text-[11px] font-mono uppercase tracking-[0.18em] text-neutral-500 mb-2">{manage_eyebrow}</p>
                <h1 data-copy="manage.heading" class="text-3xl sm:text-5xl font-bold tracking-[-0.035em] text-neutral-950 dark:text-white leading-none">
                    {manage_heading}
                </h1>
            </div>
            <div class="flex items-center gap-2.5 flex-wrap">
                <button type="button" id="manage-inbox-notif" data-inbox-notif onclick="switchManageTab('inbox')" class="hidden inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-red-500/12 border border-red-500/35 text-red-600 dark:text-red-400 text-xs font-mono font-semibold hover:bg-red-500/20 cursor-pointer transition-colors"><span class="w-1.5 h-1.5 rounded-full bg-red-500 animate-pulse"></span><span data-inbox-notif-text>0 pesan baru</span></button>
                <span data-studio-status class="text-xs font-mono text-neutral-500 px-3 py-1 rounded-full bg-black/[0.04] dark:bg-white/[0.06]">Root Session</span>
                <button type="button" onclick="resetStudioConfig()" class="px-3.5 py-1.5 rounded-full border border-black/15 dark:border-white/15 text-xs font-medium hover:opacity-75 cursor-pointer">Reset Defaults</button>
                <button type="button" onclick="handleRootLogout()" class="px-3.5 py-1.5 rounded-full border border-red-500/30 text-red-600 dark:text-red-400 text-xs font-mono hover:bg-red-500/10 cursor-pointer">Logout root</button>
                <a href="/" class="px-3.5 py-1.5 rounded-full bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 text-xs font-semibold no-underline hover:opacity-85">View Site &nearr;</a>
            </div>
        </div>

        <!-- Workspace Filter Tabs -->
        <div role="tablist" aria-label="Studio workspace sections" class="flex flex-wrap items-center gap-2">
            {workspace_tabs}
        </div>
        "###
    )
}
