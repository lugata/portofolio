// Private internal layers enforce Domain-First Clean Architecture encapsulation.
mod api;
mod domain;
mod infra;
mod views;

pub use api::{router, view_projects_html_handler};
pub use domain::{Project, ProjectDomain};
pub use infra::ProjectStore;
pub use views::{
    domain_filter_bar, domain_filter_bar_with_copy, project_archive_row_with_state,
    project_card_component, project_card_component_with_state, project_list_view,
    project_list_view_with_state,
};

