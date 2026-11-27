// Modular UI partial composer for `/manage` and the floating Studio drawer (pure presentation functions).

mod floating_drawer;
mod login_gate;
mod media_panel;
mod physics_panel;
mod projects_panel;
mod texts_panel;
mod workspace_tabs;

use std::collections::HashMap;

use super::domain::StudioSnapshot;
use crate::common::components::layout::base_layout_with_copy;
use crate::domains::projects::Project;

pub(super) const INPUT_CLS: &str = "w-full rounded-xl bg-white dark:bg-[#111114] border border-black/15 dark:border-white/15 px-3 py-2 text-xs text-neutral-950 dark:text-white focus:outline-none focus:border-neutral-950 dark:focus:border-white transition-colors";

pub use floating_drawer::{render_floating_studio_drawer, render_floating_studio_drawer_with_copy};
pub use login_gate::{render_root_login_page, render_root_login_page_with_copy};

/// Composes the authenticated `/manage` workspace from isolated, single-purpose view partials.
pub fn render_manage_page(
    snapshot: &StudioSnapshot,
    projects: &[Project],
    images: &HashMap<u64, String>,
) -> String {
    let sections = [
        workspace_tabs::render(&snapshot.texts),
        physics_panel::render(snapshot),
        texts_panel::render(&snapshot.texts),
        projects_panel::render(projects, images),
        media_panel::render(&snapshot.profile),
    ]
    .join("");

    let body = format!(
        r###"<section class="max-w-[1120px] mx-auto px-5 sm:px-8 pt-28 pb-24 space-y-10 font-sans">{sections}</section>"###
    );

    base_layout_with_copy("Manage Studio", &body, &snapshot.texts)
}

