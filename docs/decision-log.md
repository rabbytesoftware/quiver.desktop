# Decision log

Short, dated entries: what was decided and why. A decision that no longer holds goes, and the one that took its place
stays.

## 2026-11-09 — GPUI on Linux without a GPU (gpui 0.2.2)

- A window renders under Xvfb, openbox and Mesa lavapipe, and `import -window root` takes its picture.
- Needs a window manager (openbox) or the capture is black; needs
  `ZED_ALLOW_EMULATED_GPU=1`, `VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json`, no `WAYLAND_DISPLAY`.
- **`libc` is held at `=0.2.189`.** gpui 0.2.2 brings `xattr 0.2.3` (by way of `gpui_http_client` and
  `zed-async-tar`), which names `libc::ENOATTR` on Linux, and libc 0.2.190 took that name away. 0.2.189 is the
  newest version that still has it, and no crate in `Cargo.lock` asks for a newer one. Nothing is patched or
  copied. The hold goes as soon as gpui no longer needs that `xattr`; look at each gpui bump.
- Cold GPUI release build: ~4.5 min on 4 cores. `target/` and the cargo registry live in Docker volumes.

## 2026-11-09 — Quiver announces itself to the Core of this computer only

`quiver-core-client::self_announce` files quiver.desktop in Core's catalogue (`POST /v0/arrow/:ns`, then `adopt`) when
the local connection is ready. A remote Core belongs to somebody else's computer, and what is installed here says
nothing about what runs there.

## 2026-11-09 — Stack pin: gpui 0.2.2 + gpui-component 0.5.1

`gpui-component` 0.9.1 depends on `gpui-pre 0.3.12`, a different fork that was never tried here.
0.5.1 depends on `gpui 0.2.2`, the version proven to render in the container, so both are pinned with `=`.
Every other version is held by `Cargo.lock`, which is committed.

The dev build optimizes the dependencies and `quiver-theme`: GPUI, taffy and the image decoders run on every frame and
cost several times the frame's budget otherwise (a page of 35 cards drew at about 18 frames a second). The other crates
of the workspace stay quick to build.

`serde_json` keeps the order of keys (`preserve_order`), so the sections of the settings and the targets of a manifest
stand in the order Core sent them.

## 2026-11-10 — The page of an arrow is a child web view

An arrow's page is a wry child web view over the body of its window (`services/arrow_windows/embedded/`).

- **Linux**: wry's X11 backend needs GTK. A thread of its own, `quiver-gtk`, runs `gtk::init` and `gtk::main`, and work
  reaches it through a channel. A child X window can't live in a Wayland surface, so `display::use_x11()` takes
  `WAYLAND_DISPLAY` away and sets `GDK_BACKEND=x11`, and Quiver runs through XWayland.
- **macOS and Windows**: the web views are made on the window's thread.
- **WebSockets**: `WsSession` in `quiver-arrow-host` answers `ws-open`, `ws-send` and `ws-close` of the shim, which
  talks through `window.ipc.postMessage`. The page's host is fixed when the session is made, never read from a message,
  and `ws_target` builds the path, so a page reaches only its own arrow. A new document (`hello`) closes the sockets the
  one before it left open.

## 2026-11-09 — Who updates what

- An update of Quiver, an update of Core and going back to an earlier Core are lifecycles in `ARROW.md` that quiver.core
  runs. Desktop supplies `QUIVER_RELEASE_ASSET_URL` and `QUIVER_RELEASE_CHECKSUM` and asks for them over Core's API.
- The Core that ships beside the app is fetched when a bundle is built (`cargo xtask fetch-sidecar`).
- There is no tray and there are no deep links.
- `quiver-e2e` is a crate of its own because the app (feature `e2e-bridge`) and the tests that drive it share the wire
  types of the bridge.

## 2026-11-09 — Installed names

What installs, updates and removes Quiver is text in the published `ARROW.md`, not code: `pkill -x quiverdesktop` and
`taskkill /IM quiverdesktop.exe`, the commands that detect Quiver on each system, `%LOCALAPPDATA%\Quiver\uninstall.exe`,
and the lookup of the sidecar (`quiver[.exe]` beside the running executable, `LocalConfig::bundled_next_to_current_exe`).
An installed Quiver only updates in place while these names stay. So `cargo xtask package` installs the app as
`quiverdesktop[.exe]` and quiver.core as `quiver[.exe]`, both in one directory, whatever cargo calls the binary. The same
holds for the identifier `com.rabbytesoftware.quiver`, the names of the settings files and the keyring's service
`quiver.desktop`: under another name nobody would find their settings again. The binary of `quiver-app` is called
`quiver`, so in `target/debug` the sidecar can't lie beside it under its own name.
Asset names stay selectable by `quiver-release`: `Quiver_<v>_<arch>.AppImage`, `Quiver_<v>_universal.dmg`,
`Quiver_<v>_x64-setup.exe`, plus `checksums.txt` (sha256sum format).

## 2026-11-10 — The end-to-end bridge, the gate and the runtime

- **Pointer input for the e2e bridge goes through the OS.** GPUI 0.2.2's `Window::dispatch_event` returns a private
  type and cannot be called from outside the crate. Keyboard input uses `Window::dispatch_keystroke`; mouse and wheel
  events are injected with `xdotool` (X11), so they also exercise the platform input path. macOS and Windows have no
  pointer driver yet (the bridge reports a clear error there).
- **Screenshots** shell out to ImageMagick `import` (Linux), `screencapture` (macOS) or PowerShell (Windows): GPUI
  cannot read back its own frame buffer.
- **cargo-deny / cargo-audit.** Every ignored advisory is an "unmaintained" notice for a crate that arrives only through
  GPUI, wry or the keyring stack (see `deny.toml`), and none can be replaced without a fork of
  those. `cargo audit` still prints "unsound" warnings for `glib 0.18` and `rand 0.7` (transitive, via wry/GTK and GPUI); they are warnings, not vulnerabilities, and are re-checked on every
  GPUI bump. `NCSA` is allowed for `libfuzzer-sys` (build-time only).
- **Secret Service is required on Linux**, by the `keyring` crate. The e2e box starts
  `dbus` + `gnome-keyring-daemon`. No file-based fallback was added: that is a security decision for the owner.
- **Tokio context on the UI thread.** `app::run` enters the services' runtime for the whole GPUI thread, and the state
  streams capture a runtime handle when opened (a bare `tokio::spawn` from the UI thread panicked on Update).
- **Daemon reaping.** The sidecar supervisor reaps the daemon child on exit even while a supervised arrow keeps the
  stdio pipes open; otherwise quiver.core's `kill(pid, 0)` liveness probe sees a zombie for the full 90 s swap timeout.
- **After a reconnect the runtime overlay is dropped before the re-read** (`ArrowStore::forget_live_state`). Kept, it
  would show "updating" or "running" for ever after Core replaced itself.

## 2026-12-23 — Bodies grouped by subject in `quiver-state/src/dto`

The RFC lists the new bodies directly in `dto/`. With one type in each file that is more than 15 files, so they are in
`dto/download/`, `dto/extension/` and `dto/methods/`, and each folder's `mod.rs` exports its types.

## 2026-12-23 — The theme's colour maths comes from Zen Browser, through Crowbar

Crowbar already ships the Manual theme (dots on a colour field, strength, texture) as two crates it ported from
Zen Browser 1.24.3b. Quiver takes that working code with its tests instead of writing its own.

- **Licence.** Those two crates are MPL-2.0 and Quiver is GPL-3.0. MPL-2.0 allows that mix as long as the files stay
  under MPL-2.0. Our code carries no file headers, so each folder that comes from them holds the licence text and
  Zen's notice: `crates/quiver-theme/src/gradient/` (maths, presets and the texture images) and
  `crates/quiver-ui/src/theme_picker/` (the four Manual controls). Our own code goes in
  those folders only where it changes theirs (the Windows veil does), and code taken from them never leaves them.
- **Kept close to its source.** The names and the split into files are Crowbar's, so a fix there can be carried here.
- `deny.toml` allows both. The workspace says `GPL-3.0-only` and the two crates `GPL-3.0-only AND MPL-2.0`.
- `quiver-theme` is built optimised in the dev profile: it works through every pixel of a picture.

## 2026-12-23 — What is painted behind the window

The window is see-through on macOS and Windows and opaque on Linux, as Crowbar's is. `WindowCoat` in `quiver-theme` says
what lies behind the sidebar and the page, and `WindowPaint` paints it:

- **Manual** is Crowbar's gradient and texture. With no colours picked it is Crowbar's blank: clear in light and black at
  0.4 in dark on a see-through window, the greys 233 and 19 on an opaque one.
- **Auto** paints the ground of the art's tint at the strength Crowbar gives a picked colour at its default, 0.454, and
  solid on Linux. Grey art paints the blank.
- **Windows** gets a veil below that. macOS tints its glass for light or dark; GPUI's blur on Windows does not, so
  dark text could stand on a black wallpaper. `Backing::Untinted` names that glass, and its veil is the ground Crowbar
  assumes for the mode, at 0.60 in light and 0.35 in dark (`crates/quiver-theme/src/gradient/backdrop/veil.rs`). The
  ink of a Manual theme is solved over the veil with a black and with a white desktop behind it. macOS keeps Crowbar's
  values.

Lowest contrast on Windows over pure black and pure white, in steps of 0.05 (a veil of 1.00 hides the desktop):

| Look | Rule | Light | Dark |
| --- | --- | --- | --- |
| No colour picked, Auto with grey art | main text 4.5:1 | 0.60 (4.77) | 0.35 (4.54) |
| Auto, hues around the circle | main text 4.5:1 at the pair above | 8.33 | 4.87 |
| All of these | muted text 3.8:1 on a row's wash too | 0.95 (4.05) | 0.80 (4.13) |
| Manual, every preset that can | main text 4.5:1 | 0.90 | 1.00 |
| Manual, every preset that can | muted text 3.8:1 on a row's wash too | 1.00 | 1.00 |

- **Muted text at 0.60 and 0.35** got 1.96:1 in light and 2.28:1 in dark with no colour. So on `Backing::Untinted` the
  sidebar's muted text is a mix that takes 90% of its main text. macOS and Linux keep their muted text.
- **See-through ink.** Text and icons on the sidebar have solid colours, with one exception the board gives: a tab of
  the mode bar that is not picked is the sidebar's text at 70% (`.modes button`). It is under the 3:1 of an icon in
  the worst case on Windows. The sidebar's old tab strip has it too until the mode bar takes its place. The clear
  button of the search field only has a see-through ground on hover (12% of the text, `.cb:hover`); its icon is solid.
  Off the sidebar, what the board fades is faded as much: a running method's step (60%), a tab's count (70%), the
  symbol of a parent's badge (55%) and the owner's name on drawn art (80%).

Lowest contrast of those, with no colour and in Auto over 24 hues. `quiver-theme`'s tests hold the Windows values,
rounded down to a tenth:

| Text | On | Windows, light | Windows, dark | Linux, light | Linux, dark |
| --- | --- | --- | --- | --- | --- |
| Muted | the sidebar | 4.47 | 4.26 | 5.94 | 8.05 |
| Muted | a row's wash on hover, 8% of the text | 3.96 | 3.66 | 5.07 | 6.68 |
| A tab not picked, 70% of the text | the mode bar's wash, 7% of the text | 2.93 | 2.80 | 5.62 | 7.39 |

- **Manual at 0.60 and 0.35**, over the 63 presets at strengths 0.3, 0.55 and 0.8 with the sidebar on either side: 37 of
  378 looks in light and 230 of 378 in dark have main text under 4.5:1 (lowest 3.42 and 2.16).
- **Manual at 1.00** still leaves 1 look in light (4.47) and 36 in dark (lowest 3.58) under 4.5:1. All blend three
  colours: one ink cannot read on all of them, and the same is true in Crowbar.
- `quiver-theme`'s tests hold the first two rows for the pair in use, and muted text. The final pair is chosen on a
  Windows machine with real wallpapers.

## 2026-12-23 — What GPUI 0.2.2 makes the component kit do

- **Layers.** GPUI aborts the process when a deferred element draws another one, and a dropdown inside a dialog is that.
  `surfaces/layers/` hands a nested layer to the one around it, which draws it after its own content. GPUI compares the
  ids around an element with the ones it had when it was laid out, and a debug build panics when they differ. A late
  layer therefore takes the ids along and has them again when it is drawn. What is nested in a dialog or a sheet is
  drawn inside its popup, so it counts as inside: it can have the keyboard, and Tab stays with it.
- **Dialogs over each other.** Only the one on top has the keyboard, which is the one that was drawn last. When it
  goes, the one below gets the keyboard back at the field where it was. If each open dialog took it, they would take it
  from each other on every draw without an end. When the last one goes, closed or no longer drawn, the keyboard goes
  back to what had it before the first one opened, unless it has moved on by itself. A dialog names its first
  field with `first_focus`: one that gives it the keyboard before it is drawn hides who had it, and a debug build says
  so.
- **A name that is too long** is a `CutText`. GPUI's own ellipsis measures a text at several widths and shortens its
  list of fonts at the first one, so at the real width all but the first letters had another font and the ellipsis was
  cut off itself. `CutText` cuts once, at the width it is drawn in.
- **A field with the keyboard** asks its editor for the focus. `in_focus` of GPUI means the opposite: that something
  around the element has it.
- **What takes the keyboard comes into view**, fields included. GPUI keeps one wish to scroll for the whole window, so a
  scroll area sets an earlier one aside before its content is laid out and gives it back afterwards: it moves only for
  what stands in it. What is under the pointer moves only when it is cut.
- **The place in the order of Tab is kept.** A button that is disabled stays in the order, though Tab doesn't stop there.
  When the control that had the keyboard has gone, such as a reset or Retry that was pressed, its row of Settings has
  it, or the page when the row has gone (`KeepsPlace`), and Tab goes on to the first control there. No control gets it by
  itself, not even a disabled one, which could be enabled a moment later: the second Enter of two would start an update
  or turn the switch back. Whoever names another place goes first. GPUI would begin at the top of the window. It tells
  nothing of what goes while the window is behind another one, so a place remembers what had the keyboard last until the
  window is active, and looks then whether it is still there.
- **Dialog width** is in pixels: a percentage width measured a wrapping description as one line and squeezed the
  footer out.
- **Scrolled content** is at least as wide as its viewport, so a page with one tile does not shrink its headers.
- **Letter spacing** does not exist in GPUI. `text/shaped_text.rs` shapes the line and paints every glyph further along.
- **Text styles** are merged field by field (`style/style_merge.rs`): GPUI's own refinement replaces the whole style,
  and a caller's size erased a filled button's colour.

- **Which glass it is** comes from the window as it was made: `system_backing()` says what the system offers, the code
  that opens the window hands `install` what it got, and everything else reads `QuiverTheme::backing`.

## 2026-12-23 — Which art Auto takes its colour from

A page names its art (`NamedArt` in `quiver-state`), and `ArtCache` answers with a colour:

- **Opened**: an arrow's own page. It is also what a page that names nothing shows, until the next arrow is opened.
- **Shown**: the featured arrow in Discover, the app a search is inside of, a collection, the first of the downloads.
- **Nothing**, before any arrow was opened: the board's resting green.

A collection has the colour of its banner's edge, or else that of its icon, or the hue of its name when it has neither or
neither could be read.
While it is being read the window keeps the colour it has.

An arrow's page reads its art from its own row in the library until its details arrive. A route that names a version
takes that version's row and no other.

## 2026-12-23 — Pictures at the pixels they cover

- A drawing is made at most 4096 pixels long, whatever size it says it has. A bitmap may take 128 MiB while it is
  decoded; one that needs more is not shown.
- A download stops at 32 MiB. The bytes are counted while they arrive, whatever the header says.
- The pictures drawn for the screen and the files they came from take at most 128 MiB together. Over that, the ones
  not used for longest go, also while the window is resized. A file that went is downloaded again when its picture is
  needed at another size.
- At most 1024 pictures that failed, and sizes only seen in passing, are remembered. The file of a picture that failed
  is not kept.
- A picture that could not be read is not asked for on every frame. It is asked for again when another page is opened.

## 2026-12-23 — The toast

- It comes in as on the board: it fades in and rises 10 pixels in 0.4 s on the board's spring. The board also grows it
  from 96% of its size. GPUI 0.2.2 cannot scale an element, so that part is left out.
- There is one toast. A new message takes the place of the one shown, without a second entrance, and gets the whole
  2.6 s.
- It is never wider than the window less 20 pixels on each side. A longer message wraps.

## 2026-12-23 — A button held down

The board shrinks a button to 97% while it is pressed (`.btn:active`). GPUI 0.2.2 cannot scale an element, so a
button's fill, border and focus ring are an absolute layer behind its label (`buttons/plate.rs`), and holding the
button down moves that layer 1.5% in from each side. The label and the space the button takes stay as they are, and
the change is not animated. The icon buttons of a banner are the same button on the board and do the same. Every other
control, and the running method's progress in the banner, does not.

`no_pointer_focus` now stops the focus after the press is heard: GPUI does not mark an element as pressed once a click's
default action is prevented.

## 2026-12-23 — The window is see-through as Crowbar's is

- macOS: a transparent window with a `HudWindow` blur view behind GPUI's, from `window-vibrancy`. The view's light or
  dark is the app's, not the system's. If it can't be made, that is logged and the window works without it.
- Windows: GPUI's `Blurred`, which adds no tint. Linux: opaque, with the system's frame.
- Crowbar is on a later GPUI. In 0.2.2 `Blurred` on macOS uses a private call and its own material, so the view is ours.
- GPUI 0.2.2 on Windows composes its picture above child windows, in an opaque window too. A web page shows only where
  GPUI paints nothing. If a page can't be seen on a machine, `WANTED` in `window/presenting.rs` is the one switch: it
  sets `GPUI_DISABLE_DIRECT_COMPOSITION` before GPUI starts and makes every window opaque.
- The manifest for per-monitor DPI and the current common controls comes from GPUI's default feature `windows-manifest`.
  A second one in `quiver.rc` would stop the link.

## 2026-12-23 — An arrow opens in a window of its own

From the RFC of the look:

- Starting an arrow opens its window and closing the window stops the arrow, so what a person sees is what runs.
- An arrow is never shown inside Quiver's own window.
- Nothing limits how many are open. To close a page is to stop its arrow, which Quiver must not do on its own.
- A restart keeps the window and loads the page again when the new run answers. Closing and opening it would lose its
  place and take the keyboard from what the person does meanwhile.
- The window lives in `quiver-app/src/arrow_windows`, above `services` and `window`. Inside `services` it made those
  two and the menu depend on each other.

## 2026-12-23 — Closing, quitting and the menu bar

- `quit_soon` quits in a task of its own. On X11 the close button's handler runs while GPUI holds its client's state,
  and `quit` borrows that state again, which is a panic. The task runs once the handler has returned.
- The keys of the Edit menu are bound in the context `QuiverPageEdit`, which no element has. The bindings exist so
  that the menu's items carry their keys. AppKit then sends `cut:`, `copy:`, `paste:` and `selectAll:` to whatever has
  the keyboard, a web view included, and GPUI never takes the keys itself.
- The Edit menu has no Undo and Redo: AppKit takes the keys of a menu before the app sees them, and its Undo knows nothing
  of the app. Close stays in the Window menu.
- About is AppKit's own panel and Services the system's own submenu.
- `HttpTransport::new` can't fail. Without a TLS backend every request answers with the reason.

## 2026-12-23 — Pages: hidden until loaded, whole pixels, their own keys

- wry's background colour does nothing on macOS, and a web view is white until it draws. The page lies hidden in a
  view painted with the window's colour. wry reports the start and the end of a load but no failure, so `LoadWatch`
  stands in front of wry's navigation delegate, passes on everything but downloads, and hears failures and a dead web
  process as well. A limit of 3 seconds covers a load that never ends. On Windows and Linux there is no limit: the web
  view has the window's colour and is never hidden, and to end the wait would only turn a slow page white.
- `blob:` and `data:` pages are refused: they aren't the arrow's own address, and no arrow is known to need them. The
  RFC allowed them and follows this ruling from draft 22 on.
- On Windows and Linux Quiver listens for a page's messages itself instead of through wry's `ipc_handler`. wry reads
  the page's address as an HTTP address and panics if it isn't one, so a page could stop Quiver with a `blob:` address
  or one longer than 65,534 characters. wry still sets up `window.ipc`. On macOS wry handles that error, so its
  handler stays.
- `PageUi` stands in front of wry's UI delegate on macOS. wry doesn't hear `window.close()` there and has no
  JavaScript dialogs, so `alert` did nothing and `confirm` was always false. WebKit raises an exception if a dialog is
  never answered, so `DialogAnswer` answers no when it is dropped. On Windows and Linux wry destroys the web view of a
  page that closes itself, so Quiver listens as well and closes the window.
- wry gives WebKitGTK a colour out of 255 where it wants parts of one, so on Linux the colour is set on the web view
  directly.
- A page's edges are rounded in pixels of the screen, each edge on its own, so neighbours share an edge. They are
  rounded again when the window moves to a screen with another scale.
- GPUI's view on macOS takes every key of its window. `page_keys` replaces `performKeyEquivalent:` and `keyDown:` on
  that class once and hands keys to the page while a page has the focus.
- On Linux the web view is in another X11 client's window and GPUI holds the focus. `quiver-platform::linux` gives the
  page the X focus and listens for its loss, as Crowbar does. Only pages in their own window take it.
- A key script in the page was rejected: the page could send the same message and quit Quiver.

## 2026-12-23 — Why the unsafe blocks of the windows are safe

- `macos/host_view.rs`: the pointer is the live window's view, taken on the main thread and retained at once.
- `macos/page_keys.rs`, `method_swap.rs`: the replacements have the signatures AppKit declares for those two methods,
  and the old methods stay on the class under the names the replacements call.
- `macos/load/load_watch.rs`, `page_ui/mod.rs`: wry's delegate is retained as long as ours. The web view holds its delegate
  weakly, so the page keeps ours. The methods have the signatures WebKit declares, and WebKit calls them on the main
  thread. The text a `prompt` answers with outlives the call that hands it over.
- `macos/page_saving/`: a download holds its delegate weakly, and `LoadWatch` keeps ours as long as the page. WebKit asks
  for a place once and wants one answer. `PlaceAnswer` gives it once, and answers no when it is dropped.
- `macos/quitting.rs`: the class is the one of the live delegate, asked on the main thread. `class_addMethod` adds and
  never replaces, so a GPUI that brings the method itself keeps its own, and Quiver says so in the log. The function has
  the signature AppKit declares for `applicationShouldTerminate:`, and `Q@:@` is its encoding on 64-bit systems.
  AppKit passes the running application, and a null pointer is taken for none.
- `macos/finished_download.rs`: posting a notification needs a name and a text, and both outlive the call.
- `macos/kept_view.rs`: the view is retained on the main thread. The value may go to another thread, where nothing
  touches the view: it is used and released on the main thread only, and dropped elsewhere it stays retained.
- `native_menu/system_menu.rs`: muda's pointer is a live `NSMenu`, and `SystemMenu` is nothing but one. muda's menu
  outlives the call.
- `windows/menu_tone.rs`: entries 135 and 136 of `uxtheme.dll` have no name in the system's headers. tao, a window
  library, uses 135 with the same signature. If either is missing, the menus stay as the system has them.
- `windows/task_dialog.rs`: the texts, the buttons and the place for the answer outlive the call, which returns only
  when the dialog has closed. The window may have gone by then, and the call says so.
- `embedded/parent/source.rs`: a raw handle is sent between threads as a number and used on the page thread only. On
  Linux its page is gone before its window: the window is hidden at once and removed when the page is told gone. On
  macOS and Windows the page may go after its window, because closing only queues that. On macOS `KeptView` keeps the
  view alive until then. On Windows the system destroys a child window with its parent, and what wry then does with the
  old handle fails and is ignored.
- GDK ends the process at an X error nobody expects. When a page closed, GTK's last requests could still lie in its
  buffer when the window was destroyed, and the X server refused them. So Quiver ended now and then with an arrow's
  window. A page is told gone after GTK's thread has done what was queued before at the same priority or a higher one,
  and the X server has answered what GTK asked until then. Work of a lower priority may still come later. For that, and
  for whatever else X refuses, an error trap stays on GTK's display: such an error is a line in the log.
- When a window closes, Quiver's own thread doesn't wait for GTK's. A GTK thread that hangs leaves a hidden window
  behind and nothing else.
- Quitting waits at most 3 seconds for the pages and their files, says so in the log when they aren't done by then,
  and ends. That happens in the clean-up at the end (`clean_up_first`), after the windows are gone. A task can't do
  it: on Linux and Windows GPUI ends its loop with the last window, and no task goes on after that. For the same
  reason the pages of macOS and Windows end there directly and not through their queue.
- `embedded/native/windows/`: the calls are WebView2's own COM methods on the thread that made the web view, with
  pointers to live local values. The texts they return are the caller's to free, and `take_pwstr` copies and frees
  each once. `GetKeyState` has no precondition.
- `embedded/native/windows/downloads.rs`: WebView2 is asked to wait (`GetDeferral`), and the deferral is completed in
  a later job of the same thread, when the files thread has found a place. The arguments, the download and the
  deferral are counted references, which that job holds. It runs once: with the place, or with a refusal when the page
  goes first.
- `services/native_menu/`: the window handle is the one the click came from, and that window is open while its menu is.

## 2026-12-24 — A page's dialogs, links and redirects can't hold Quiver

- By default AppKit refuses to end an app while a sheet is open, and that also stops a logout. The sheets of pages
  allow it. Quiver ends the open dialogs of every page before it quits, and a page that goes ends its own. The answer
  is no each time.
- Cmd+Q, the Dock's Quit and a logout all reach AppKit, and AppKit asks the app's delegate with
  `applicationShouldTerminate:` first. GPUI's delegate doesn't have that method, so Quiver adds it, ends the dialogs
  there and answers yes. It was rejected to do that in `quit_soon`, which the Dock and a logout never call. GPUI asks
  AppKit to quit in a later turn of the event loop, so its state isn't borrowed while a sheet closes.
- A page that asks for ever would otherwise keep its window from being closed. Browsers offer to stop such dialogs.
  Quiver stops them after 3 in a row, because a question about the questions is one more dialog.
- The headline is the arrow's name, so that a page's text doesn't look like a question of Quiver's.
- One link a second and page goes to the browser. Without a limit a page could open hundreds of tabs. It is counted
  for each page, so one arrow can't use up another's turn.
- The answer at the end of a redirect is kept for the page that is sent there. To ask the arrow again would send some
  requests twice, and would show the answer to a `GET` after a form. The small page names only the path, because wry
  calls the arrow by another origin on Windows than the web engine does.
- The kept answer goes with the page's window and after 10 seconds. It can hold what a person typed into a form, so it
  isn't left in memory until the next page load.
- A redirect is read against `http://localhost`, the name quiver.core gives an arrow. Against the page's own address
  `//host/x` meant something else on each system.
- `ArrowView` stays in `quiver-app/src/arrow_windows` and not in `views/`: it closes its window and takes its header's
  height from `window`, and `window` builds the shell out of `views`, so in `views/` it would close a circle.
- `tone_of` lives in `services`, below the windows and the views, which both need it.

## 2026-12-24 — An arrow's page saves its own files

- The released Quiver saves whatever a page offers, because wry allows every download. To refuse them all would have
  taken something away. Quiver keeps them, but only for the arrow's own files, one a second, so a page can't fill the
  folder in one go.
- The name a page suggests is only a name. An absolute one would replace the folder, so Quiver keeps the last part of
  it, cleans that and joins it to the folder itself.
- A leading dot is taken off that name, so a page can't put a hidden file in Downloads: `.env` is saved as `env`.
- WebKit gives the name as the page gave it. WebView2 numbers a name that is taken in Downloads before Quiver sees it,
  so `a.txt` comes as `a (1).txt`. On Windows `page_downloads.rs` takes that number off and Quiver gives its own. The
  lowest number that is free was given, so it is taken off only when the name without it and every lower number are
  there. A page that means `a (1).txt` itself, while `a.txt` is there, gets the number in Quiver's place too: the two
  can't be told apart.
- A name counts as taken when a file or a link has it, or when a running download was given it. Capital letters don't
  make a name different, because they don't on macOS and Windows. A place is free only when the system says "not found".
  Any other error refuses the download. When a download ends, well or badly, its name is free again. When somebody took
  `a (1).txt` before that download ended, the file becomes `a (2).txt`.
- On macOS and Linux a file is written as `<name>.part` beside its place and gets its name when it is whole. So what is
  cut off, by a closed window, by an error or by a Quiver that is killed, never lies there under its final name. A
  `.part` stays only after a Quiver that ended without closing its pages. The name is looked at again at the end, and
  whoever took it meanwhile keeps it. WebView2 does the same by itself, so on Windows it is given the final name.
- Which download ended is known by its file, not by its address: one `blob:` can be saved twice at once. WebKitGTK and
  WebView2 name the file. WebKit on macOS names none, but gives the same object at the start and at the end, and
  `native/macos/downloads.rs` keeps the file of each. So a refused download that comes back as a failed one is never
  taken for another that runs.
- A page that closes still says which files it couldn't save, so a closed window's messages are heard until the page
  says that it is gone. That doesn't wait for a handler which wry may keep. What the engine breaks off because the page
  closes isn't told.
- Quiver answers each system's web view about downloads itself. wry looks for a free name on the disk on the thread
  that draws and wants an answer at once. On Linux it says "failed" for every download after the first one that
  failed, on macOS it names no file, and on Windows it hides WebView2's own window for downloads (`SetHandled(true)`).
  When it is given no handler it allows every download. So its own is taken away first (`saving_nothing` in
  `embedded/page/mod.rs`). On macOS wry only lets a link become a download when it has a handler, so there it has one
  that refuses, and `LoadWatch` gives each download to Quiver's `PageSaving` before wry can.
- A Downloads folder on a network that hangs must not hold up a window. So the files are looked at, reserved, renamed
  and removed on a thread of their own (`FilesThread`), in the order it was asked for. `DownloadDesk` stands between
  the page's thread and that one. WebKit, WebKitGTK (2.40 and later) and WebView2 all wait for an answer that comes
  later. A page that goes refuses what still waits, and its half files are removed on that thread too. What ended
  before the page closed still counts. Quitting waits for that thread too, within its 3 seconds.
- A person sees a finished file in the system's own way: the Dock on macOS, WebView2's window on Windows, nothing on
  Linux. A failure is told by the system's own alert on the arrow's window, with the name of the file, because that is
  where the person looks. Several are told one after the other, and none that has a name twice at once. When the alert
  can't be shown, a toast in the main window tells it. The alert ends with its window, on macOS before the window
  closes, because GPUI closes a window without ending its sheet. Toasts then tell what nobody has answered yet, one by
  one. What a person cancels in WebView2's window is no failure, and neither is what ends with its page.
- The time of a toast runs only while the main window is the active one, and begins again when it comes back. A window
  that is hidden draws nothing, and one that is covered may go on drawing, so drawing alone doesn't say that somebody
  can see it.
- At most five files wait to be told at a time, and at most five toasts for them. The rest is only logged, so a page
  that asks for hundreds of files can't bury its window under alerts.
- A second file within the second is refused and told in the same way. The same address or the same name again isn't
  told but logged: that is a double click, and the file is being saved. Many pages make a new `blob:` for each click, so
  the address alone doesn't say it. WebView2 numbers a name that a running download has, and that number is taken off
  too, before whichever dot it stands. The price: of two different files with one name in one second, or of `a.txt` and
  `a (1).txt`, the second is only logged.
- WebView2 offers to resume a download that broke off. Quiver has told its failure and freed its name by then, so it
  cancels it. One that the person paused stays paused.
- There is no limit for the size, but a disk with less than 1 GB free counts as full. That is looked at when a download
  begins. One that fills the disk later fails like any other.
- Each saved file is marked as coming from the web: `com.apple.quarantine` on macOS, `Zone.Identifier` on Windows. It is
  done file by file, because `LSFileQuarantineEnabled` would mark every file that Quiver writes. A disk that can't hold
  the mark keeps the file without it, and that is logged.
- Windows follows a `.lnk`, `.url`, `.scf`, `.local` or `.library-ms` as soon as somebody looks at its folder or starts a
  program beside it. They get the ending `.download`, as browsers do. The whole path stays within 260 characters there,
  and the name gives up its own letters for that, never its ending.
- On Linux a `blob:` download starts as a page load, and WebKitGTK doesn't say whether the link asks for a download. When
  the load is allowed, WebKitGTK makes a download of it if the link does. If not, it comes back with an answer to show,
  and that is refused. So a link to a `blob:` without `download` does nothing, as on macOS.
- Quiver could fetch a file from the arrow's own address itself where WebKit can't. That isn't built.

## 2026-12-24 — A remote Core that moved from http to https

- Before Quiver sends anything secret to an `http` or `tcp` remote, it asks two things without a token and without
  following a redirect: `<address>/v0/health`, and when that answers over http, `<address>/versions`. Nothing else goes
  out until the address is settled. That happens when a remote is added, before the pairing code is sent, and whenever
  Quiver connects to a saved one, before its token is sent. `settled_address` in
  `quiver-core-client/src/remote/address.rs` decides.
- `/versions` is asked because many proxies leave the health check on http and redirect everything else. Core answers it
  without a login and counts it for nothing: its only limit is on redeeming pairing codes. A 401, a 404 or any other
  answer about the versions leaves the Core on http.
- One answer moves a remote: a 301, 302, 307 or 308 to the same address over https. The host and the path must be the
  same. The port is 443 when the old address had the default one, else the same port. Then the health check must succeed
  over https with a valid certificate. The https address is used and saved before the token goes out, and nothing brings
  it back to http.
- No answer, an error, a redirect to another place: the address isn't settled, and nothing but the health check has been
  sent. When a remote is added, that ends it. A saved remote is switched to all the same and shows as disconnected, as
  one saved with https does.
- Settling belongs to the transport of a saved `http` remote (`remote/settling_transport.rs`). Every request waits for
  it, requests that come together share one try, and the next request after a failed try starts another. So every look at
  a remote that is down settles its address on the way, and none of them carries a token before that. An https address is never asked over http again.
- A Core can begin to redirect while Quiver is connected, and a proxy can redirect only some paths. The request that
  meets the redirect has carried its token over http, and nothing can take that back. `HttpTransport` refuses the
  answer with `Error::Moved`, for whole answers, streams and WebSocket upgrades. A redirect of Core's own paths to any
  https address on the same host counts, so also one to another port or to a login page.
- What was learnt belongs to the server, a host and a port, not to one connection. `HttpsOnly` in the manager holds it
  until Quiver ends. From then on no remote on that server, saved or new, sends a token or a code over http, and its
  health is asked over https only. A transport that was settled over http before counts for nothing any more, also one
  whose settling was still under way. It isn't saved: after a restart the two questions without a token come first
  again, and a token goes over http once more at most.
- While no Core answers over https, the remote isn't connected, even if a proxy leaves the health check on http. The
  error is `Error::OnlyOverHttps`. Adding or switching to such a remote is refused with "<host> redirects to https, where
  no Quiver answers".
- That has a price. A remote whose proxy sends one path of Core's to a login page over https is Disconnected as a whole
  until Quiver ends, also after the proxy was mended. A token over http is worse than a restart.
- A redirect that meets the pairing code is the same. The https address is asked for its health and the code is redeemed
  there. It goes over http once at most.
- A request that changes nothing is then sent once more, but only over https. One that changes something isn't: it may
  have done its work before it was redirected.
- An arrow's page under `/v0/ui/` may redirect to an https service of its own, so such a redirect goes to the page. Only
  the requested address itself over https doesn't (`Error::PageMoved`), because a proxy in front of Core may have moved.
  Core's health is asked over https at the connection's own address, without a token. If Core answers, the whole
  connection moves and the page is asked for again over https. If not, that page alone fails, and `RefusedPages` answers
  every further load of it without sending anything. It remembers 100 pages of an arrow, without their queries. An arrow
  with more gets no page at all over http until Quiver connects again, so the list can't grow without end.
- Any other error over http has the address settled again before the next token: the two questions it costs are cheap.
- A remote that moves takes every other saved remote at the same address along. They would find the redirect on their
  own, but each only when it is switched to.
- The transport hands a new address to an `AddressBook`. The manager's one saves it before the token goes out, and tells
  the screens once no switch is under way, so they get the right active connection. `SavedRemotes` owns the saved
  remotes and the lock every change of them is made under, because this one can come at any moment.
- Continue in the dialog hands back the address it settled, and Add uses that one, so a Core found over https isn't
  asked over http a second time. An answer about an address that is no longer typed is dropped, or the code would go to
  the old one.
- A remote can be removed while a switch to it settles. The switch looks for its entry when it puts the connection in
  place, under the lock of `SavedRemotes`, so no removal comes between the two. It ends with "not found" when the entry
  is gone.
- https is never tried without a redirect, now or earlier on that server. A Core that answers over http without one stays on http, as before.
- What a person sees when the certificate isn't valid: "The certificate of <host> isn't valid", under the address in the
  dialog for a new remote and in the alert at a switch. The connection in use stays in use. That is so for an address
  saved with https too.
- reqwest doesn't say that a certificate was the reason, and the text of the error differs per system. So after an error
  of TLS `transport/http/certificate.rs` makes two handshakes of its own and sends nothing over them. The certificate is
  the reason only when the one that checks it is refused and the one that accepts any goes through. Each has 10 seconds
  of its own, outside the time a health check has, so a slow computer isn't reported as down. They go to the host
  itself, not through a proxy of the system: when they can't get there, the other text shows. They are made when a
  connection is added, checked or switched to, not after every request.
- The time a request, a connection attempt and a health check may take is handed in. Tests of a limit hand in a short
  one and all others run with the shipped ones, so a slow machine doesn't fail them. A request may take 330 seconds,
  more than the 300 of `ANSWER_LIMIT`, or `TransportCoreApi` would never get to give its own answer. That limit holds the
  wait for the active connection too: a switch can hold its lock, and a wait outside the limit would never end.
- `HttpTransport` leaves out the `Host` of a request it passes on. It names Quiver's own address, and a server that
  hosts several names would take the request for another one.
- The tests run a server that speaks http and https on one port, with a certificate from an authority made for the test.
  `web_client` trusts that authority in this crate's tests only. The check of the certificate stays on.
- `drain_request` reads a whole request before a test server answers. A socket closed with unread data is reset, and on
  Windows the client then loses the answer.
- Log lines name a remote by its id, never by its address, and a path without its query: an arrow's page may keep a
  token there. Errors of reqwest lose their address for the same reason. What Core writes to its standard output is
  logged at debug, because Core keeps a log of its own; its error output stays a warning, because the reason of a failed
  start comes out there.
- A pairing code is redeemed without a token. There is none yet: the answer to the code is where the token comes from.

## 2026-12-24 — The status of a connection follows the truth

- The streams are opened on `Ready` alone, so every connection is watched, local or remote, http or https. The label and the streams
  come back when Core does.
- `StatusKeeper` in `quiver-core-client/src/manager` is the only one that tells a status. A start or a switch takes a
  turn, and only the holder of the last turn is heard. So a watch, a start or a switch that is late can't overwrite
  what came after it. A status is told once, not at every look.
- `Watch` asks `/v0/health`. While the connection works it asks every 15 seconds and at once when a request, a stream or
  a WebSocket fails. Two misses in a row make it lost, 3 seconds apart, so one failed answer doesn't blink the label.
  Requests that fail together are one miss: a look answers every hint that came before it.
- While it is lost it asks after 3 seconds, then after 6, 12, 24 and every 30. What a person does goes out as a request
  of its own at once, and if that is answered the watch looks at once too.
- While no window can be seen it asks once a minute, and at once when a window shows again. Only a first miss is still
  followed by a second look after 3 seconds. Where the system doesn't say what can be seen, a window counts as seen.
- `quiver_platform::presence` knows what can be seen and tells what comes back. macOS sends notifications for both. On
  Linux one thread keeps one connection to X and hears when a window of Quiver is minimised or restored, so nobody asks
  the X server while an async worker waits. On Windows the windows are counted when the watch asks, a local call that
  waits for nobody. `window_care.rs` also tells the watch when the bounds of a window are reported, which gpui does
  when it changes its size and when it gains or loses the focus: on Windows that is how one that was restored without the
  focus is noticed. While a window was seen all along, that costs no look.
  While the connection isn't Ready, a window that gets the focus asks at once, also one that was in sight all along:
  whoever comes back to Quiver wants to know.
- The timer wakes at the next look that is due, not every few seconds, because each wake costs battery.
- After the computer slept it looks at once. macOS sends a notification, Windows calls back
  (`RegisterSuspendResumeNotification`), and on Linux a `timerfd` is cancelled when the wall clock jumps against the
  running one, which waking does. Without that a look could be up to a minute late: on Linux, macOS and Windows 8 and
  later a timer doesn't count the time asleep. A clock that is set by hand on Linux costs one look too many.
- What listens to the system belongs to `Returns`, held by `app::run`. When it goes, the observers, the thread and the
  callback go with it. On Windows a callback can still run while it is unregistered, so what it points at stays
  for the whole program, and it finds nobody to tell any more.
- Every turn of the keeper has hints of its own. A wake that came before a switch says nothing about the new connection
  and pardons none of its misses. One that comes between Starting and the first look of the new watch still does.
- Sleep is also seen as a gap: more time passed on the wall clock than the computer was awake for, or the timer rang 6
  seconds late. After sleep the first two misses don't count, so the network has about 6 seconds to come back. The third
  and the fourth do, so a Core that is gone shows Disconnected after about 9 seconds, plus the time the looks take. That
  is granted once, until Core answers again. macOS holds back the timers of an app in the background, and a busy computer
  is late too, so a pardon for every late timer would hide a Core that is gone. For a lost connection a gap starts the
  waits anew.
- `Disconnected` carries its reason. The keeper holds the error of the last look, and `Backend::problem` hands on the
  ones that have words of their own. The remote's row shows it. Another reason is told like another status.
- A look makes no handshakes to find a bad certificate, as a start does: it runs again and again.
- When the local Core comes back, Quiver enters itself in its catalog again. A remote never gets that. A local Core that
  died isn't started by the watch.
- A switch says nothing until the new connection is put in place: the old one works until then, and its status is its
  own. Then it says Starting, which connection is active, and how it went. When the new connection can't be put in
  place, the old one stays, its status is told again and its watch goes on. A lost host that is connected anew says
  Starting from the beginning, because there is nothing left to keep.
- Every start holds `switching`, and no lock on the active connection is held for writing across a long wait: tokio's
  `RwLock` is fair, so one waiting writer would stop every request. `shutdown` drops what is wished for before it takes
  `switching`, so quitting never waits for a computer that doesn't answer. It ends the watch before the connection, so
  the Core that is shut down isn't reported as lost.
- The ticks are handed in. Tests send them by hand, read how long each wait would have been and wait for nothing.
- `Ready` is said after the streams were opened, so it can be late. `streams.rs` counts the statuses that came since, and
  a late `Ready` is dropped. That is a count of its own. The generation of the streams doesn't change on `Disconnected`,
  because the list of arrows reports a failed read by it, and would stay on loading.
- A WebSocket over https goes through the TLS of the system, with its trust store.

## 2026-12-24 — One Quiver for each data folder

- Quiver keeps its settings and folders in memory and writes whole files. Two of them on one data folder would put each
  other's old state back. So a second start brings the first one's window forward and ends with success, before it has
  read or written anything there. That holds for a development build on the same folder too, and on macOS for one that
  is forced with `open -n`.
- What counts is the lock on `instance.lock` in the data folder (`File::try_lock` of the standard library). The system
  frees it when a process ends, however it ends. The file stays and means nothing by itself, so nothing has to be
  deleted after a crash.
- The lock is taken in `main.rs` before anything opens a file there. When it can't be tried at all, on a file system
  without locks or without the right to write, that isn't "another one is running": it is logged and Quiver starts.
- The doorbell is how the second one reaches the first: a socket on macOS and Linux, a named pipe on Windows, named
  after a hash of the folder. It knows one word, and that word can only bring the window forward. The answer comes after
  the window did, so a Quiver that is ending, whose window is gone, gives none.
- That hash is SHA-256, so `quiver-platform` uses `sha2`. The address has to be the same in two builds of Quiver, and
  the standard library's hash may change with the version of Rust.
- Without an answer the second one tries the lock and the bell again for 10 seconds. That covers the start after an
  update of Quiver itself, while the old one is still ending: the new one gets the lock as soon as it is free. After 10
  seconds it says that Quiver is already running and doesn't answer, and ends with a failure. On Windows that is a
  message box, because an app without a console has no other place before it has a window. On macOS and Linux it is a
  line on the error output, which only a terminal shows.
- The socket lies in `XDG_RUNTIME_DIR`. Without one it lies in `quiver-<user id>` in the system's folder for temporary
  files, made for this user alone. A folder there that belongs to somebody else, that others may enter or that is a link
  isn't used. Then there is no bell, the log says why, and a second start ends with the message. Only the first Quiver
  makes the folder.
- Names of pipes are shared by the whole computer, so another user could take the name first. The first Quiver makes its
  pipe only where nobody else has one of that name, and with rights for this user alone. When the name is taken it has no
  bell, and that is logged. The second one asks which process is at the other end and whose it is, and believes an answer
  only from its own user's. A first Quiver that was started as administrator is out of reach for one that wasn't, so the
  second one ends with the message.
- Windows lets a program come forward only if the one in front allows it. The second start is in front, so it gives the
  right to the process at the other end of the pipe.
- The demo takes no lock: it keeps nothing. The end-to-end tests have data folders of their own and run side by side.

## 2026-12-24 — One origin for each arrow on each host

The label of an arrow's page was a hash of the namespace alone. The same arrow on two hosts had one origin, and what its
page kept in the browser's storage on one host was there on the other. The label is now a hash of the connection's id and
the namespace, with a zero byte between them. Nothing is moved: what pages kept under the old label isn't found again. A
remote that is removed and added anew has another id, so its arrows start with nothing kept.

## 2026-12-24 — When a download finished

Downloads says "Today 1:24 PM", "Yesterday 9:02 PM", and the date before that. The day is that of this place, so the
offset comes from `chrono`, which GPUI's component crate already brings, for the moment the run ended and not for now:
a run from before the clocks changed keeps its hour. Twelve or twenty-four hours is what the system is set to
(`quiver_platform::clock`): the preferred hour format on macOS, the short time format on Windows, `LC_TIME` on Linux.
The time is the one at which Quiver heard of the end, for quiver.core sends none.
The time and the setting are read when the page opens, when a run ends, when the window becomes active (a computer that
slept may have missed a midnight) and when the day changes, not on each draw. Nothing on the page counts, so it is
drawn again by itself only at midnight. A system that does not tell its format is logged once and gets twelve hours.
On Linux the desktop's own setting (`clock-format` of `org.gnome.desktop.interface`) is not read, because nothing in
the app reads the settings portal yet.

The large card leaves out the "on disk" of the board: it would be the first number of "45.4 MB of 168.0 MB" again.

## 2026-12-24 — A card whose arrow has a job

While a job of its arrow waits, downloads or runs its steps, a card does not offer the same again: Get, Install and
Update go, from its button and from its menu. Stop and Restart stay until the
steps run. The badge of an arrow that does nothing else says the job, in the words of the Downloads page (Waiting,
Downloading, Paused); once the steps run it has the board's own "Installing…" or "Updating…". An arrow that runs keeps
"Running". `CardJob` in `quiver-state` decides it for every page.

A method that runs on an arrow at rest gives its card "Working…" and no button, and its menu has only Open: Core
refuses a start while anything runs. A method beside a running arrow leaves Open and Stop.

## 2026-12-24 — Opening an arrow's window from a page

A page asks `AppModel` for the window and `arrow_windows` opens it, as after a start. A page that called `arrow_windows`
itself would close a circle: the windows are built out of the views. So `ArrowWindowsState` keeps what was asked until
the next look, which follows at once.

## 2026-12-24 — How the page of an arrow is cut

`views/arrow_page` has a folder for each part of the page (hero, extensions, overview, side card) and one for each
window over it (settings, inspect), instead of one `parts` folder: a folder holds at most fifteen files. What the parts
say is decided in `quiver-state`, in `arrow_details/{banner,page,settings_dialog,inspect}`, and is built when a store
changes. The views keep the result and draw it.

Both windows live beside the page. Settings stays with the page when it is closed, so what was typed is there when it
is opened again, not saved yet, and masked again. It goes when the page is left. What was typed goes along when the
arrow is switched to another version, and not when another version is shown because the first one is gone. A save that
fails is told in the system's alert, with the names of the variables and never a value.

Both close when the arrow is gone, because they have nothing to draw.

A masked field is neither copied nor cut. `gpui-component` copies the text itself, so the kit's `Input` takes both
actions before the editor gets them.

## 2026-12-24 — An arrow that came with another

It is started and updated like one that is in the library: it is installed, so Install is not offered, and Add to
library is.

## 2026-12-24 — What an arrow offers

`Offer::of` in `quiver-state` says what an arrow offers now, for its card, its row in the sidebar and its page. A menu
asks Core for the arrow when it opens and waits at most 2 seconds. Without an answer it is made from the row, which
knows the state but not the methods, so the menu is shorter and never wrong.

A menu belongs to the host it was opened on. It isn't shown when the host changed while it was read, and a pick after
that does nothing, because the same arrow can be on both hosts. What is about the sidebar itself, such as hiding it, works
all the same.

The banner, the large card on Home and the button of a card take their main action from `Offer` as well. A card shows only
what fits where it is: Get, Start, Stop or Open in a list, and Install or Update on the page of an app. A card in a
list says Start while an update waits. An arrow that can't be started and has an update has no button there: the update is
in its menu and on its page. Whether an arrow can start is `ArrowDetail::startable`.

Before the page is read, a row and a card know what Core's library list says. A newer release is always the state
`outdated` there: Core sets it when it finds the release and again when a run ends. One thing the list can't say: Core
lists an arrow when a person added any of its versions, so a version that came as a dependency beside it looks added too.
Its page offers Add to Library, its row and its card don't.

## 2026-12-24 — Keys while nothing has the focus

GPUI sends a key to what has the focus, or else to the outermost element, which is outside `Root`. So `Root` never heard
Tab before the first click, or after what had the focus was gone. `menu/bindings.rs` binds Tab and Shift-Tab for that
case. A binding without a context counts as the deepest one, so it also acts where `Root`'s own would. Both do the same.

In an arrow's own window Tab belongs to the page: there it gives the page the keyboard, whatever of Quiver has the focus.
When what had the focus is gone, that window takes it back itself, or the key would go to Quiver's buttons.

GPUI takes a window out of its list while it handles a key. A command that asked for its window there got none, so Close
and Minimise did nothing. `in_active_window` now runs them right after the key.

## 2026-12-24 — The newest wish for a host wins

`ConnectionManager` holds one wish at a time (`manager/wishes.rs`). A switch asks for a host, prepares the connection
beside the old one and puts it in place at the end. A newer wish drops an older one until then:

- A switch that is dropped answers `Superseded`, which nobody is told. The same host twice is one switch.
- Going back to the host in place only drops the pending switch. If that host is lost, it is connected anew, and stays
  lost if that is refused.
- Removing the remote that is being switched to drops the switch as well. A new name is taken over at the end.
- A dropped start of another host is always followed by `teardown`. Dropping the future alone would leave the Core that
  it started. A dropped start of the host in place leaves its Core to that connection, which ends it when it goes.
- What a dropped switch learnt about an address is kept: that a server moved to https is saved when it is learnt.
- A lost local Core is started again in its own connection. A second connection to the same socket would be shut down
  together with the first one.
- The first start is a wish like any other, so a local Core that accepts and never answers holds no switch. A first
  start that comes after a switch does nothing.
- The streams of the old connection are closed before it is torn down. A reader that saw its Core end would announce a
  lost stream, and the page would connect again.
- The status doesn't wait for the old connection to end: the new one is in place and told before the old one is torn
  down. The next switch does wait for it. No lock on the active connection is held while a Core is asked something.
- The name of a remote is read from the saved ones, so a rename changes one place.
- `HostCrossing` numbers its asks. An answer to an older one never undoes a later press on the same host.

## 2026-12-24 — The end of a local Core

There is one `SidecarManager` for the local Core, whichever connection uses it. It ends only a Core of ours: one that
already answered belongs to somebody else.

**Whose it is.** `LocalConfig` makes one random id for each run of Quiver. A Core gets it in `QUIVER_STARTED_BY`, says it
in `/health` as `started_by`, and hands it on when it replaces itself.

- Right before it is asked to stop, `/health` is read. Only our id counts, so a Core that `quiver stop` and
  `quiver start` put in the place of ours is left alone.
- An older Core names nobody. It is ours while we hold its process, unless the one we started had named us before: then
  the one without a name is another Core. One that says that it starts is new enough to name us, so without a name it
  isn't ours either.
- A successor is ours by its id alone, so it is asked to stop only while its answer has that id. Silence isn't enough.
- A successor has no process we hold. It has ended when its socket refuses or somebody else has it, and it can't be
  killed.
- A successor that an earlier run of Quiver left has the id of that run. It is adopted and never stopped. That is
  intended: an update that ends after Quiver has quit leaves a Core that runs until the next Quiver uses it.
- All of this goes over the local socket only. A remote host is never asked who started it, and never asked to stop.

**One Core for a folder.** Core holds a lock on its folder from its first moment until its stores are closed.

- A second Core says `starting`, with "another Core still uses this folder" as the reason, waits for almost a minute and
  leaves. That is `Phase::TurnedAway`: the other one still closes, so ours is started again until it gets the folder. It
  is never shown as a failure. A Core that ends while it prepares its data is one.
- No Core is started before the one of ours that is leaving has ended. After 60 seconds it is killed. The minute runs
  from the request, whoever waits, and once more from the moment the Core begins to close, for only then it saves. A
  newer wish or quitting ends the wait and not the Core.

**A Core that starts.** It answers 503 with `starting` while it waits for its folder and while it migrates, and takes the
request to stop then.

- `starting` is an answer. It is waited for as long as it says so, it is asked to stop once, and it is never killed: the
  minute begins when it has stopped saying it. It leaves when its migration is done.
- A stop that lies in its queue is carried out though its sender has gone (tried with quiver.core at ef042e40).
- A 503 to any other question tells nothing, for an arrow's own interface answers it too.
- An older Core opens its socket before it migrates and is silent until it serves. One that never answered is therefore
  never killed at quitting. The request to stop is left with it, once. Retry and a switch end it only after the whole
  minute.
- A Core that never opened its socket refuses because it is still starting. It is asked again until it can take the
  request.

**What tells the state.** One rule, `Phase`, tells a Core that closes from one that hangs, for Retry, for a switch and for
quitting.

- A socket that refuses after its Core had answered means that the Core is closing, whoever asked it to: Quiver, its own
  update or `quiver` on the command line. It is waited for and never killed for that. A Core that had served and is
  silent or busy now hangs. Only then it is replaced after 25 questions, or killed after 10 seconds at quitting.
- Every question to the local Core feeds that rule, whoever asks it: `Overheard` is the only way to its socket. An
  answer counts for the Core that was asked, not for one started since. A question that was dropped says nothing.
- A socket that is there and takes nobody is busy, not closed: a pipe whose places are all taken on Windows, a full
  queue on macOS (which refuses) and on Linux (which says that it would block). A Core removes the file of its socket
  when it closes. A request to stop that met a busy socket was not sent, so it is sent again.
- Something that answers is never a reason to kill. When ours has ended, whoever answers is adopted.
- Whether ours still runs is looked at before it is asked to shut down. An error of that look isn't an end.

**When.**

- A Core that another host replaces is seen to in the background until it has ended. One that was still starting is
  asked as soon as it opens its socket, and one that hangs is killed after a minute.
- Quitting sees to the local Core whichever host is in use. The windows are gone at once, and the wait for the Core is
  in a task. GPUI ends with its last window on Linux and Windows, so there the main thread waits for that task with
  nothing left on the screen. When macOS ends Quiver by itself, from the Dock or at a log out, no task can run any
  more: the windows are taken off the screen in `applicationShouldTerminate:`, and that is sent to the screen at once
  (`CATransaction::flush`), because the main thread then waits and no turn of the event loop comes any more.
- A question about health has 2 seconds. Silence counts as one try of 25 and not as a failure.
- The exit of the process is collected by asking for it. Its pipes say nothing about it, for the programs it started
  keep them open, and a process nobody collects still looks alive to a Core that replaces itself.

## 2026-12-24 — Which host the sidebar shows

`HostCrossing` in `quiver-state` is the only one that knows which host is shown, which one is asked for and which list
slides. The host rail, the Remote page and a swipe all ask `AppModel::go_to_host`.

- A host is shown when it is chosen, not when it answers, with the folders and arrows saved for it. No state is shown
  before its Core says one, and nothing in the list can be pressed: a click would act on the host that is still in use.
- A host that can't be reached is still the one in use, as after a restart. Only a switch that was refused goes back.
- An answer to an older choice is silent. Success is never announced, because the list is there to see.
- `HostLists` picks the list: the live one for the host in use, else the saved tree over the saved rows.

## 2026-12-24 — Where a menu opens

A right click opens its menu at the pointer, a key opens it under what has the focus, and a button that has a list opens it
under itself, with both left edges in line. GPUI gives a key and a click of the mouse no place, so `OpenerBounds` keeps
the bounds that were painted last. On macOS and Windows `muda` turns them into a place on the screen. On Linux GTK wants pixels of the whole screen divided by its own scale, which is a whole number, while GPUI's
scale needn't be. On Wayland Quiver runs through XWayland, so it knows its place there too. What a compositor makes of it
is only seen on a real one.

## 2026-12-24 — A question before something is lost

"Remove {name}?" is asked by the system: a sheet of the window on macOS, GTK's message dialog on Linux, the task dialog
on Windows. The kit has the request and `ask_first`, the app installs `NativeAlert`, and tests install one that records.

- GPUI 0.2.2 can't say which X11 window is its own: asking for the handle ends Quiver. So on Linux every window's X11 id
  is looked up once when it opens: the newest of this process, by its number, that has the class GPUI's windows get.
  `X11Windows` keeps it for the alerts and for an arrow's page. The lookup goes through `x11rb` and not Xlib, whose own
  answer to a window that closes meanwhile is to end the process. A window whose id isn't found gets an alert that
  doesn't lie over it.
- A window asks one question at a time, and the question ends with its window, which means Cancel.
- GTK's dialog doesn't keep clicks or keys from a window of GPUI, and openbox doesn't either: each click on Remove
  opened one more alert. So `WindowShield` lays an invisible X11 window over the one behind the alert, an arrow's page
  too, and it takes the clicks until the alert ends. `AlertGuard` stops every key press and release in a window that has
  an alert, shortcuts too, and gives the focus back to the dialog when the window is activated. An arrow's page has a
  window of its own, whose keys GPUI never hears, so a click on the shield gives the focus back too. macOS and Windows
  do that themselves.
- When a dialog comes up, it takes the keyboard only if its own window, or the page in it, has it. Else it is shown
  without the focus (`set_focus_on_map`), so an alert about a download that failed in the background doesn't jump in
  front of what the person types elsewhere. A plain `present` isn't enough: it sends no time, and openbox, xfwm4 and
  Metacity then give the focus. xfwm4 gives it to every modal window, so such a dialog isn't modal. The shield keeps
  its window from the person anyway. A window whose id isn't found can't be asked, so its dialog takes the keyboard.
  The dialog gets the focus when its window is activated or the shield is clicked, but not from the wheel.
- Text composed by an input method goes past GPUI's key events straight to the focused field. So nothing in a window
  holds the focus while it has an alert. `kept_focus.rs` remembers where it was and returns it after the frame that
  follows the answer, unless the answer moved it. Only then is it known whether the control is still there. If it
  went, by the answer or while the alert was up, the nearest `TabPlace` that is left takes the focus, as after a
  dialog. Dialogs inside the window take none until then, and one that opened behind the alert gives it back to where
  it was before the alert. The X of a pinned toast and the peeking sidebar look away in the same time.
- The Enter that answers a question must not press the button that asked it. On Linux a tap answers when the key is
  let go, but one that is held answers after a quarter of a second, and Quiver's window would hear the rest: GPUI
  doesn't tell a repeated press from a new one under X11. So `AnswerOnRelease` keeps the dialog until the key that
  answered is let go. Other keys and a click with the mouse wait for nothing. On Windows the dialog ends when the key
  goes down. Quiver's window hears the release alone, or repeated presses that say so (bit 30 of `WM_KEYDOWN`), and
  neither presses anything (`presses.rs`). macOS marks its repeated presses too.
- When the last alert of an arrow's window ends and that window is the active one, its page gets the keyboard back. The
  activation alone doesn't do it: it may come while the alert is still there, as on Windows.
- Each dialog of GTK has a `WindowGroup` of its own. In the group that all windows share, a modal one takes the clicks
  and keys of every other arrow's page.
- Escape, closing it and an alert that can't be shown all mean Cancel. Without an installed alert nothing goes ahead.
- Return never goes ahead when something is lost. On Linux it means Cancel, and on macOS the button that removes has no
  key. On Windows it means Cancel too.
- The task dialog on Windows is Quiver's own call. GPUI's is titled "Warning" and gives Return to the first button. It
  waits in the background, because the call returns only with the answer.
- That call is only in version 6 of the common controls, which a program gets by naming it in its manifest. GPUI puts
  one into the app. `quiver-platform` doesn't use GPUI, so its build script puts one into its own test program, and only
  there: two manifests in the app would not link.
- A question that lists the extensions which go with an app is a dialog of Quiver's own, because the system's has no
  room for a list.
- A question that has no point any more is withdrawn: `ask_first` gives an `OpenQuestion`, and withdrawing ends the alert
  that `OpenAlerts` keeps for its window. That closes the sheet on macOS and GTK's dialog, and on Windows
  `QuestionEnd` presses Cancel in the task dialog, also when that comes up only afterwards. An answer that arrives later
  belongs to no open question any more, so it neither goes ahead nor ends the alert that the window has by then.

## 2026-12-24 — A save whose arrow is gone

Values are saved one after the other, and one that goes to the keychain can take minutes. When the arrow was removed in
between, the values after that were written anew, and settings that were promised to be deleted came back. So a save
remembers how often its arrow had left, and what is left of it is refused once that number has changed.

It is a number and not a mark, because an arrow can leave and come back while a save waits. It is counted where the
settings are deleted or moved, under the same lock as the write, so nothing comes between the look and the write. A switch
refuses the rest as well: the values were typed for the version that is gone, and the new one may have other limits.

## 2026-12-24 — One name on a card

A card with a banner has its name on the banner, and the drawn picture that stands in for one that isn't there had its
own as well, so both were seen. The stand-in has no name now. It is drawn once, above either, and doesn't move when the
banner comes. The dots behind a large card and in the header of a dialog belong to a drawn picture only, and whether a
banner has an address says nothing about whether it is there. `TileArt::is_drawn` answers for them and asks the cache of
pictures. The cache keeps saying yes while any size of the picture is left, because that size may be the one on the
screen.

## 2026-12-24 — The room after a number

`gpui-component` keeps 10 px free after the caret of a field, and scrolls the text to the left when they aren't there. A
field that stands against the right is as wide as its text, so the kit gives it these 10 px. 6 of them lie in the padding,
and the number stands where it stood.

## 2026-12-24 — "Open" after the window of an arrow was closed

Closing the window asks the arrow to stop, and "Open" can be pressed before it has.

- While Core still says that the interface answers, a new window opens. The stop goes on, so that window closes as
  soon as Core says that the arrow is stopping. When Core refuses the stop, it stays.
- Once Core says that the arrow is stopping, no window opens. "Open" then shows the arrow's page.

The stop is never taken back: Core may have ended the arrow already, and nobody asked for a new start.

## 2026-12-24 — The answer to a follow

`AppModel` hears whether a follow or an unfollow went well, so it is told after the person has left the page too. The
page, if it is still there, only gives its button back.

## 2026-12-24 — A card flies into its page

`Flight` in `quiver-ui/src/motion` knows no arrows. It has places by name, one picture on its way, and the clock it is
given. A `Perch` says each frame where its place is and draws nothing while a picture is on its way there. `FlightLayer`
draws that picture over the page and its cards, inside what the page shows. `AppModel::fly` is the only call that starts
one.

- The place to land is read in every frame, so a banner that moves when its page is read is still met. A frame without
  that place, or with it out of view, ends the flight. So does a press, another page and another size of the window. The
  picture is then where it belongs, because a perch hides it only for a flight that is under way.
- The time begins with the second frame. The first one builds the page, and one that takes long would eat the beginning.
- A place is named after the arrow its card opens, on every page. So the picture finds the card when the arrow was
  installed on its page, when its download moved to another card, and on another list than the one it came from. It lands
  in the look of the card it finds. A card of the Library names a version and one of Popular doesn't, so a `Place` has
  the exact name and the arrow without its version. The exact one is preferred, then the first card of the arrow that it
  can land on, and the picture stays with the one it chose. That is decided once the whole page is laid out.
- A card has a name of its own as well, so a picture leaves from the card that was pressed.
- The picture flies home whatever leads away from the page, Back, a tab, a link, or Forward, and however the page was
  reached. It is the one the banner draws, not one that was kept from a card. Nothing flies when the next page is an
  arrow's too. Only a pressed card flies into a page.
- It flies home only to a card that is wholly in view. One that the edge cuts would show it cut at the landing. A banner
  may be cut, because its page begins with it.
- The name is on the page while a card is opened, and on the picture while it goes back to a small card. A large card has
  its name in its words.
- Nothing flies when less motion is wanted, and what is on its way has arrived. `UnderWay` asks its `Moment` for that.
- A picture out of view starts no flight. The ends of a list are drawn even when they are out of view, so having a place
  isn't enough.
- The badge and the bar of progress go back with the picture too. `Perched` hands them to the flight in every frame,
  so they are what the card shows by now and not what it showed when it was pressed.
- The letters of a drawn picture are drawn anew as they grow, and their size goes in no steps. Measured at 1440 px with
  the flight's curve and the letter W, in a debug build under Xvfb with software rendering, seven runs for each case and
  nothing drawn before a run: the slowest frame, by the median of the runs, took 0.4 ms for the letters, and 1.0 ms at
  twice the density. The slowest single sample was 2.2 ms, and 3.5 ms at twice the density. Whole pictures whose letters
  had all been drawn before took up to 1.3 ms.
- A list that still loads has no place for its card, so nothing flies back to it, and nothing does once it is there.
- A drawn picture looks different on a card and on a banner, so it changes from one to the other on its way. A photo is
  only scaled: `Photo::only_moved` takes the last raster and never asks for the sizes in between. The banner asks for its
  own size meanwhile.
- `History` keeps the card a page was opened from, with its host: on another host it is not used. The page draws its
  banner, name and description until the arrow is read. Without that the picture would land on nothing.
- A list starts at its top when it is shown again. A card that was further down is not on the screen then, and the page
  only changes.

## 2026-12-24 — A test of the app ends its own runtime

- A test of a view once got the theme from before its last press. No press missed and no save overtook another: a save
  writes at once, under a lock. The save had failed, because the process had no descriptor left. Every test kept its
  tokio runtime until the process ended, about a thousand threads and as many descriptors in one run.
- `demo_services` gives each test a `DemoRuntime`, which ends when GPUI's test context quits. A whole run now has about
  thirty descriptors open at most, so it also fits in the 256 a Mac gives a process.
- A test that counts what was asked on another thread first waits until it hears of it.
- GPUI's test dispatcher can lose a wake-up. In `block_internal` of `executor.rs` it looks for something to run, finds
  nothing, and only then says whom to wake (`set_unparker`). What another thread queues in between waits for ever, and
  the test stands still with every thread idle. With that gap held open for 3 ms, 10 of 12 runs of a test of the arrow's
  dialog stood still. Nothing outside GPUI can close it, but a test that is woken itself doesn't meet it. So a worker of
  the runtime that goes to rest wakes the test, through `TestWaker`. `demo_services` learns how, and every app for a
  test is built with it, so a test has it from its first wait on. Building one is async for that alone. The app itself
  runs on the dispatcher of its system and doesn't have that gap.
- `wait_for` looks again whenever a worker has come to rest, which is always after what it sent. So it also hears of a
  change in a store, which no entity tells.

## 2026-12-24 — The box a wrapped text stands in

Taffy, which lays out for GPUI, measures a text in a row at the width of its longest word as well, and can keep that
width while the height is that of the full width. The second line of a name then lay over the description. A column
stretches the text to its own width, so the texts of the large card, of its notice and of a dialog's header
stand in `wrapping_box`.
The page of an arrow gives its README the width in pixels when the side card stands below it, because the lists of
`gpui-component` lost their text to the same measurement.

## 2026-12-24 — Why a run failed

"process exited with non-zero code: 7" helps nobody, so the reason is the last line that the failed step printed, and
the step's own error only when it printed nothing. A line that was written over itself counts as it was left. Colours
and other control codes are taken out.

quiver.core keeps what a method prints and gives it on a route of its own, so a step has only its error. `PrintedReasons`
reads the output of a run whose program failed, once, and `PrintedLines` keeps its last line under the id of the run. The
failure isn't told before that, so its reason never changes in front of the person. A run that Quiver only knows from
the page of its arrow isn't read, and says the error of its step.

The output belongs to the method and not to the run. A run that ended before its program had a process leaves what the
run before printed. quiver.core names the run it belongs to in `execution_id`, and what another run printed counts as
nothing. A Core that doesn't send the field leaves the two alike.

When an arrow isn't installed because something it needs couldn't be, quiver.core answers "internal error". The need is
the one whose install failed and wasn't there before the start. `Attempt` names it with its own reason.

quiver.core refuses a start with the error of the service that couldn't be started and names the service. The alert says
"Couldn't start" with its name, and Configure opens that service when it misses a value.

An arrow that has left the library already is no failure of its removal, so a late yes ends without a word.

`Stay` remembers that an arrow had a row in the library, and is over once the row is gone. A failed read keeps the rows,
so it changes nothing about that. The row alone doesn't decide: a dependency that was installed a moment ago has one
only until the library is read again. It hasn't left while Core says that it is installed. After a new start of Core the
library is unknown again: a row counts as gone once the library was read, or once a frame had brought that row.

A row that a frame brings before Core told its state is not an absent arrow. It `awaits_state`: what was read of the
arrow stays as it is, and nothing is offered for the row until the state is there. Such a row ends no removal either.

A program can print a secret. What it printed is shown, and never written to the log: the log has the arrow and the kind
of failure.

## 2026-12-24 — An update beside a run

Core takes an update of an arrow that is ready, outdated or running, and stops it itself before the steps. The banner has
one main button, and for a running arrow that is Stop, so the update is in Settings, at Version. It isn't offered while a
method of the arrow is under way, nor for an arrow that Core lost track of, which Core refuses.

An arrow that came with another has the section Version only while it has an update, because it follows what needs it.

## 2026-12-24 — A settings file while it is written

`SettingsStore` keeps one lock for writing and one for its entries. The entries are only locked to read or to replace
them, never while the file is written, so the window's thread can always read. A file that isn't a JSON object is an
error when it is opened, because an empty store in its place would be written over it.

## 2026-12-24 — Quiver writes its own log file

- No crate for it. `fern` and `simplelog` don't clean a line, `flexi_logger` and `tracing-appender` bring a date library
  or a second way to log, and the part that is hard, what a line may say, would have been ours anyway.
- The file is opened again for each batch of lines. So it comes back when a person deletes it, two running Quivers can
  share it, and Windows can rename it.
- A line is cleaned before it waits, not when it is written, so nothing secret stays in memory for it and the E2E bridge
  gets the same text. A text is cut at 8 KiB first, so the cleaning costs next to nothing.
- After `password:` one word is hidden even in a sentence, such as `password: No such file`. An error that misses a word
  can still be read, and a password in a log can't be taken back.
- An address loses its query as a whole. Which parts of it are harmless is something only the server knows.

## 2026-12-24 — Less motion when the system asks for it

- The owner is a GPUI global of `quiver-ui`, and `Moment` is the only way to read a glide. So a new animation can't
  forget to ask: it doesn't compile without a moment.
- The spinner goes on, as Crowbar's does (`Motion::essential_loop`). The dots of a running arrow blink only as
  decoration, so they stand on their first frame.
- The dialogs fade in with `entered` and not with GPUI's `with_animation`. That wraps the dialog in an element
  with an id, so what a person did in an open dialog would be lost when the setting changes.
- Windows sends `WM_SETTINGCHANGE` only to top-level windows, not to message-only ones. Quiver's own windows belong to
  GPUI, so a window that is never shown listens for it. It isn't visible, so it counts for nothing in `presence`.
- On Linux GTK starts with Quiver, because it has the setting. The
  window doesn't wait for it: a thread of its own does.
- On Linux it is read as Crowbar reads it, from GTK's settings
  (`app/desktop/crates/webview/src/backend/native/linux/desktop_settings.rs`), and the names of `MotionPreference` are
  those of `app/desktop/crates/platform/src/motion_preference.rs` in https://github.com/char2cs/crowbar, which is under
  the AGPL 3.0. The settings portal isn't read, so the clock still follows `LC_TIME`.

## 2026-12-24 — A toast that stays

The lifetimes and the X are Crowbar's (`toast_queue/toast_lifetime.rs` and `toast/close.rs` in
`app/desktop/crates/ui/src/display` of https://github.com/char2cs/crowbar, under the AGPL 3.0): 14 px, 12 px from the
corner, 24 px of room in the text, from half to its whole strength in 150 ms under the pointer. Crowbar draws the half
with opacity. Here the ink is mixed with the card, because text and icons never use a see-through colour. The X takes
part in the order of the Tab key and has the focus ring of Quiver's kit.

## 2026-12-24 — Settings and the hosts in it

- Turning Remote control off means this computer: Quiver goes back to it, and a host kept from an earlier run is left
  at the start. The hosts stay saved and are there again when it is turned on.
- Removing the host in use goes back to this computer, as its question says. Before, the one that was removed stayed
  on screen as a host that can't be reached.
- "Switch to" stands beside this computer too. It is the way back for whoever has the sidebar hidden.
- A change of Core's config waits for the answer to the one before, and only the last answer is shown. What was refused
  among them stays told.
- The queue of changes belongs to the host and not to the page, so it goes on after the page is left. A page that is
  opened meanwhile gets the config after the changes that still wait, and shows none before that.
- What is asked of a Core goes to the connection that was in place when its turn came, and only if that is the host it is
  meant for. The rest is dropped.
- A change that Core refuses after its page was left is told in the system's alert, in Core's words. While its page is
  open the value says it at its field.
- What was typed in a field is sent when the page is left, for a key or the bar closes the page before the field loses
  the keyboard.
- Every control of the theme's editor is a stop for Tab, except for the colours in the field: they are placed with the
  pointer, and with the presets and the buttons below it. The texture's knob takes the arrow keys for a notch and Enter
  for the next texture.
- A check that found nothing new says so in a toast, once every part that was checked has answered. It names Quiver only
  when both parts were checked, and otherwise the part that was.
- An update that failed says why: first the answer to the request, then the last run of the row. A newer run ends an older
  failure. The failure of an install belongs to the page, so Settings says nothing then.
- A failure is also over when the row moved since: its commit is another one than the first that was read after the
  failure was known. That Core offers nothing is no evidence,
  for a release that was withdrawn or has no manifest can't be offered either. "Up to date" isn't said above a failure
  that is still told.
- A row that moved before Quiver first read it after the failure can't be told from one that didn't: Core stamps the time
  of installing for an install, not for an update, and a run doesn't name its commit.
- Whether an update is there mostly goes by Core's rule, for which two releases are the same only when the name and the
  commit are. So two numbers that differ are two releases, though one commit made both. With the same number, or where
  one of the names has none, the commits decide: `nightly-latest` is the same name for every build. Without the commits
  only the numbers can. That differs from Core in one case: "v26.5" and "stable-26.5", or "nightly" and "stable", are one
  release here when one commit made both, and two for Core. Going from one to the other would install what is there
  already, so Settings offers no update for it.
- What Core answers of a row is read when the row changes, after a check that found nothing
  and each time Core is back. A read that failed waits for one of these too. Only the answer of the newest read counts,
  and none of an earlier visit to the same host does. A check that found nothing says so when that answer is there.
  What a check found goes when the version or the commit changes. When another row of the part is shown, only an update
  on its way is kept.
- A refused update or check is told in the system's alert, once. An answer that was lost, so one without a status, isn't
  told when the run is there; a refusal is.
- While an update is asked for, what failed before is hidden. The last run is closed, on the page of the arrow too, once
  Core has taken the update, and is back when nothing began: after a "no" to the question of consent, or a request that
  didn't arrive. A run that the row told of before the click is over then. When nothing can tell, the run is shown.
- An update on its way is kept for its row and its host, so it isn't offered again when another row or another host was
  shown in between. That holds too for one that was allowed while another row or host was shown. With
  Core away such a yes sends nothing, and the system's alert says that Core is away.
- "Updates" in General checks both parts of Quiver at once. Quiver Desktop offers its update only while this computer
  is in use, for Core installs it, and the Core of another host would install it there.
- What was typed or sent for one Core is dropped when another host is shown.
- The Developer tab is always there. Controls that changed nothing are gone from it.

A list that stands still, because Quiver isn't connected to its host yet, counts as an empty place: it moves the window
and opens the sidebar's menu. "New folder" is off there, in the menu and in the foot. A list without rows shows the
dashed place of an empty library.

## 2026-12-24 — Dragging in the library

- The row under the pointer is found again for every frame of a drag, from the places the last frame drew. So the mark
  is right while the list scrolls under a still pointer, and after a row came or went.
- A drop asks the saved tree once more whether its place is still there. Without one the row stays where it was.
- Over an extension an arrow lands after the app and all its extensions, because nothing can stand between them.
- A press that moves less than 8 points is still a click, as in Crowbar. A card has no such limit: it has already
  travelled from the page.
- The list scrolls at its edges only while the pointer is over its width.
- The arrow of a card is in the library only when quiver.core lists it. Until then `AwaitedLandings` keeps the place. It
  is forgotten when a read of the library that began after the add doesn't list the arrow, when the arrow is asked for or
  removed again, when it is listed with its app, and when the place is gone. The arrow then stays at the end, where new ones come.
- A row dropped on the page is always asked about, also for an uninstall that Settings doesn't ask about, because a drop
  is easily made by accident. After an uninstall that failed, the question is the uninstall again. A yes counts only
  while the arrow still allows that removal.
- The places of the rows are those of the last frame. When the list was scrolled since, the pointer is moved by as much
  before it is compared with them.
- A press of another button ends a drag, and the release of that button does nothing, or it would open a menu.
- A card whose arrow is in the library already moves its row to where it is dropped, and the toast says that it was there.
- A card of an extension that is in the library moves nothing and shows no line, because the extension stays with its app.
- Removals are asked about one after the other, whoever asks. The next question comes when the one before is answered or
  goes away, and is left out when its arrow can't be removed any more, is on its way out already, or when it was withdrawn
  while it waited.
- `ArrowStore` alone knows the removals under way, because it sees every state of a row, also one that lasts a moment. One
  begins with the yes and ends when the row uninstalls, is gone or tells of an uninstall that failed, when Core refuses,
  and with the connection. An answer from Core that comes before the row's new state doesn't end it, but the library is
  read once more then. The end of that read, well or not, is the last end it can have. Settings doesn't offer the removal
  until then, as while an arrow uninstalls.
- A card of an app in the library dims its row too, because the drop moves that row.
- Quiver knows a row whose repository is written in other capitals. The capitals of a version count.
- The way back to a drag that nobody ended is the next move without a pressed button: a release outside the window isn't
  told on every system.

## 2026-12-24 — The first launch

- It belongs to a new data folder. An empty or missing one is new, so nobody who has used Quiver before sees it after an
  update. `quiver.firstLaunchSeen` is `false` from the moment it begins, because the folder isn't empty at the next start.
- The page of the card is drawn from what Quiver knows itself, not from quiver.core. So no answer can be missing.
- It is a route of its own. When it ends, the history starts again at Discover, so nothing leads back to it.
- `AppModel::navigate` opens only the card and its page until then, because a menu command or a key could lead elsewhere.
- While Core is away it says so like every other page. Without that, Install played its steps to the end and only
  Discover said that there is no Core. The button to the engine's settings puts the first launch off: the window works as
  usual from there, and the next start begins with the first launch again.
- The scenarios of the end-to-end tests start in a home that says it was seen.

## 2026-12-24 — What the streams of the local socket and the feeds take care of

- A streamed answer stops as soon as nobody reads it. Core cancels a command only when its connection closes, and one
  that prints nothing would otherwise hold the connection until its next line.
- A WebSocket over the local socket goes through the same call as one over TLS, so there is one `WsStream` type.
- A Core that replaced itself may never have left `Ready`. The arrow queries are thrown away then, so the feed of the
  build reads `/versions` again after each of those.
- `Store::update_quiet` is for a caller that compares first: what looks the same draws nothing.

## 2026-12-24 — Where the keyboard goes

- When a dialog or a toast closes and its opener is still there, the opener has the keyboard again. So a second Enter
  presses it, which is what a person expects of the button they came from.
- One key that goes down allows one release. GPUI clicks when the key comes up, on whatever has the keyboard then, and
  the answer to a question of the system comes up in Quiver's window.
- A key that is held repeats nothing, except on X11: GPUI 0.2.2 doesn't say there that a key repeats, so a held Enter
  counts as new presses.
- A list that draws only what is in view also draws the row or card with the keyboard and the ones beside it, in the
  order of the list. So it keeps the keyboard while the list scrolls, and Tab goes on from it.
  The first and the last are always drawn too, so Tab and Shift+Tab get into a list whose ends are out of view.
- The place around the whole window can't know where in the window its control stood. Tab goes from it to the first
  control of the window, and Shift+Tab to the last.
- A press is over when its control loses the keyboard or the window loses the focus, for its release then comes up
  somewhere else.

## 2026-12-24 — What a scenario waits for

A scenario waits for a signal of whoever does the thing, and looks again only when one came. There is no clock in
between, and a time limit only ends a wait that failed.

- Quiver: `wait.node`, `wait.signal`, and `wait.state` for the state dump. The state has a number that goes up whenever
  a store, an arrow's window or the log of its pages changes, so nothing is missed between two looks.
- Core: its own WebSocket channels. A channel that ends means that Core went away. Its socket and its log are files, so
  the file system tells when it is back.
- A file: inotify, asked through `libc`. The folder is watched first and looked at after that.
- A window of the X server: its own events. `xprop -spy` keeps its lines back when it writes to a pipe and says nothing
  about the page inside a window, so the harness asks the server itself through `x11rb`, which the app has already.
- The end of a process: its pidfd.
- Text typed into a field waits for the field to say `[focused]` and for one more frame, because the click that focuses
  it also places the cursor. Typed at once, the text went in ahead of the click.
- Return in a text field goes through the window system. GPUI's `dispatch_keystroke` types a line break as well, which a
  keyboard doesn't do, and it stayed in the text of the console's prompt when the cursor stood before a closing quote.
- A home moves `HOME` and leaves `QUIVER_HOME` at `$HOME/.quiver`: Quiver dials the socket under the first and Core finds
  its folder by the second.
- A download that is held stops at a FIFO beside the file, `.<file>.gate`, and leaves `.<file>.reached` before it waits.
- A picture is taken two frames later: a frame is painted before the window system shows it.
- A request to Core is written in one piece, head and body. Core may answer and close without reading a body it doesn't
  need, and a body that comes after that resets the connection and loses the answer.

Every window has its own list of what it shows. With one list for all, the next frame of Quiver's window dropped what
the window of an arrow had reported.

## 2026-12-24 — A window on X11: its first frame and its place

`WindowPlace` in `quiver-platform` has a connection of its own to the X server. `Standing` in `quiver-app` uses it for
every window, also on Wayland, where Quiver runs through XWayland. On other systems it does nothing.

- About one start in four stayed black until the pointer moved. GPUI 0.2.2 draws again only after it saw `MapNotify`.
  While it opens the window it waits for answers of the server, and what it reads on the way, that event too, stays in
  the connection's own queue. Its event loop wakes only for bytes that nobody read. A trace of a black start shows the
  main thread reading `MapNotify` in such a wait and never reading again.
- So the hints of the window are written once more as they are, from a task that runs when the event loop does. The
  server tells GPUI of it, and GPUI then reads everything that waits. In GPUI itself the mend would be to call
  `process_x11_events` after each turn of the loop, in `X11Client::run`.
- GPUI takes a window's place from `ConfigureNotify`. After a resize that is the place inside the window manager's frame,
  so the server is asked where the window is on the screen.
- GPUI gives no position hint, so a window manager puts the window where it likes. A saved place is asked for with a hint
  that says a person chose it, and with static gravity: it is the place of the window and not of the frame, so the window
  doesn't wander by the frame at each start. A window that was never placed, or whose screen is gone, is left to the
  window manager.

## 2026-12-24 — A stream of Core that went silent

A host that vanishes closes nothing, so its streams looked alive until the socket failed. `WsCoreStream` in
`quiver-app/src/services/core_api` is behind every stream, the shared ones and the console's, and looks after both.

- After 30 seconds without a frame it asks with a ping, and after 60 without one the stream is lost. These are the times
  Core itself keeps on the shared streams, so those are rarely asked twice. Core asks nothing on the console's stream.
- Any frame counts as heard, also Core's own ping and the answer to one.
- The watch asks `/v0/health` more often and mostly notices first. The minute is for a stream that is lost while the rest
  of the connection works.
- The ping has the time left until the minute is over: a socket that takes no more would hold it forever.

## 2026-12-24 — A stop that failed on a process Quiver lost

A lost process has a standing line that can't be closed. A stop that Core couldn't carry out goes before it, because it
is news and the standing line isn't. Closed, the standing line is back. Any other failure waits behind it as before.

## 2026-12-25 — A window opens in what the system leaves of the screen

- A window is fitted and centred in the work area of its screen, less the frame the system draws around it. It is never
  smaller than its least size. On a screen that is smaller than that its foot hangs out and its title bar doesn't.
- A saved place counts as long as the title bar can be reached: a window whose top would lie above the work area comes
  down to it, one that had to be made smaller moves inside, and one with less than a quarter in the work area is centred.
- **Windows**: the work area of the monitor and `AdjustWindowRectExForDpi`. GPUI puts half of the frame's width and
  height on each side of the bounds it is given, so `space_of` does the same.
- **macOS**: the visible frame of the screen. Quiver's title bars lie in the content, so there is no frame.
- **Linux**: `_NET_WORKAREA` of the desktop that is shown, if the window manager sets it. The frame isn't known before the
  window is there, so the widest `_NET_FRAME_EXTENTS` of the open windows stands for it, and none when there are none.
- Tests give no work area unless they install one (`ScreenSpaces`), so they don't depend on the computer they run on.

## 2026-12-25 — Which quiver.core is started

A computer can have two: the one Core installed for itself, and the one that came with this build of the app. An upgrade
of the app replaces only the second, so an old self-installed Core would go on running under a new app.

- When no Core answers and one has to be started, both are asked with `quiver --version`. The number of the build in that
  line counts days, for stable, beta and nightly alike, so it orders them.
- The self-installed one runs when both numbers are known and its own is the same or higher: it updated itself.
- In every other case the bundled one runs: no line, another shape, no answer within five seconds, or build 0, which is
  what a build made by hand says.
- When there is only one, it runs and isn't asked. The log says which one was taken, and both numbers.
- Neither is asked while a Core answers: after its line the program ends an idle daemon of the same home. No file of the
  person is touched, and the older self-installed program stays where it is.

## 2026-12-25 — Quiver's own arrow is in the library once

The app adds an arrow for itself, and its selector follows the channel of the build. A build of another channel used to
add a second row beside one the person had.

- A row the person added stays on its channel, and none is added beside it. The app records the rows it added, so every
  other row counts as the person's. A switch gives a row a new name, so a switched row counts as the person's too.
- A row the app recorded follows the build: when there are only such rows and none is of this build's channel, the right
  one is added and adopted, and the recorded ones go. Else a stable build put over a nightly one would offer the wrong
  update until somebody switches.
- Of a row of the person and a recorded one, the recorded one goes.
- When the list can't be read, nothing is added. A list that is `null` is a library without rows.

## 2026-12-25 — Which extensions leave the library with their app

When the last version of an app leaves the library, every row that extends it goes along, and the question names them.
When another version stays, an extension that isn't installed stays too and isn't named. quiver.core takes out only the
row it is asked for, so `Starts` asks for each extension after the app has left. The question and `Starts` read the rows
with `extensions_of`, the function the sidebar draws them with.

quiver.core names an installed extension among the arrows that need its app. It is none of them here: uninstalling the
app takes it along, after the question, and it has a section of its own.

## 2026-12-25 — Pictures inside an SVG

An icon can be an SVG with a photo in it. `resvg` draws those with its `raster-images` feature, which brings `gif` and
`zune-jpeg` in the versions it asks for. PNG, JPEG, GIF and WebP are read, only from inside the SVG and up to 16 million
pixels. An SVG that names a file or holds another SVG gets nothing for it, so an icon can't read the person's disk.

## 2026-12-25 — Keys while a dialog is open

Back, forward, Settings and the console act on the page, so they do nothing while a dialog is in front of it. Closing the
window and quitting act on the window with everything in it and stay. Behind a question of the system no key acts at all.

## 2026-12-25 — A page while Core is away

`AppModel::is_core_missing_on_the_page` is the one place that decides it: the connection is `Disconnected` and the page
needs Core, which is every page but Settings. The shell then draws the disconnected page in the place of the page. The
page itself stays alive behind it, and its scroll position lies in the model, because GPUI forgets the state of an
element that isn't drawn. So it comes back as it was. A short break never says `Disconnected` and changes nothing. A
page that failed while Core is there says so itself.

The sidebar has the notice and no rows meanwhile. What was known of them may be wrong, and nothing can be done with
them. The library on the disk isn't touched.

## 2026-12-25 — When a tooltip ends

A press on an element ends its tooltip, by the pointer or by Enter and Space, and the pointer has to leave the element
before another one begins. Else a small move of the hand brings it back over what the press opened. A button that opens
a panel of our own says so with `not_while_open`. The menus are the system's and take the pointer while they are open.

## 2026-12-25 — A button held down no longer moves

This takes back the entry of 2026-12-23. The board shrinks a pressed button together with its label. GPUI 0.2.2 can only
move the plate behind the label, which looks like a different effect, so nothing shrinks. Hover glides in and out
(`motion/pointer_glide.rs`), and a control that is disabled forgets where the pointer was.

## 2026-12-25 — The dialogs of a page on Windows and Linux

WebView2 heads `alert`, `confirm` and `prompt` with "arrow-app.<id>.localhost says", WebKitGTK with the page's
address, and neither lets anybody change it. So Quiver answers `ScriptDialogOpening` of the one, whose own dialogs are
off (`AreDefaultScriptDialogsEnabled`), and `script-dialog` of the other.

- The rules are those of macOS and are shared (`quiver-platform/src/page_dialogs`): the name, the cut text, one dialog
  at a time, and none after 3 in a row, so a page that asks for ever can't keep its window from being closed.
- On Windows `alert` and `confirm` are task dialogs, as Quiver's own questions are. A task dialog has no field, so
  `prompt` is a dialog of the system from a template in memory, which is made as high as its text.
- Such a dialog returns only with its answer. It waits on a thread of its own, and the page's deferral stays on the
  window's thread. A page that goes ends its dialog with `QuestionEnd`, and the answer is no.
- On Linux the dialog is shown as Quiver's own alerts are (`native_alert`, `show_over`): it lies over its window,
  clicks behind it do nothing, and an answer by a key waits until the key is let go. WebKitGTK waits as long as Quiver
  keeps its `ScriptDialog`, and a page that goes is answered no first.
- With the engine's dialogs off, `beforeunload` comes to Quiver as well. It is accepted at once, which is what WebKit
  does on macOS when nobody asks.

## 2026-12-26 — See-through colours over each other

GPUI 0.2.2 adds the alphas of what it paints up. Its Metal and Direct3D renderers mix a colour with what is below it, but
sum the two alphas, up to 1. The system lays the window over its glass by that sum. So a wash of alpha `a` over a ground of
alpha `d` takes `a × d` of the glass's light too much, and nothing takes its place. The page over the wash of the window
was the large case: no glass at all came through it, and it was 36 of 255 too dark. An opaque window loses nothing, so
the look on Linux doesn't show any of this.

- **One layer.** On a see-through window `WindowPaint` joins the veil with the fill, and the pane with both
  (`WindowCoat::with_the_page`). It paints the first beside the page and the second in the place of the page, so no dot
  of the window has both. The edges lie on whole pixels. `AppFrame` says where the page is, also while the hosts
  move it aside. In a round corner two shapes meet, each with the colour of the middle of the corner. Where their
  smoothed edges share a pixel, that pixel can be up to 24 of 255 darker.
- **A wash over the sidebar** is painted with another colour and strength than its token has (`SidebarGlass::wash`), so that
  the result is right over the glass the inks are solved for, and nearly right over others. White can't be painted
  brighter than white, so in the dark the wash is right only for that glass. A sidebar that floats has an opaque ground
  and keeps its tokens, the rail of the hosts beside it doesn't. A button on a selected row keeps its tokens too.
- **What is off.** Over glass of the usual light, the page less than 1 of 255 and a wash up to 4. A wash in the
  dark over a white desktop is up to 35 too dark on Windows, whose glass has no tint, and in the light over a black one up
  to 10 too bright.
  A wash on a wash is worked out as if it lay on the bare ground, which adds a little to that.
  A white wash over the bright light of a light window can't be made up for. It keeps its strength and is up to 10 too
  dark.
- **What still loses glass:** washes and lines on the page, shadows, and the texture of a Manual theme.

## 2026-12-26 — The colour of a page that is opened

The shell makes the view of a page while the window is drawn, and the view names its art at once. GPUI 0.2.2 marks an
entity that changes during a drawing as dirty and tells nobody who observes it. So the window never heard of the art and
kept the colour of the page before, until something else changed. `AppModel::name_art` tells it after the drawing.
Downloads, which gives way to Discover on a host without downloads, does so after the drawing too.

The edge of a banner settles the colour alone, so the icon is waited for only where there is no such edge.

## 2026-12-27 — The dots of a running arrow go by the spinners' clock

- They asked for every frame of the display, so one arrow that ran kept the whole window drawing. They are read at the
  steps of `SpinnerClock` now, as the spinner and the bar without a number are.
- The band of light on placeholders still asks for every frame. It crosses the whole window, and at one step in 90 ms it
  jumps instead of moving. A small mark of dots bears the steps. Placeholders end when their content comes.

## 2026-12-27 — A step without a title

`StepTitle` decides what stands in the title's place: what the step does, or else the sentence of its kind. What went
into the title isn't said a second time below it. A step of a running job has no more than its kind, because quiver.core
sends no command and no address with it.

## 2026-12-27 — One frame for every page

A page is at most 1240 wide and stands in the middle of the space beside the sidebar, docked or not. Downloads was
narrower and a page beside a docked sidebar stood at its left edge, so the banner moved from one page to the next.
Settings have the same edges: the rail stands at the left one and the rows end at the right one.

## 2026-12-27 — The switch of Quiver's own two arrows

- **Quiver Desktop** runs the update steps of the version it goes to, which need the address and the checksum of its
  file. So a switch brings a release as an update does: the newest one of a channel, or the version picked. When Quiver
  isn't installed nothing runs, and no release is looked for.
- One of those steps ends the running Quiver, and Quiver ends the Core it started. That Core runs these very steps, which
  were then over before the new Quiver was installed. So while Core installs Quiver, quitting leaves it running, for an update
  as for a switch. Its `StarterId` is
  kept in `state.json` (`LeftCore`) before Quiver goes. The next start takes it out and goes by the same id, so the Core
  is its own: it uses it, and asks it to stop at its end. A start that finds an id with no Core behind it, or a Core that
  names somebody else, is a start like any other.
- The steps run on the host, so the release file is the one for the platform Core reports. A host that doesn't say it gets
  none, and nothing is sent. A file that names another processor is never taken; one that names none is for every
  processor, as the universal one for macOS is.
- The record of the rows that Quiver announced itself decides which row follows the channel of the build. A row that was
  switched is the person's, so both its names leave the record at once. Otherwise a channel that was left and chosen
  again would count as Quiver's own, and the next start would move it.
- **Quiver Core** follows a channel and nothing else, so its section offers no single version.
- Its channel in Settings is the one of its row, and the setting is read again when the row changes. Only while the
  setting waits for a restart of Core, as it does on a Core that can't switch itself, Settings show the setting.
- The old name is gone after a switch, so asking a second time for it finds nothing. So
  the library is read again after every request that changes a row, also when its answer was lost, and nothing is asked
  a second time.

## 2026-12-27 — An installed release that no channel lists

A release that was withdrawn, or a build that was never published, isn't among the releases of the channel its row
follows. The row "Version" names it all the same, and it stands first in the menu. Keeping it follows the channel, as
keeping the newest one does.

## 2026-12-27 — What a part of Quiver knows of a newer release

A check and the row both know it. A check wins until the row changes and is read again. Without a check
the row speaks, and only when that wasn't read either the version is unknown.

## 2026-12-27 — An arrow on Downloads that isn't in the library

Its card needs a name and pictures that only quiver.core has. They are read once for each arrow and host and kept with
the downloads. One that got no answer is asked for again at a new connection.

## 2026-12-27 — The mark of an auto-made arrow

quiver.core sends no level for this computer when an arrow has no build for it. So the origin says whether there is a
mark, and the level only how sure it is: the one of this computer, or else the overall one. `auto_made` has the rule for
the cards and for the arrow's page. quiver.core sends the origin and both levels for the members of a collection too. An
older one doesn't, so there a member that isn't in the library has no mark.

## 2026-12-27 — The controls of a banner have one height

They are 44 high at every width. At 34 the icon buttons weren't square, and everything jumped while the window was
resized. Between 761 and 900 only the padding, the gap and the text are tighter.

## 2026-12-27 — Drawn art has the colour of its icon

An arrow without a banner is drawn on a ground of its own. That ground was a hash of the namespace, while the window read
the icon, so a blue icon could stand on a red card in a blue window. `ArtCache` has the one rule for both now:

- The ground is the dominant colour of the icon itself, the same on a card, on the large card, in light and in dark. An
  icon without a real colour gives its commonest tone (`common_tone`): a black icon stands on black. Near-white is left
  out, so an icon that is white all over has a neutral ground. The window stays grey for all of them.
- The hash is for art without an icon, or with one that can't be read. Such an icon is tried again on the next page, and
  keeps the hash meanwhile. A ground made from the hash keeps the lightness the boards give it in each place and mode.
- Until an icon has been read the ground is neutral. Nothing fades.

A drawn ground is a `Surface` like the edge of a banner that was measured, so the text, the dots, the ghost letter and the
buttons take their ink from it in the same way. Full ink needs 4.5:1 and text at 75% of it 3.8:1. When neither ink gets
there, as on some reds and blues of middle lightness, `legible` moves the lightness as little as it takes, by at most
0.06, and never the hue.

Nothing of the window goes into a ground any more: its last arrow made the large card greyer, and a Manual theme or a
window without a colour made it nearly black. The boards show the hash; this replaces it.

`Oklch::to_color` lowers the chroma of a colour that no sRGB screen can show, down to the strongest one of the same hue
and lightness. Cutting off each channel turned the hue by up to 28 degrees, by another amount at each lightness.

`ArtGrounds` in `quiver-ui` asks `ArtReader` for a ground whenever something is painted on it, so art in flight is right
too. A card whose banner shows doesn't have its icon read, and a large card only until the edge of its banner is known.
Each icon is read once, off the thread of the window. A control on art takes its focus ring from the ink as well, and its
wash is the opposite of its ink: the window has the hue of the same icon, and a black wash takes contrast from dark ink. A collection names its icon for the window as well, because its large card shows it.

## 2026-12-27 — A release is numbered with dots or by its date

`stable-26.5.1` and `stable-2026-10-13.1` are both releases. `is_release_number` in `quiver-release` is the rule for the
build's own tag, its label and the line of the console. A date is one when its month and day are in range, as Core's
classifier has it. A name with anything behind it, such as `stable-2026-10-13-598-g42d87f0`, is a commit past a release.

`xtask` keeps its own reading in `core_version.rs`, because it ranks releases and must build without the network crates of
`quiver-release`. The workflows ask `cargo xtask release-tag` for the next tag: in shell, the patch after
`stable-2026-10-13` came out as `stable-2026-10-13.2004`.

## 2026-12-28 — What isn't made for the host can't be installed there

quiver.core refuses every install and start of an arrow without a target for its own platform, and it looks the
platform up exactly. So Install is off from the start, with the reason beside it, instead of being refused after the
press. `is_unfit` decides it from the platforms that are known, and without any, or without the host's own, the install
is offered.

Two cases stay with Core. A row with a release ahead moves to that release before its target is looked for, and nobody
here knows the targets of that release. An extension moves to the newest release its app accepts. Adding to the library doesn't look at the platform, so "Add to Library anyway"
is the one question that is left.

The library's list has the platforms of an arrow's first version for all of its versions. `startable` is known for each,
and only a version with a target for the host has it, so such a row is offered whatever the list says.

## 2026-12-28 — A press that is refused is answered by the system's alert

A line that changes in the banner is seen by nobody who has just pressed Install, and a toast without the reason leaves
them to guess. So whatever a person did in Quiver's windows and can't be done is told in the system's alert, with the
whole reason, and nothing of it stays behind on a page. The banner is for what comes later without a press.

- The refusals of a window and the notices of an arrow's window have owners of their own (`WaitingRefusals`,
  `arrow_windows/telling.rs`). A page can ask for files without end, so its notices have a limit and are never repeated
  while one waits. A refusal follows a press, so none is dropped, and only the same one twice in a row is told once.
- A refusal that finds no alert to be shown in goes to a pinned toast. An `Auto` one would give way to the next, and one
  of two refusals would be lost.
- What Core refused on a host that was left meanwhile keeps Core's reason, for it is about what was pressed. What could
  no longer be sent says that another host is in use.
- What Quiver does by itself is no press. Going back to a host after a restart, or losing one, stays a toast.
- "Couldn't save the settings" is the title for a change of Settings without a field of its own. A value that Core
  refuses while its field is shown stays beside it, like any value of a form that isn't valid.
- "Try again" beside a refused update, check or change of Settings is gone with the line it stood beside: the button that
  was pressed is still there.
- `Starts` takes an arrow out of the library through the removal it already has, with its checks. So an arrow that
  another one needs meanwhile stays, and the log says so.
- On Linux the dialog itself tells the bridge its words once it is shown, read from its labels. The box has no
  accessibility bus, and a question asked of the request would only prove what was wanted.

## 2026-12-28 — What isn't made for the host isn't listed

Search and Discover leave out an arrow that is known not to be made for the host in use. One setting lists it after all
(`AppModel::lists_only_for`), and the rule is the one that switches Install off (`is_unfit`). What nobody knows the
platforms of is listed, and everything is while the platform of the host is unknown: a wrong filter hides arrows that
fit, and none only shows some that don't.

- Quiver leaves them out itself (`library/listing.rs`). Core's `os=` would leave out an arrow of the library as well,
  and one whose platforms are unknown. So the same request serves both, and the switch works on what is held already.
  Core sends at most 100 results, counted before anything is left out.
- An arrow of the library is always listed, and so is one whose whole address is typed.
- The app of an extension that fits isn't offered as an app to search in when the app itself is left out.
- A search that ends with nothing because of this names the platform. A host that refused or a pass that failed is told
  instead, for more may have matched there. A chosen tag or source is the reason when nothing left out has it.

## 2026-12-28 — The way back has the icon that was seen

A page keeps the icon that was known of its arrow in the history (`Visit`): the one of the card it was opened from, then
the one of the page itself. An arrow outside the library, or one that left it, is in no list that the way back could
ask, and asking Core again for a picture of 14 px isn't worth a request.

## 2026-12-28 — The icon of GitHub and GitLab is filled

An outline as high as a capital can't be told apart at 8 px. The filled drawing is 1.2 times as high as the text, for
every weight, and stands in the middle of the capitals. The two drawings leave different room on their grid, so each has
its own measures (`ForgeIcon::drawing`). It is laid over the line, which keeps its height.

## 2026-12-28 — A click of a test goes to its button, wherever that is by then

GPUI's test window runs what is waiting between the press and the release. An answer that came in just then moved the
button, so the release fell beside it, nothing was asked of Core, and `wait_call` waited for ever. `click` in
`views/showing.rs` therefore looks for the button again before it lets go, and fails with its name when it lies outside
the window. It can't tell that something else lies over a button: GPUI keeps what is hit to itself.

## 2026-12-28 — "Update" stands left of "Check"

The row of Quiver Core ends on the right, so "Check" keeps its place when an update is found, and a press on it isn't
lost. The banner of an arrow and an arrow's Settings keep the designed order, though an answer can move a button there.

## 2026-12-28 — The console moves as Quake's does

The whole console comes in from beyond the edge it belongs to and goes out the same way, at one speed and without a fade.
Its shadow is gone: it is a part of the page and doesn't float over it.

- `ConsoleWay` is the console's place on its way. It belongs to the dock and not to the panel, because the dock has to
  know when the way out has ended: until then the log is still drawn, and afterwards nothing is.
- What goes out keeps its text and loses its hitboxes (`OutOfReach` lets it be laid out under an empty mask). A layer over
  it would keep the presses from the page as well.
- GPUI cuts to rectangles only, and the lower corners of the card are round. So whatever reaches from edge to edge, the
  ground, the washes of the lines and the rule over the prompt, is painted by `ConsoleShape`, which cuts it as the card is
  cut. Text and chips stand further in than the corners reach.
- A light rim showed at the lower corners though the radius was the card's own: two soft edges on one curve let a part of
  what is between them through. So the page isn't painted there while the console covers its corners (`HiddenFoot`). Drawing
  the console a little larger doesn't help: the line of the card can be seen through, and gets lighter.
- Nothing but the person closes the console. Another host, a dialog or the first launch leave it as it is.

## 2026-12-29 — The icon of macOS 26 is compiled, or nothing is packaged

macOS 26 draws a dark look of its own from a plain `icon.icns`: a grey arrow on black. The right one, a yellow arrow, is
in `installer/icons/quiver.icon` and has to be compiled by `actool`. That step was lost twice without a word, because an
app without it looks right everywhere else.

- `package/adaptive_icon.rs` compiles it and fails without a result. No variable goes around it. The `actool` of Xcode
  26.3 crashes on this file, so 26.4 or newer is needed, and `build-native` picks the newest Xcode 26 of the runner.
- The finished app is checked for `Assets.car` and for its name in `Info.plist` before the dmg is made. The check is
  there and not in `check-release-artifact`, which reads files and can't look into a dmg.

## 2026-12-29 — Downloads without a queue of jobs

quiver.core has one line of downloads and a runtime for each arrow, and no jobs. Downloads looks as it did, and
`UnderWay` makes its cards from the runs.

- A job was remembered by quiver.core over a restart, a run isn't. So Finished holds what this Quiver saw end, and is
  empty after a start of Quiver.
- An arrow that needs others was one job with one bar. Now what it needs has a card of its own, and the arrow says
  "Installing" meanwhile.
- A start that is answered after its needs are installed can take longer than Quiver waits for an answer. The install
  goes on in quiver.core, so a missing answer counts as sent.
- The time that is left and the speed are counted here, from what the stream says.
- What a card can do goes to the row and not to a job: `PATCH` and `DELETE` of `/v0/runtime/<row>/download`.

## 2026-12-29 — A switch is noted before it is sent

quiver.core tells of a switch only with a row that comes and one that goes, which also is what a removal and an install
look like. The answer names the new row, and is lost when Quiver ends in the middle. So the settings file has the switch
before the request goes out. Without the note the values of a person would depend on a guess, and the guess is only made
where another client switched.

An update that fails after the arrow has its new name leaves the new name. The values stay with it, the page shows it with
the version that is installed, and Update tries again. "Try again" in Downloads asks for the same version once more, which
quiver.core takes while another release is installed.

## 2026-12-29 — What a manifest says is read from it

quiver.core gives a manifest without its own readings of it. Which methods an arrow has, whether it can be started and
which ports a start opens are read from the steps, in `domain` and `consent`.

- A port is asked for when a step names its variable. The services that start with the arrow are asked about in the same
  question.
- Whether a row can be started needs its manifest, which the library doesn't have. It is read once for each
  version and kept with the row. Until then the row and its card offer Start, and quiver.core
  refuses what can't.

## 2026-12-29 — An app that was opened by hand

quiver.core shows an app that nobody started through it as `running`: an `_execute` with a `pid` and without steps. It
allows for it what it allows at rest, because an app that asks for its own update is always open. So Switch, Uninstall
and Update stay as they are at rest, and Stop is there too. With an update, Update is the main button of the banner and
Stop the icon beside it. A run that Quiver started has steps, so a Core that doesn't show such apps changes nothing.

## 2026-12-30 — Quiver needs quiver.core without a version

`ARROW.md` names quiver.core without a selector. quiver.core refuses to leave a version that another arrow names, and
Quiver is always in the library, so a named one would hold quiver.core on its channel. A need without a version is met
by the quiver.core that is there. A quiver.core older than that rule would add a second row for it.
