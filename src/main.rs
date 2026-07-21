mod backup;
mod config;
mod import_keep;
mod import_md;
mod model;
mod naming;
mod richtext;
mod server;
mod store;
mod ui;
mod watcher;

use adw::prelude::*;
use gtk::gio;

const APP_ID: &str = "dev.local.Notes";

fn main() -> gtk::glib::ExitCode {
    let app = adw::Application::builder().application_id(APP_ID).build();

    app.connect_activate(|app| {
        install_icons();
        gtk::Window::set_default_icon_name(APP_ID);
        let (window, state, widgets) = ui::window::build(app);
        window.set_icon_name(Some(APP_ID));
        ui::settings::install_actions(app, &state, &widgets);

        // Dropping the watcher stops the watch, so it has to outlive this
        // closure; the window owns it for the rest of the process.
        let watcher = ui::actions::start_watching(&state, &widgets);
        unsafe { window.set_data("notes-watcher", watcher) };

        window.present();
    });

    app.run_with_args::<&str>(&[])
}

/// Puts our bundled icons ahead of the desktop's icon theme.
///
/// Two reasons this is not optional:
///
/// 1. Icon names cannot be assumed to exist. Breeze (KDE) ships none of
///    `view-pin-symbolic`, `view-conceal-symbolic` or `view-list-symbolic`;
///    under it those rendered as broken squares.
/// 2. Falling back per-icon gives a mixed set — some Breeze, some ours —
///    which reads as sloppy. A designed app should look the same everywhere.
///
/// The cost is that we ignore the user's icon theme for these names. That is
/// the deliberate trade: consistency over local convention.
fn install_icons() {
    let Some(display) = gtk::gdk::Display::default() else { return };
    let theme = gtk::IconTheme::for_display(&display);

    // Installed location first, then the source tree, so `cargo run` works
    // without installing.
    let ours: Vec<std::path::PathBuf> = [
        std::path::PathBuf::from("/usr/share/notes/icons"),
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data/icons"),
    ]
    .into_iter()
    .filter(|p| p.is_dir())
    .collect();

    if ours.is_empty() {
        return;
    }

    let mut paths = ours;
    paths.extend(theme.search_path());
    let refs: Vec<&std::path::Path> = paths.iter().map(|p| p.as_path()).collect();
    theme.set_search_path(&refs);
}

/// Used by the "Open notes folder" action.
pub fn open_path(path: &std::path::Path) {
    let uri = format!("file://{}", path.display());
    gio::AppInfo::launch_default_for_uri(&uri, None::<&gio::AppLaunchContext>).ok();
}
