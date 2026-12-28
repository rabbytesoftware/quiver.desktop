#![cfg(test)]
#![cfg(target_os = "linux")]
mod support;

#[path = "scenarios/apps/arrow_apps.rs"]
mod arrow_apps;
#[path = "scenarios/arrow_page.rs"]
mod arrow_page;
#[path = "scenarios/apps/arrow_window.rs"]
mod arrow_window;
#[path = "scenarios/core/auto_register.rs"]
mod auto_register;
#[path = "scenarios/banner_name.rs"]
mod banner_name;
#[path = "scenarios/core/bootstrap.rs"]
mod bootstrap;
#[path = "scenarios/core/console.rs"]
mod console;
#[path = "scenarios/core/core_settings.rs"]
mod core_settings;
#[path = "scenarios/downloads/dependency_job.rs"]
mod dependency_job;
#[path = "scenarios/extensions/extension_found.rs"]
mod extension_found;
#[path = "scenarios/extensions/extension_in_library.rs"]
mod extension_in_library;
#[path = "scenarios/extensions/extension_in_settings.rs"]
mod extension_in_settings;
#[path = "scenarios/extensions/extension_installed.rs"]
mod extension_installed;
#[path = "scenarios/extensions/extension_refused.rs"]
mod extension_refused;
#[path = "scenarios/extensions/extension_uninstalled.rs"]
mod extension_uninstalled;
#[path = "scenarios/extensions/extension_without_parent.rs"]
mod extension_without_parent;
#[path = "scenarios/failed_install.rs"]
mod failed_install;
#[path = "scenarios/generic_outdated_badge.rs"]
mod generic_outdated_badge;
#[path = "scenarios/glyphs.rs"]
mod glyphs;
#[path = "scenarios/core/headless_update.rs"]
mod headless_update;
#[path = "scenarios/versions/held_at_one.rs"]
mod held_at_one;
#[path = "scenarios/core/left_by_an_older_core.rs"]
mod left_by_an_older_core;
#[path = "scenarios/method_beside.rs"]
mod method_beside;
#[path = "scenarios/modals.rs"]
mod modals;
#[path = "scenarios/core/needs_attention.rs"]
mod needs_attention;
#[path = "scenarios/versions/own_core_channel.rs"]
mod own_core_channel;
#[path = "scenarios/versions/own_desktop_channel.rs"]
mod own_desktop_channel;
#[path = "scenarios/apps/page_links.rs"]
mod page_links;
#[path = "scenarios/extensions/parent_removed_from_library.rs"]
mod parent_removed_from_library;
#[path = "scenarios/extensions/parent_uninstalled.rs"]
mod parent_uninstalled;
#[path = "scenarios/extensions/parent_update_refused.rs"]
mod parent_update_refused;
#[path = "scenarios/ports/port_added.rs"]
mod port_added;
#[path = "scenarios/downloads/queue.rs"]
mod queue;
#[path = "scenarios/quit_and_return.rs"]
mod quit_and_return;
#[path = "scenarios/readme_width.rs"]
mod readme_width;
#[path = "scenarios/versions/replaced_while_open.rs"]
mod replaced_while_open;
#[path = "scenarios/row_menu.rs"]
mod row_menu;
#[path = "scenarios/scroll_position.rs"]
mod scroll_position;
#[path = "scenarios/search_focus.rs"]
mod search_focus;
#[path = "scenarios/core/self_update_while_running.rs"]
mod self_update_while_running;
#[path = "scenarios/ports/server_port.rs"]
mod server_port;
#[path = "scenarios/ports/service_beside.rs"]
mod service_beside;
#[path = "scenarios/versions/set_aside.rs"]
mod set_aside;
#[path = "scenarios/downloads/switch_waits.rs"]
mod switch_waits;
#[path = "scenarios/versions/switched_and_removed.rs"]
mod switched_and_removed;
#[path = "scenarios/update_button.rs"]
mod update_button;
#[path = "scenarios/core/update_core.rs"]
mod update_core;
#[path = "scenarios/downloads/update_running.rs"]
mod update_running;
#[path = "scenarios/version_picker.rs"]
mod version_picker;
#[path = "scenarios/window_place.rs"]
mod window_place;
