use crate::models::{
    escape_html, AnalyticsDashboard, AnalyticsEvent, AskChatLog, PathStat, SectionStat,
};
use crate::pages::manage::INPUT_CLS;

fn format_dwell(ms: u64) -> String {
    if ms >= 60_000 {
        let mins = ms / 60_000;
        let secs = (ms % 60_000) / 1000;
        format!("{mins}m {secs}s")
    } else if ms >= 1000 {
        format!("{:.1}s", ms as f64 / 1000.0)
    } else {
        format!("{ms}ms")
    }
}

fn short_id(raw: &str) -> String {
    let clean = raw.trim();
    if clean.len() <= 14 {
        escape_html(clean)
    } else {
        escape_html(&clean[..14])
    }
}

fn render_kpi_cell(label: &str, kpi_key: &str, value: &str, sub: &str) -> String {
    // proa-perf-ok: pre-escaped static KPI typography cell template
    format!(
        r###"<div class="rounded-xl border border-black/10 dark:border-white/10 bg-[#f7f7f5] dark:bg-[#0c0c0f] p-3.5 space-y-1">
            <p class="text-[10px] font-mono uppercase tracking-[0.12em] text-neutral-500">{label}</p>
            <p data-an-kpi="{kpi_key}" class="text-xl sm:text-2xl font-bold tracking-tight tabular-nums text-neutral-950 dark:text-white">{value}</p>
            <p data-an-sub="{kpi_key}" class="text-[10px] font-mono text-neutral-500">{sub}</p>
        </div>"###
    )
}

fn render_sections_html(sections: &[SectionStat]) -> String {
    if sections.is_empty() {
        return r#"<p class="text-xs font-mono text-neutral-500 py-4">No section dwell recorded yet - browse and scroll the portfolio to capture real section timing.</p>"#.to_string();
    }
    let max_dwell = sections
        .iter()
        .map(|s| s.total_dwell_ms)
        .max()
        .unwrap_or(1)
        .max(1);
    sections
        .iter()
        .map(|s| {
            let name = escape_html(&s.section);
            let pct = ((s.total_dwell_ms * 100) / max_dwell).clamp(4, 100);
            let total_lbl = format_dwell(s.total_dwell_ms);
            let avg_lbl = format_dwell(s.avg_dwell_ms);
            // proa-perf-ok: pre-escaped section dwell bar row
            format!(
                r###"<div class="space-y-1">
                    <div class="flex items-center justify-between gap-2 text-[11px] font-mono">
                        <span class="font-semibold text-neutral-900 dark:text-neutral-100">#{name}</span>
                        <span class="text-neutral-500 tabular-nums">{total_lbl} total - {avg_lbl} avg - {} views - {} orang</span>
                    </div>
                    <div class="h-1.5 w-full rounded-full bg-black/[0.06] dark:bg-white/[0.08] overflow-hidden">
                        <div class="h-full rounded-full bg-emerald-500" style="width: {pct}%"></div>
                    </div>
                </div>"###,
                s.views, s.unique_visitors
            )
        })
        .collect()
}

fn render_scroll_funnel_html(milestones: [u64; 4], total_visits: u64) -> String {
    let denom = total_visits.max(1);
    let rows = [
        ("25% Scroll", milestones[0]),
        ("50% Halfway", milestones[1]),
        ("75% Deep", milestones[2]),
        ("95%+ Footer", milestones[3]),
    ];
    rows.into_iter()
        .map(|(label, count)| {
            let pct = ((count * 100) / denom).min(100);
            // proa-perf-ok: pre-escaped scroll depth milestone bar
            format!(
                r###"<div class="space-y-1">
                    <div class="flex items-center justify-between text-[11px] font-mono">
                        <span class="text-neutral-700 dark:text-neutral-300">{label}</span>
                        <span class="text-neutral-500 tabular-nums">{count} visits ({pct}%)</span>
                    </div>
                    <div class="h-1.5 w-full rounded-full bg-black/[0.06] dark:bg-white/[0.08] overflow-hidden">
                        <div class="h-full rounded-full bg-emerald-500" style="width: {pct}%"></div>
                    </div>
                </div>"###
            )
        })
        .collect()
}

fn render_paths_and_devices_html(paths: &[PathStat], devices: [u64; 3]) -> String {
    let path_rows: String = if paths.is_empty() {
        r#"<p class="text-[11px] font-mono text-neutral-500">No pageviews recorded yet.</p>"#
            .to_string()
    } else {
        paths
            .iter()
            .take(6)
            .map(|p| {
                let path = escape_html(&p.path);
                let dwell = format_dwell(p.avg_dwell_ms);
                // proa-perf-ok: pre-escaped path metrics row
                format!(
                    r###"<div class="flex items-center justify-between gap-2 text-[11px] font-mono py-1 border-b border-black/[0.06] dark:border-white/[0.06] last:border-b-0">
                        <span class="truncate text-neutral-900 dark:text-neutral-100">{path}</span>
                        <span class="shrink-0 tabular-nums text-neutral-500">{} pv - {} orang - {}% - {dwell}</span>
                    </div>"###,
                    p.pageviews, p.unique_visitors, p.avg_scroll_pct
                )
            })
            .collect()
    };
    // proa-perf-ok: pre-escaped static paths and devices breakdown
    format!(
        r###"<div class="space-y-2">{path_rows}</div>
        <div class="grid grid-cols-3 gap-2 pt-3 border-t border-black/10 dark:border-white/10 text-center">
            <div class="rounded-lg bg-black/[0.03] dark:bg-white/[0.04] p-2">
                <p class="text-[10px] font-mono text-neutral-500">Desktop</p>
                <p class="text-xs font-mono font-bold tabular-nums">{}</p>
            </div>
            <div class="rounded-lg bg-black/[0.03] dark:bg-white/[0.04] p-2">
                <p class="text-[10px] font-mono text-neutral-500">Tablet</p>
                <p class="text-xs font-mono font-bold tabular-nums">{}</p>
            </div>
            <div class="rounded-lg bg-black/[0.03] dark:bg-white/[0.04] p-2">
                <p class="text-[10px] font-mono text-neutral-500">Mobile</p>
                <p class="text-xs font-mono font-bold tabular-nums">{}</p>
            </div>
        </div>"###,
        devices[0], devices[1], devices[2]
    )
}

fn render_chat_rows(chats: &[AskChatLog]) -> String {
    if chats.is_empty() {
        return r#"<tr><td colspan="5" class="py-4 text-center text-xs font-mono text-neutral-500">No Ask Lugata conversations logged yet.</td></tr>"#.to_string();
    }
    chats
        .iter()
        .map(|c| {
            let ts = escape_html(&c.created_at);
            let vid = short_id(&c.visitor_id);
            let sid = short_id(&c.session_id);
            let path = escape_html(&c.path);
            let prompt = escape_html(&c.prompt);
            let reply = escape_html(&c.reply);
            // proa-perf-ok: pre-escaped Ask Lugata chat transcript row
            format!(
                r###"<tr class="border-b border-black/[0.06] dark:border-white/[0.06] align-top">
                    <td class="py-2.5 pr-3 text-[10px] font-mono text-neutral-500 whitespace-nowrap">{ts}</td>
                    <td class="py-2.5 pr-3 text-[10px] font-mono text-neutral-600 dark:text-neutral-300 whitespace-nowrap">{vid}<br><span class="opacity-60">{sid}</span></td>
                    <td class="py-2.5 pr-3 text-[10px] font-mono text-neutral-600 dark:text-neutral-400 whitespace-nowrap">{path} ({}ms)</td>
                    <td class="py-2.5 pr-3 text-xs text-neutral-950 dark:text-white break-words max-w-[240px]">{prompt}</td>
                    <td class="py-2.5 text-xs text-neutral-600 dark:text-neutral-300 break-words max-w-[360px]">{reply}</td>
                </tr>"###,
                c.latency_ms
            )
        })
        .collect()
}

fn render_event_rows(events: &[AnalyticsEvent]) -> String {
    if events.is_empty() {
        return r#"<tr><td colspan="7" class="py-4 text-center text-xs font-mono text-neutral-500">No visitor telemetry events recorded yet.</td></tr>"#.to_string();
    }
    events
        .iter()
        .map(|e| {
            let ts = escape_html(&e.created_at);
            let vid = short_id(&e.visitor_id);
            let etype = escape_html(&e.event_type);
            let path = escape_html(&e.path);
            let sec = if e.section.is_empty() {
                "-".to_string()
            } else {
                escape_html(&e.section)
            };
            let dwell = if e.duration_ms > 0 {
                format_dwell(u64::from(e.duration_ms))
            } else {
                "-".to_string()
            };
            let meta = escape_html(&e.meta);
            let dev = escape_html(&e.device);
            // proa-perf-ok: pre-escaped visitor telemetry row
            format!(
                r###"<tr class="border-b border-black/[0.06] dark:border-white/[0.06]">
                    <td class="py-2 pr-3 text-[10px] font-mono text-neutral-500 whitespace-nowrap">{ts}</td>
                    <td class="py-2 pr-3 text-[10px] font-mono text-neutral-600 dark:text-neutral-300 whitespace-nowrap">{vid} ({dev})</td>
                    <td class="py-2 pr-3 text-[10px] font-mono font-semibold text-neutral-900 dark:text-white whitespace-nowrap">{etype}</td>
                    <td class="py-2 pr-3 text-[10px] font-mono text-neutral-600 dark:text-neutral-400 whitespace-nowrap">{path}</td>
                    <td class="py-2 pr-3 text-[10px] font-mono text-neutral-600 dark:text-neutral-400 whitespace-nowrap">{sec}</td>
                    <td class="py-2 pr-3 text-[10px] font-mono text-neutral-600 dark:text-neutral-400 text-right tabular-nums whitespace-nowrap">{}% / {dwell}</td>
                    <td class="py-2 text-[11px] font-mono text-neutral-500 truncate max-w-[260px]">{meta}</td>
                </tr>"###,
                e.scroll_pct
            )
        })
        .collect()
}

pub fn render(data: &AnalyticsDashboard) -> String {
    let storage_lbl = if data.storage_mode == "postgresql" {
        "PostgreSQL"
    } else {
        "Memory Fallback"
    };
    let ga_id_esc = escape_html(&data.ga_measurement_id);
    let ga_badge = if data.ga_measurement_id.is_empty() {
        "GA4 Not Configured".to_string()
    } else {
        format!("GA4 Active: {ga_id_esc}")
    };
    let ga_badge_cls = if data.ga_measurement_id.is_empty() {
        "text-[11px] font-mono px-2.5 py-1 rounded-full bg-black/[0.05] dark:bg-white/[0.08] text-neutral-600 dark:text-neutral-300"
    } else {
        "text-[11px] font-mono px-2.5 py-1 rounded-full bg-emerald-500/15 text-emerald-700 dark:text-emerald-300 border border-emerald-500/30"
    };

    let kpi_strip = [
        render_kpi_cell(
            "Unique Visitors (Orang)",
            "unique_visitors",
            &data.unique_visitors.to_string(),
            "Distinct browser IDs",
        ),
        render_kpi_cell(
            "Total Visits (Kunjungan)",
            "total_visits",
            &data.total_visits.to_string(),
            "Tab sessions recorded",
        ),
        render_kpi_cell(
            "Pageviews",
            "total_pageviews",
            &data.total_pageviews.to_string(),
            &format!("{} total events", data.total_events),
        ),
        render_kpi_cell(
            "Avg Dwell Time",
            "avg_dwell",
            &format_dwell(data.avg_session_dwell_ms),
            "Active visible time / visit",
        ),
        render_kpi_cell(
            "Avg Max Scroll",
            "avg_scroll",
            &format!("{}%", data.avg_max_scroll_pct),
            "Mean deepest reach",
        ),
        render_kpi_cell(
            "Ask Lugata Chats",
            "total_chats",
            &data.total_chats.to_string(),
            "Rust WASM prompts logged",
        ),
    ]
    .join("");

    let sections_html = render_sections_html(&data.sections);
    let scroll_html = render_scroll_funnel_html(data.scroll_milestones, data.total_visits);
    let paths_devices_html = render_paths_and_devices_html(&data.paths, data.device_counts);
    let chat_rows = render_chat_rows(&data.recent_chats);
    let event_rows = render_event_rows(&data.recent_events);

    let event_filter_btns: String = [
        ("all", "All"),
        ("pageview", "Pageviews"),
        ("section_dwell", "Section Dwell"),
        ("scroll", "Scroll Depth"),
        ("click", "Clicks"),
        ("ask_chat", "Ask Chat"),
    ]
    .into_iter()
    .map(|(slug, label)| {
        let active = slug == "all";
        let cls = if active {
            "an-ev-filter px-2.5 py-1 rounded-full text-[11px] font-mono bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 cursor-pointer"
        } else {
            "an-ev-filter px-2.5 py-1 rounded-full text-[11px] font-mono border border-black/15 dark:border-white/15 text-neutral-600 dark:text-neutral-300 cursor-pointer"
        };
        // proa-perf-ok: pre-escaped static analytics filter pill
        format!(
            r###"<button type="button" data-an-ev-filter="{slug}" onclick="filterAnalyticsEvents('{slug}')" class="{cls}">{label}</button>"###
        )
    })
    .collect();

    // proa-perf-ok: pre-escaped static analytics & Ask Lugata log dashboard template
    format!(
        r###"
        <div id="manage-analytics-panel" data-manage-panel="analytics" class="space-y-6">
            <div class="rounded-2xl border border-black/10 dark:border-white/12 bg-white dark:bg-[#111114] p-6 space-y-6">
                <div class="flex flex-col lg:flex-row lg:items-center justify-between gap-4">
                    <div>
                        <h2 class="text-lg font-bold tracking-tight">0. Visitor Analytics, Ask Lugata Logs &amp; GA4</h2>
                        <p class="text-[11px] font-mono text-neutral-500">Telemetry scroll depth, lama berada di tiap section, kunjungan unik, serta seluruh log chat Ask Lugata.</p>
                    </div>
                    <div class="flex items-center gap-2 flex-wrap">
                        <span data-an-storage-badge class="text-[11px] font-mono px-2.5 py-1 rounded-full bg-black/[0.05] dark:bg-white/[0.08]">{storage_lbl}</span>
                        <span data-an-ga-badge class="{ga_badge_cls}">{ga_badge}</span>
                        <button type="button" onclick="refreshAnalyticsDashboard()" class="px-3 py-1.5 rounded-full border border-black/15 dark:border-white/15 text-[11px] font-medium hover:opacity-75 cursor-pointer">Refresh</button>
                        <button type="button" onclick="clearAnalyticsLogs()" class="px-3 py-1.5 rounded-full border border-red-500/30 text-red-600 dark:text-red-400 text-[11px] font-mono hover:bg-red-500/10 cursor-pointer">Clear Logs</button>
                    </div>
                </div>

                <!-- Google Analytics 4 Token Form -->
                <form id="ga-token-form" onsubmit="saveGaMeasurementId(event)" class="rounded-xl border border-black/10 dark:border-white/10 bg-[#f7f7f5] dark:bg-[#0c0c0f] p-4 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                    <div class="space-y-0.5">
                        <label for="ga-measurement-id-input" class="text-xs font-semibold text-neutral-950 dark:text-white">Google Analytics 4 Token (Measurement ID)</label>
                        <p id="ga-token-status" class="text-[11px] font-mono text-neutral-500">Format: G-XXXXXXXXXX - otomatis disuntikkan ke halaman publik (/ dan /projects), tidak aktif di /manage.</p>
                    </div>
                    <div class="flex items-center gap-2 shrink-0 flex-wrap">
                        <input id="ga-measurement-id-input" type="text" value="{ga_id_esc}" placeholder="G-XXXXXXXXXX" maxlength="24" class="{INPUT_CLS} !w-44 font-mono uppercase">
                        <button type="submit" class="px-4 py-2 rounded-full bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 text-xs font-semibold hover:opacity-85 cursor-pointer">Save GA4 ID</button>
                        <button type="button" onclick="clearGaMeasurementId()" class="px-3 py-2 rounded-full border border-black/15 dark:border-white/15 text-xs font-medium hover:opacity-75 cursor-pointer">Clear</button>
                    </div>
                </form>

                <!-- 6-Cell KPI Strip -->
                <div class="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-6 gap-3">
                    {kpi_strip}
                </div>

                <!-- 2-Column Section Dwell & Scroll Depth Funnel -->
                <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 items-start">
                    <div class="lg:col-span-7 rounded-xl border border-black/10 dark:border-white/10 bg-[#f7f7f5] dark:bg-[#0c0c0f] p-4 space-y-3">
                        <div class="flex items-center justify-between gap-2">
                            <h3 class="text-xs font-bold tracking-tight">Section Dwell (Lama Dimana)</h3>
                            <span class="text-[10px] font-mono text-neutral-500">Ranked by total active dwell</span>
                        </div>
                        <div id="analytics-sections-list" class="space-y-3">
                            {sections_html}
                        </div>
                    </div>

                    <div class="lg:col-span-5 space-y-4">
                        <div class="rounded-xl border border-black/10 dark:border-white/10 bg-[#f7f7f5] dark:bg-[#0c0c0f] p-4 space-y-3">
                            <div class="flex items-center justify-between gap-2">
                                <h3 class="text-xs font-bold tracking-tight">Scroll Depth Funnel (Scroll Dimana)</h3>
                                <span class="text-[10px] font-mono text-neutral-500">% of visits</span>
                            </div>
                            <div id="analytics-scroll-bars" class="space-y-2.5">
                                {scroll_html}
                            </div>
                        </div>

                        <div class="rounded-xl border border-black/10 dark:border-white/10 bg-[#f7f7f5] dark:bg-[#0c0c0f] p-4 space-y-3">
                            <h3 class="text-xs font-bold tracking-tight">Top Pages &amp; Device Split</h3>
                            <div id="analytics-paths-devices" class="space-y-3">
                                {paths_devices_html}
                            </div>
                        </div>
                    </div>
                </div>
            </div>

            <!-- Ask Lugata Chat Log Table -->
            <div class="rounded-2xl border border-black/10 dark:border-white/12 bg-white dark:bg-[#111114] p-6 space-y-4">
                <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                    <div>
                        <h3 class="text-base font-bold tracking-tight">Log Chat Ask Lugata</h3>
                        <p class="text-[11px] font-mono text-neutral-500">Seluruh pertanyaan pengunjung dan jawaban Rust WASM Micro-LM yang tersimpan di database.</p>
                    </div>
                    <input id="analytics-chat-search" type="text" placeholder="Filter prompt or reply..." oninput="filterAnalyticsChats()" class="{INPUT_CLS} sm:!w-64">
                </div>
                <div class="overflow-x-auto max-h-96 overflow-y-auto">
                    <table class="w-full text-left border-collapse">
                        <thead>
                            <tr class="border-b border-black/10 dark:border-white/12 text-[10px] font-mono uppercase text-neutral-500">
                                <th class="py-2 pr-3">Time (UTC)</th>
                                <th class="py-2 pr-3">Visitor / Session</th>
                                <th class="py-2 pr-3">Page / Latency</th>
                                <th class="py-2 pr-3">Prompt</th>
                                <th class="py-2">Reply</th>
                            </tr>
                        </thead>
                        <tbody id="analytics-chats-tbody">
                            {chat_rows}
                        </tbody>
                    </table>
                </div>
            </div>

            <!-- Recent Visitor Activity Stream -->
            <div class="rounded-2xl border border-black/10 dark:border-white/12 bg-white dark:bg-[#111114] p-6 space-y-4">
                <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                    <div>
                        <h3 class="text-base font-bold tracking-tight">Log Aktivitas &amp; Scroll Pengunjung</h3>
                        <p class="text-[11px] font-mono text-neutral-500">Urutan pageview, kedalaman scroll, perpindahan section, dan klik tombol secara kronologis.</p>
                    </div>
                    <div class="flex items-center gap-1.5 flex-wrap">
                        {event_filter_btns}
                    </div>
                </div>
                <div class="overflow-x-auto max-h-96 overflow-y-auto">
                    <table class="w-full text-left border-collapse">
                        <thead>
                            <tr class="border-b border-black/10 dark:border-white/12 text-[10px] font-mono uppercase text-neutral-500">
                                <th class="py-2 pr-3">Time (UTC)</th>
                                <th class="py-2 pr-3">Visitor (Device)</th>
                                <th class="py-2 pr-3">Event</th>
                                <th class="py-2 pr-3">Path</th>
                                <th class="py-2 pr-3">Section</th>
                                <th class="py-2 pr-3 text-right">Scroll / Dwell</th>
                                <th class="py-2">Detail</th>
                            </tr>
                        </thead>
                        <tbody id="analytics-events-tbody">
                            {event_rows}
                        </tbody>
                    </table>
                </div>
            </div>
        </div>
        "###
    )
}
