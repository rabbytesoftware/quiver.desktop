WORKING 1
2026-12-24T16:36:19Z

Question: where the Linux setting for animations is read.

Crowbar reads `gtk-enable-animations` from `gtk::Settings` on its GTK thread (`crates/webview/src/backend/native/linux/desktop_settings.rs`). In Quiver, `gtk` is a dependency of `quiver-app` only, and the GTK thread is `quiver-app/src/services/gtk_thread.rs`. `quiver-platform/Cargo.toml` has `x11rb` but no `gtk`.

What I'd choose: `quiver-platform` has the type and reads macOS and Windows. The Linux part, a few lines on the GTK thread, goes in `quiver-app/src/services`, as another of the places docs/architecture.md lists because they need a type of GTK. That needs no new line in any Cargo.toml. The other way is `gtk` as a dependency of `quiver-platform` and the GTK thread moved there.

I go on with my choice where nothing else depends on it. It can be moved later without touching the rest.
