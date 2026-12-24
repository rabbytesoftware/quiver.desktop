# Decision log

Short, dated entries for choices made during the Tauri -> GPUI migration.

## 2026-11-09 — Linux render spike (gpui 0.2.2, amd64)

- **Result: works.** A "Hello, GPUI" window built in an Ubuntu 24.04 **amd64** container
  (`docker/native/Dockerfile`), rendered under Xvfb 1280x800 + openbox + Mesa lavapipe, and was
  captured with `import -window root`. Evidence: `docker/native/evidence/gpui-spike-amd64.png`.
- Needs a window manager (openbox) or the capture is black; needs
  `ZED_ALLOW_EMULATED_GPU=1`, `VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json`, no `WAYLAND_DISPLAY`.
- **`xattr 0.2.3` fails to compile on amd64 glibc too** (`ENOATTR` missing from libc). Fix: vendor the
  crate under `vendor/xattr`, replace `::libc::ENOATTR` with `::libc::ENODATA`, and
  `[patch.crates-io] xattr = { path = "vendor/xattr" }`. To re-check on each gpui bump whether a newer
  `xattr` makes the patch unnecessary.
- Cold GPUI release build: ~4.5 min on 4 cores. `target/` and the cargo registry live in Docker volumes.
- Not yet verified: input events via xdotool, Wayland, macOS, Windows.

## 2026-11-09 — Bug found: desktop self-registers on remote connections

`src/lib/core-store/listeners/self-announce.ts` (`announceSelf`) registers quiver.desktop in the Core
catalog (`POST /v0/arrow/:ns`, then `adopt`) on every ready connection. `listeners/index.ts` calls it at
`adoptRunningCore` and on the `ready` core-status event with no check of the connection kind, so a
remote daemon is registered into too. The native app gates it on the local sidecar connection only.

## 2026-11-09 — Stack pin: gpui 0.2.2 + gpui-component 0.5.1

`gpui-component` 0.9.1 (latest) depends on `gpui-pre 0.3.12`, a different fork that was not spiked.
0.5.1 depends on `gpui 0.2.2`, the version proven to render in the container, so both are pinned with `=`.

## 2026-11-10 — Arrow apps: child webview embedded in the main window (supersedes the separate-process decision)

An earlier slice put every arrow app in its own OS window (helper binary `quiver-arrow-window`). That was a
regression against the design ("Arrow app — AFTER": the app's page fills the pane under the Quiver header), so
it was removed. Arrow apps now render in a wry **child webview** placed over the pane body of the main window.

- `quiver-app/src/services/arrow_windows/embedded/`: `EmbeddedPages` implements `HelperLauncher`, so the
  supervisor (`ArrowWindows`: 4-app cap, eviction, reload, stop, prune) and its channel protocol
  (`HostToWindow`/`WindowToHost`) are unchanged; only the far end of the channel is now an in-process webview.
  `quiver-arrow-host` rules (CSP, host allow-list, shim injection, ws scoping) are untouched.
- Placement: the pane body reports its rectangle from a gpui `canvas` prepaint to `ArrowWindows::set_bounds`
  (deduplicated); `Visible` shows/hides pages, so only the visible app's page is on screen.
- **Linux**: wry's X11 backend needs GTK and an Xlib parent. GPUI's `X11Window::window_handle()` is
  `unimplemented!()`, so the main window's XID is found with x11-dl (the biggest window of this process via
  `_NET_WM_PID`), lazily on the page thread (resolving it during window creation left the first frame
  unpainted). A dedicated `quiver-gtk` thread runs `gtk::init` + `gtk::main`; jobs reach it through a glib channel
  (deprecated API, `#[allow(deprecated)]` with a comment). On a Wayland session `display::prefer_x11()` drops
  `WAYLAND_DISPLAY` when `DISPLAY` is set so the app runs through XWayland (a child X window cannot live in a
  Wayland surface).
- **macOS / Windows**: webviews are created on the UI thread from a GPUI foreground task (`thread_ui.rs`) with the
  window's own handle. **Written but never compiled-and-run on those OSes.**
- Overlay limit: a native view paints above GPUI's pixels, so the page hides (`set_covered`) while the header's
  actions menu is open. Dialogs live on the arrow's own page, not over the pane, so they are not affected.
- WebSocket relay (parity A2): `WsSession` (quiver-arrow-host) handles `ws-open/send/close` from the shim; the shim
  talks through `window.ipc.postMessage`, the host answers with `evaluate_script("__arrowShimReceive(..)")`.
- GPUI links GTK/WebKit on Linux again (the earlier "no GTK in the GPUI binary" benefit is gone).

## 2026-11-09 — Build facts found while porting

- The Rust release code only resolves the app's own release asset (page scrape, no api.github.com). The
  app self-update, Core update and rollback are ARROW.md lifecycles run by quiver.core; the desktop supplies
  `QUIVER_RELEASE_ASSET_URL`/`QUIVER_RELEASE_CHECKSUM` and the UI drives them over the Core API
  (`quiver-state::arrow_details`, `settings`). Fetching the sidecar Core binary and resolving
  `core-version.local`/channels happen at BUILD time (`scripts/*.mjs`, Makefile); `xtask` takes that over.
- No deep links, tray, single-instance or window-state persistence exist in the Tauri app: none ported.
- New crate `quiver-e2e` (bridge protocol/server/client/MCP/scenarios) is outside the prescribed layout:
  the bridge's wire types must be shared by the app (feature `e2e-bridge`) and the test driver.

## 2026-11-09 — Installed binary names stay as the Tauri release had them

The updater and installer contracts are text in the shipped `ARROW.md`, not code: `pkill -x quiverdesktop` /
`taskkill /IM quiverdesktop.exe`, the Linux/Windows/macOS detect commands, `%LOCALAPPDATA%\Quiver\uninstall.exe`
and the sidecar lookup (`quiver[.exe]` next to the running executable, `quiver-core-client`
`LocalConfig::bundled_next_to_current_exe`). So `cargo xtask package` installs the GPUI app as
`quiverdesktop[.exe]` and the quiver.core sidecar as `quiver[.exe]`, both in one directory, whatever the cargo bin is called. Consequence for dev:
the cargo bin `quiver` of `quiver-app` cannot have the sidecar copied beside it under the same name, so the
`[[bin]]` should be renamed `quiverdesktop` (then `make dev` drops the sidecar into `target/debug/quiver`).
Asset names stay selectable by `quiver-release`: `Quiver_<v>_<arch>.AppImage`, `Quiver_<v>_universal.dmg`,
`Quiver_<v>_x64-setup.exe`, plus `checksums.txt` (sha256sum format).

## Late decisions (integration, gate, e2e)

- **Pointer input for the e2e bridge goes through the OS.** GPUI 0.2.2's `Window::dispatch_event` returns a private
  type and cannot be called from outside the crate. Keyboard input uses `Window::dispatch_keystroke`; mouse and wheel
  events are injected with `xdotool` (X11), so they also exercise the platform input path. macOS and Windows have no
  pointer driver yet (the bridge reports a clear error there).
- **Screenshots** shell out to ImageMagick `import` (Linux), `screencapture` (macOS) or PowerShell (Windows): GPUI
  cannot read back its own frame buffer.
- **cargo-deny / cargo-audit.** Every ignored advisory is an "unmaintained" notice for a crate that arrives only through
  GPUI, wry or the keyring stack (see `deny.toml`). `cargo audit` still prints "unsound" warnings for `glib 0.18` and
  `rand 0.7` (transitive, via wry/GTK and GPUI); they are warnings, not vulnerabilities, and are re-checked on every
  GPUI bump. `NCSA` is allowed for `libfuzzer-sys` (build-time only).
- **Secret Service is required on Linux**, exactly as the Tauri app required it (the `keyring` crate). The e2e box starts
  `dbus` + `gnome-keyring-daemon`. No file-based fallback was added: that is a security decision for the owner.
- **Tokio context on the UI thread.** `app::run` enters the services' runtime for the whole GPUI thread, and the state
  streams capture a runtime handle when opened (a bare `tokio::spawn` from the UI thread panicked on Update).
- **Daemon reaping.** The sidecar supervisor reaps the daemon child on exit even while a supervised arrow keeps the
  stdio pipes open; otherwise quiver.core's `kill(pid, 0)` liveness probe sees a zombie for the full 90 s swap timeout.
- **After a reconnect the runtime overlay is dropped before the re-read** (`ArrowStore::forget_live_state`): the old React
  store kept it, which was invisible there but left "updating"/"running" stale after a Core swap natively.
- **Installed names** follow `ARROW.md` and the sidecar lookup: `quiverdesktop[.exe]` and the
  quiver.core sidecar as `quiver[.exe]`.
- **Removal of the Tauri tree** is its own commit; the old sources are reachable in git history (`git show b599652^:src-tauri/...`).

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
- `deny.toml` already allowed MPL-2.0; the two crates now say `MIT AND MPL-2.0`.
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

These used to be comments in `quiver-ui`:

- **Layers.** GPUI aborts the process when a deferred element draws another one, and a dropdown inside a dialog is that.
  `surfaces/layers/` hands a nested layer to the one around it, which draws it after its own content.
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
- **Shown**: the featured arrow in Discover, the app a search is inside of, a collection, the head of the download
  queue.
- **Nothing**, before any arrow was opened: the board's resting green.

A collection has the colour of its banner's edge, or the hue of its name when it has no banner or could not be read.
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

## 2026-12-24 — When a download finished

Downloads says "Today 1:24 PM", "Yesterday 9:02 PM", and the date before that. The day is that of this place, so the
offset comes from `chrono`, which GPUI's component crate already brings, for the moment the job ended and not for now:
a job from before the clocks changed keeps its hour. Twelve or twenty-four hours is what the system is set to
(`quiver_platform::clock`): the preferred hour format on macOS, the short time format on Windows, `LC_TIME` on Linux.
The time and the setting are read when the page opens, when a job ends, when the window becomes active (a computer that
slept may have missed a midnight) and when the day changes, not on each draw. Nothing on the page counts, so it is
drawn again by itself only at midnight. A system that does not tell its format is logged once and gets twelve hours.
On Linux the desktop's own setting (`clock-format` of `org.gnome.desktop.interface`) is not read, because nothing in
the app reads the settings portal yet.

The large card leaves out the "on disk" of the board: it would be the first number of "45.4 MB of 168.0 MB" again.

## 2026-12-24 — A card whose arrow has a job

While a job of its arrow waits, downloads or runs its steps, a card does not offer the same again: Get, Install and
Update go, from its button and from its menu, and Start goes too while a switch waits. Stop and Restart stay until the
steps run. The badge of an arrow that does nothing else says the job, in the words of the Downloads page (Waiting,
Downloading, Paused); once the steps run it has the board's own "Installing…" or "Updating…". An arrow that runs keeps
"Running". `CardJob` in `quiver-state` decides it for every page.

A method that runs on an arrow at rest gives its card "Working…" and no button, and its menu has only Open: Core
refuses a start while anything runs. A method beside a running arrow leaves Open and Stop.
