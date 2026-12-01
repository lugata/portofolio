// src/apps/studio/views/projects_panel.rs
// Panel 5 of `/manage`: Structured Projects DB CRUD + inline copy & image overrides.

use std::collections::HashMap;

use crate::models::escape_html;
use crate::models::{Project, ProjectDomain};
use crate::pages::manage::INPUT_CLS;

fn render_project_manage_row(p: &Project, image_url: Option<&str>) -> String {
    let title = escape_html(&p.title);
    let desc = escape_html(&p.description);
    let stack_csv = escape_html(&p.tech_stack.join(", "));
    let domain = ProjectDomain::from_project(p).label();
    let raw_img = image_url.unwrap_or("").trim();
    let img_src = escape_html(raw_img);
    let thumb_cls = if raw_img.is_empty() {
        "hidden"
    } else {
        "block"
    };
    // proa-perf-ok: pre-escaped static project manage row template
    format!(
        r###"
        <div id="manage-project-row-{id}" class="rounded-xl border border-black/10 dark:border-white/10 bg-white dark:bg-[#111114] px-4 py-3 space-y-3">
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div class="min-w-0 flex items-center gap-3">
                    <img data-project-img="{id}" src="{img_src}" alt="{title}" class="{thumb_cls} w-10 h-10 rounded-lg object-cover border border-black/10 dark:border-white/10 shrink-0">
                    <div class="min-w-0">
                        <div class="flex items-center gap-2 flex-wrap">
                            <span class="font-mono text-[11px] text-neutral-400">#{id:02}</span>
                            <h4 data-project-row-title="{id}" class="text-xs font-bold text-neutral-950 dark:text-white truncate">{title}</h4>
                            <span class="px-2 py-0.5 rounded-full text-[10px] font-mono bg-black/[0.05] dark:bg-white/[0.08]">{domain}</span>
                        </div>
                        <p data-project-row-desc="{id}" class="text-[11px] text-neutral-600 dark:text-neutral-400 truncate mt-0.5">{desc}</p>
                        <p data-project-row-stack="{id}" class="text-[10px] font-mono text-neutral-500 truncate mt-0.5">{stack_csv}</p>
                    </div>
                </div>
                <div class="flex items-center gap-1.5 shrink-0 flex-wrap">
                    <button type="button" onclick="toggleEditProjectRow({id})" class="px-2.5 py-1 rounded-full border border-black/15 dark:border-white/15 text-[10px] font-mono hover:opacity-75 cursor-pointer">Edit</button>
                    <label class="px-2.5 py-1 rounded-full bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 text-[10px] font-mono cursor-pointer hover:opacity-85">
                        Upload
                        <input type="file" accept="image/*" class="hidden" onchange="uploadStudioImage(event, 'project-{id}')">
                    </label>
                    <button type="button" onclick="promptProjectImageUrl({id})" class="px-2.5 py-1 rounded-full border border-black/15 dark:border-white/15 text-[10px] font-mono hover:opacity-75 cursor-pointer">URL</button>
                    <a href="/api/projects/{id}" class="px-2.5 py-1 rounded-full border border-black/15 dark:border-white/15 text-[10px] font-mono no-underline hover:opacity-75">JSON</a>
                    <button type="button" onclick="deleteProjectFromDb({id})" class="px-2.5 py-1 rounded-full border border-red-500/30 text-red-600 dark:text-red-400 text-[10px] font-mono hover:bg-red-500/10 cursor-pointer">Delete</button>
                </div>
            </div>
            <form id="edit-project-form-{id}" onsubmit="saveProjectEditToDb(event, {id})" class="hidden pt-3 border-t border-black/10 dark:border-white/10 grid grid-cols-1 sm:grid-cols-12 gap-2 text-xs">
                <input id="edit-proj-title-{id}" type="text" value="{title}" placeholder="Title" required class="sm:col-span-4 {INPUT_CLS} py-1.5">
                <input id="edit-proj-stack-{id}" type="text" value="{stack_csv}" placeholder="Stack (comma-separated)" required class="sm:col-span-4 {INPUT_CLS} py-1.5 font-mono">
                <div class="sm:col-span-4 flex items-center justify-end gap-1.5">
                    <button type="submit" class="px-3 py-1.5 rounded-full bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 text-[11px] font-semibold cursor-pointer hover:opacity-85">Save Text</button>
                    <button type="button" onclick="toggleEditProjectRow({id})" class="px-3 py-1.5 rounded-full border border-black/15 dark:border-white/15 text-[11px] cursor-pointer">Cancel</button>
                </div>
                <textarea id="edit-proj-desc-{id}" rows="2" placeholder="Description" required class="sm:col-span-12 {INPUT_CLS} py-1.5">{desc}</textarea>
            </form>
        </div>
        "###,
        id = p.id
    )
}

pub fn render(projects: &[Project], images: &HashMap<u64, String>) -> String {
    let proj_count = projects.len();
    let project_rows: String = projects
        .iter()
        .map(|proj| render_project_manage_row(proj, images.get(&proj.id).map(String::as_str)))
        .collect();

    // proa-perf-ok: pre-escaped static projects panel template
    format!(
        r###"
        <div data-manage-panel="projects" class="grid grid-cols-1 lg:grid-cols-12 gap-8 items-start">
            <div class="lg:col-span-4 rounded-2xl border border-black/10 dark:border-white/12 bg-white dark:bg-[#111114] p-6 space-y-4">
                <h2 class="text-lg font-bold tracking-tight">5. Add Project to DB</h2>
                <form onsubmit="createProjectInDb(event)" class="space-y-3 text-xs">
                    <input id="new-proj-title" type="text" placeholder="Project title" required class="{INPUT_CLS}">
                    <textarea id="new-proj-desc" rows="2" placeholder="One-line crisp summary" required class="{INPUT_CLS}"></textarea>
                    <input id="new-proj-stack" type="text" placeholder="Rust, Axum, PostgreSQL" required class="{INPUT_CLS} font-mono">
                    <input id="new-proj-image" type="text" placeholder="Optional Image URL (/assets/images/...)" class="{INPUT_CLS} font-mono">
                    <button type="submit" class="w-full py-2.5 rounded-full bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 font-semibold hover:opacity-85 cursor-pointer">+ Create Project</button>
                </form>
            </div>

            <div class="lg:col-span-8 space-y-3">
                <div class="flex items-baseline justify-between">
                    <h2 class="text-lg font-bold tracking-tight">Structured Projects ({proj_count})</h2>
                    <a href="/api/projects" class="text-xs font-mono text-neutral-500 hover:underline">GET /api/projects &nearr;</a>
                </div>
                <div id="manage-projects-list" class="space-y-2.5 max-h-[420px] overflow-y-auto pr-1">{project_rows}</div>
            </div>
        </div>
        "###
    )
}
