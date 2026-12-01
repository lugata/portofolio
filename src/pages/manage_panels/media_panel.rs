// src/apps/studio/views/media_panel.rs
// Panels 6-7 of `/manage`: Portrait & Media Customizer + Quick Identity Profile Sync.

use crate::models::escape_html;
use crate::models::ProfileConfig;
use crate::pages::manage::INPUT_CLS;

pub fn render(p: &ProfileConfig) -> String {
    let avatar_url = escape_html(&p.avatar_url);
    let avatar_back_url = escape_html(&p.avatar_back_url);
    let back_preview_cls = if p.avatar_back_url.trim().is_empty() {
        "hidden"
    } else {
        "block"
    };

    // proa-perf-ok: pre-escaped static media panel template
    format!(
        r###"
        <div data-manage-panel="media" class="space-y-8">
            <!-- 6. Portrait & Media Customizer -->
            <div class="rounded-2xl border border-black/10 dark:border-white/12 bg-white dark:bg-[#111114] p-6 space-y-5">
                <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                    <div>
                        <h2 class="text-lg font-bold tracking-tight">6. Portrait &amp; Media Customizer</h2>
                        <p class="text-[11px] font-mono text-neutral-500">Upload custom PNG/JPG/WebP/SVG or set external URL</p>
                    </div>
                    <div class="flex items-center gap-1.5 flex-wrap">
                        <button type="button" data-portrait-filter-btn="editorial-mono" onclick="setPortraitFilter('editorial-mono')" class="px-3 py-1 rounded-full text-[11px] font-mono border border-black/15 dark:border-white/15 cursor-pointer">Editorial Mono</button>
                        <button type="button" data-portrait-filter-btn="full-color" onclick="setPortraitFilter('full-color')" class="px-3 py-1 rounded-full text-[11px] font-mono border border-black/15 dark:border-white/15 cursor-pointer">Full Color</button>
                        <button type="button" data-portrait-filter-btn="vector-svg" onclick="setPortraitFilter('vector-svg')" class="px-3 py-1 rounded-full text-[11px] font-mono border border-black/15 dark:border-white/15 cursor-pointer">Vector SVG</button>
                    </div>
                </div>

                <div class="grid grid-cols-1 md:grid-cols-12 gap-6 items-center">
                    <div class="md:col-span-4 flex items-center gap-4">
                        <div class="w-24 aspect-[4/5] rounded-xl overflow-hidden border border-black/15 dark:border-white/15 bg-black/[0.04] dark:bg-white/[0.04] shrink-0">
                            <img id="manage-portrait-preview" src="{avatar_url}" alt="Portrait preview" class="w-full h-full object-cover object-top">
                        </div>
                        <div class="w-20 aspect-[4/5] rounded-xl overflow-hidden border border-black/15 dark:border-white/15 bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 flex items-center justify-center relative shrink-0">
                            <img id="manage-portrait-back-preview" src="{avatar_back_url}" alt="Back card preview" class="{back_preview_cls} absolute inset-0 w-full h-full object-cover opacity-50">
                            <span class="relative z-10 text-[10px] font-mono">BACK</span>
                        </div>
                    </div>

                    <div class="md:col-span-8 space-y-3 text-xs">
                        <div class="flex flex-wrap items-center gap-2">
                            <label class="px-3.5 py-2 rounded-full bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 font-semibold cursor-pointer hover:opacity-85">
                                Upload Front Photo
                                <input type="file" accept="image/*" class="hidden" onchange="uploadStudioImage(event, 'portrait')">
                            </label>
                            <label class="px-3.5 py-2 rounded-full border border-black/15 dark:border-white/15 font-medium cursor-pointer hover:opacity-75">
                                Upload 3D Back Photo
                                <input type="file" accept="image/*" class="hidden" onchange="uploadStudioImage(event, 'portrait-back')">
                            </label>
                            <button type="button" onclick="resetPortraitImage()" class="px-3.5 py-2 rounded-full border border-black/15 dark:border-white/15 text-neutral-600 dark:text-neutral-300 hover:opacity-75 cursor-pointer">Reset Default Photo</button>
                        </div>

                        <form onsubmit="saveMediaUrlsToDb(event)" class="grid grid-cols-1 sm:grid-cols-2 gap-2.5 pt-1">
                            <input id="media-avatar-url" type="text" value="{avatar_url}" placeholder="Front Portrait URL" class="{INPUT_CLS} font-mono">
                            <input id="media-avatar-back-url" type="text" value="{avatar_back_url}" placeholder="Back Card URL (optional)" class="{INPUT_CLS} font-mono">
                            <div class="sm:col-span-2 flex justify-end">
                                <button type="submit" class="px-4 py-1.5 rounded-full border border-black/15 dark:border-white/15 text-[11px] font-medium hover:bg-neutral-950 hover:text-white dark:hover:bg-white dark:hover:text-neutral-950 transition-colors cursor-pointer">Save Media URLs</button>
                            </div>
                        </form>
                    </div>
                </div>
            </div>

            <!-- 7. Portfolio Profile Softcode -->
            <div class="rounded-2xl border border-black/10 dark:border-white/12 bg-white dark:bg-[#111114] p-6 space-y-4">
                <h2 class="text-lg font-bold tracking-tight">7. Portfolio Profile Softcode</h2>
                <form onsubmit="saveProfileToDb(event)" class="grid grid-cols-1 sm:grid-cols-3 gap-3 text-xs">
                    <input id="prof-display-name" type="text" value="{display_name}" placeholder="Display Name" class="{INPUT_CLS}">
                    <input id="prof-role-tag" type="text" value="{role_tag}" placeholder="Role Tag" class="{INPUT_CLS}">
                    <input id="prof-quote" type="text" value="{quote}" placeholder="Quote" class="{INPUT_CLS}">
                    <input id="prof-campus" type="text" value="{campus}" placeholder="Campus" class="{INPUT_CLS}">
                    <input id="prof-email-primary" type="email" value="{email_primary}" placeholder="Primary Email" class="{INPUT_CLS}">
                    <input id="prof-whatsapp" type="text" value="{whatsapp}" placeholder="WhatsApp" class="{INPUT_CLS}">
                    <div class="sm:col-span-3 flex justify-end pt-1">
                        <button type="submit" class="px-5 py-2 rounded-full bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 font-semibold hover:opacity-85 cursor-pointer">Save Profile</button>
                    </div>
                </form>
            </div>
        </div>
        "###,
        display_name = escape_html(&p.display_name),
        role_tag = escape_html(&p.role_tag),
        quote = escape_html(&p.quote),
        campus = escape_html(&p.campus),
        email_primary = escape_html(&p.email_primary),
        whatsapp = escape_html(&p.whatsapp),
    )
}
