use crate::models::{escape_html, ContactMessage};

fn render_message_card(msg: &ContactMessage) -> String {
    let id = msg.id;
    let name = escape_html(&msg.name);
    let email = escape_html(&msg.email);
    let body = escape_html(&msg.message);
    let created = escape_html(&msg.created_at);
    let unread_badge = if msg.is_read {
        String::new()
    } else {
        r#"<span class="inline-flex items-center gap-1 px-2 py-0.5 rounded-full bg-red-500/15 text-red-600 dark:text-red-400 text-[10px] font-mono font-semibold"><span class="w-1.5 h-1.5 rounded-full bg-red-500"></span>NEW</span>"#.to_string()
    };
    let toggle_label = if msg.is_read {
        "Mark Unread"
    } else {
        "Mark Read"
    };
    let next_read = !msg.is_read;
    let card_border = if msg.is_read {
        "border-black/10 dark:border-white/10"
    } else {
        "border-red-500/35 dark:border-red-400/35"
    };

    // proa-perf-ok: pre-escaped static contact inbox card template
    format!(
        r###"<div id="manage-inbox-row-{id}" class="rounded-xl border {card_border} bg-[#f7f7f5] dark:bg-[#0c0c0f] p-4 space-y-2.5">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <div class="flex items-center gap-2 flex-wrap min-w-0">
                    {unread_badge}
                    <span class="text-xs font-bold text-neutral-950 dark:text-white">{name}</span>
                    <a href="mailto:{email}" class="text-[11px] font-mono text-neutral-600 dark:text-neutral-400 hover:underline truncate">{email}</a>
                </div>
                <span class="text-[10px] font-mono text-neutral-500 shrink-0">{created}</span>
            </div>
            <p class="text-xs text-neutral-800 dark:text-neutral-200 whitespace-pre-line break-words leading-relaxed">{body}</p>
            <div class="flex items-center justify-end gap-1.5 pt-1 flex-wrap">
                <a href="mailto:{email}?subject=Re%3A%20Portfolio%20Inquiry" class="px-2.5 py-1 rounded-full border border-black/15 dark:border-white/15 text-[10px] font-mono no-underline hover:opacity-75">Reply</a>
                <button type="button" onclick="toggleContactRead({id}, {next_read})" class="px-2.5 py-1 rounded-full border border-black/15 dark:border-white/15 text-[10px] font-mono hover:opacity-75 cursor-pointer">{toggle_label}</button>
                <button type="button" onclick="deleteContactMessage({id})" class="px-2.5 py-1 rounded-full border border-red-500/30 text-red-600 dark:text-red-400 text-[10px] font-mono hover:bg-red-500/10 cursor-pointer">Delete</button>
            </div>
        </div>"###
    )
}

pub fn render(messages: &[ContactMessage]) -> String {
    let unread = messages.iter().filter(|m| !m.is_read).count();
    let badge_cls = if unread > 0 {
        "inline-flex items-center justify-center min-w-[20px] h-5 px-1.5 rounded-full bg-red-500 text-white text-[10px] font-mono font-bold leading-none"
    } else {
        "hidden inline-flex items-center justify-center min-w-[20px] h-5 px-1.5 rounded-full bg-red-500 text-white text-[10px] font-mono font-bold leading-none"
    };
    let rows_html = if messages.is_empty() {
        r#"<p class="text-xs font-mono text-neutral-500 py-4">Belum ada pesan masuk dari Let's talk.</p>"#.to_string()
    } else {
        messages
            .iter()
            .map(render_message_card)
            .collect::<Vec<String>>()
            .join("")
    };

    // proa-perf-ok: pre-escaped static inbox panel template
    format!(
        r###"
        <div id="manage-inbox-panel" data-manage-panel="inbox" class="rounded-2xl border border-black/10 dark:border-white/12 bg-white dark:bg-[#111114] p-6 space-y-5">
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-4 pb-4 border-b border-black/10 dark:border-white/10">
                <div class="space-y-1">
                    <div class="flex items-center gap-2.5 flex-wrap">
                        <h2 class="text-lg font-bold tracking-tight">0. Let's Talk Inbox</h2>
                        <span data-inbox-badge class="{badge_cls}">{unread}</span>
                    </div>
                    <p class="text-[11px] font-mono text-neutral-500">Pesan langsung dari form Let's talk di beranda (tersimpan di database)</p>
                </div>
                <div class="flex items-center gap-2 flex-wrap">
                    <button type="button" data-inbox-filter="all" onclick="filterContactInbox('all')" class="px-2.5 py-1 rounded-full text-[11px] font-mono bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 cursor-pointer">All</button>
                    <button type="button" data-inbox-filter="unread" onclick="filterContactInbox('unread')" class="px-2.5 py-1 rounded-full text-[11px] font-mono border border-black/15 dark:border-white/15 text-neutral-600 dark:text-neutral-300 cursor-pointer">Unread</button>
                    <button type="button" onclick="refreshContactInbox()" class="px-3 py-1 rounded-full border border-black/15 dark:border-white/15 text-[11px] font-mono hover:opacity-75 cursor-pointer">Refresh</button>
                    <button type="button" onclick="markAllContactsRead()" class="px-3 py-1 rounded-full bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 text-[11px] font-mono hover:opacity-85 cursor-pointer">Mark All Read</button>
                </div>
            </div>
            <div id="manage-inbox-list" class="space-y-3 max-h-[420px] overflow-y-auto pr-1">{rows_html}</div>
        </div>
        "###
    )
}
