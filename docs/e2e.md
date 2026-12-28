# End-to-end testing and driving the app

Two things share one mechanism, the **e2e bridge**: the Rust scenario tests (`crates/quiver-e2e/tests/`) and an
agent (through the MCP server) both control the real app by talking JSON-RPC to a localhost socket the app opens
when it is built with the `e2e-bridge` feature.

## Debug-only guarantee

* The bridge exists only in binaries built with `cargo build -p quiver-app --features e2e-bridge`. Without the
  feature the code is not compiled in; with it, the socket still stays closed unless `QUIVER_E2E_PORT` is set.
* It binds `127.0.0.1` only.
* Release builds never enable the feature: `make build`, the `build-native` action and `cargo xtask package` do not.
  `cargo xtask check-release-artifact <binary>...` fails when a binary contains the strings `QUIVER_E2E_PORT` or
  `quiver_e2e`. CI runs it on the release build (`native-release-artifact` job), `cargo xtask package` runs it on
  the app before bundling, and `scenarios/build.sh` asserts the opposite for the box's binary.

## The box (`make test-e2e-box`)

`docker/e2e` is a disposable Linux desktop: Xvfb + openbox on `:1`, Mesa lavapipe (software Vulkan), WebKitGTK
for the pages of the arrows, ImageMagick/xdotool/scrot, Rust, and Go to build quiver.core. No browser driver and no
node.

```
QUIVER_CORE_DEV_PATH=../quiver.core make test-e2e-box               # all scenarios
QUIVER_CORE_DEV_PATH=../quiver.core make test-e2e-box TESTS="update_core glyphs"   # names containing these
SKIP_BUILD=1 docker compose -f docker/e2e/docker-compose.yml run --rm e2e scenarios/run-native.sh
docker compose -f docker/e2e/docker-compose.yml up --build                          # watch: http://localhost:6080/vnc.html
```

`scenarios/run-native.sh`:

1. `build.sh` builds four stamped quiver.core versions from `QUIVER_CORE_DEV_PATH` (`stable-26.5.90`..`93`,
   `-ldflags` stamps as the release workflows do), then the app with `--features e2e-bridge` (release profile,
   LTO off, stamped `QUIVER_DESKTOP_RELEASE_TAG=stable-1.0`) then the
   scenarios test binary.
2. Lays the app out as an installed bundle: `quiverdesktop` and the oldest quiver.core as
   the sidecar `quiver`.
3. Stands up the local GitHub stand-in (`fixtures/upstream-up.sh`): `github.com` resolves to it inside the box.
4. For every test in `cargo test -p quiver-e2e --test scenarios -- --list`: kills leftovers, wipes
   `QUIVER_E2E_TMP`, reseeds the upstream baseline (quiver.core release 1, quiver.desktop's `ARROW.md`, the
   fixture arrows; tests named `*generic_outdated_badge*` also get core release 2, `*arrow_apps*` and `*arrow_window*` get
   quiver.chat and the echo/short/static fixtures) and runs that one test with `--exact`.

Environment the tests read: `QUIVER_E2E_APP_BINARY` (the installed
`quiverdesktop`), `QUIVER_E2E_TMP`, `QUIVER_E2E_BUILD_CHANNEL`, `QUIVER_E2E_FIXTURE_NS`, `QUIVER_E2E_REQUIRED_NS`,
`QUIVER_E2E_UPDATABLE_NS`, `QUIVER_E2E_VERSION_CHECK_TTL`, `QUIVER_E2E_RESULTS`, `QUIVER_E2E_UPSTREAM_STATE`,
`QUIVER_E2E_UPSTREAM_LOG`, `QUIVER_E2E_CORE_MANIFEST`, `QUIVER_E2E_CORE_TAGS`, `QUIVER_E2E_CORE_ASSETS`,
`QUIVER_E2E_CORE_ASSET`, `QUIVER_E2E_CHAT_NS`/`_MANIFEST`, `QUIVER_E2E_ECHO_NS`, `QUIVER_E2E_SHORT_NS`,
`QUIVER_E2E_STATIC_NS`, `QUIVER_E2E_TCP_PORT`, `QUIVER_E2E_OLDER_RECORDS`, `QUIVER_E2E_TAG_RELEASE`, `QUIVER_E2E_ARROWS` (the folder of the fixture arrows), and `QUIVER_E2E_TEST_NAME`. Results land in
`docker/e2e/results/native/` (`SUMMARY.txt`, one `.log` and one directory per test, `upstream.log`, daemon logs, a
final screenshot).

The stand-in serves whatever sits in a release's directory at `releases/download/<tag>/<asset>` (including the
`checksums.txt` quiver.core verifies against) and answers `releases/expanded_assets/<tag>`. Every tag has a commit of its
own (`fixtures/tag-release.sh`, the same tag always the same commit), and `build.sh` stamps a Core with the commit of its tag.
A raw file is there under the name of its branch or tag and under its commit, as on GitHub. Without the second, a Core with
Fletcher on takes every arrow for a repository without a manifest and tries to draft one first.

What the box takes care of:

- The app is built in the release profile, because a debug build has a Core of its own in the checkout and the scenarios
  are about the one of an installed Quiver. Core is stamped, because it doesn't file an unstamped build in its catalogue.
- Nothing is built inside the checkouts, which belong to another system: what is built lies in volumes. The copy of Core's
  sources is made anew each time, since one stale Go file fails the build.
- Core and the app are the ones people get. Only the names of GitHub's hosts and one certificate authority are the box's.
- `api.github.com` answers in several lines with nested objects, as the real one does, because `install.sh` reads it
  without `jq`. A file `.nodigest` beside a release takes its digests away.
- The keyring is written unlocked before the start: to make one, the Secret Service would open a dialog.
- WebKitGTK can't start its own sandbox under docker's seccomp profile, so the box switches both off.

`queue`, `update_running`, `dependency_job`, `port_added` and `version_picker` need a Core with the
download queue. A Core without `/v0/download` fails the first three with "this Core has no queue".
`version_picker`, `switch_waits`, `replaced_while_open` and `switched_and_removed` also need a Core that switches versions, `switch_waits` one
whose jobs have `waiting_for`, `replaced_while_open` one that keeps the files of an app that is open, and `set_aside` one that sets the names of an older version aside and gives them back.

The scenarios in `scenarios/extensions` need a Core that knows `extends` and `extensions`. `e2e-parent` takes themes and
maps, `e2e-plain-theme` and `e2e-small-map` are one of each, and two later manifests of the parent drop the maps or
install themes another way. The stand-in answers GitHub's search for a topic with the repositories listed in
`topics/<topic>` of its state, and refuses every other search.

The scenarios in `scenarios/versions` use `e2e-app`, which has a desktop entry and a command and says its release when it
is opened, and `e2e-needs-app`, whose next release needs `e2e-app` of another channel. A switch gives the folder of an
arrow to its new name and leaves it where it is, so they look for the folder under the first name.
`e2e-replaced` brings its app in a folder of its own with a `portable` step, so its update replaces the whole folder while the
app is open.

`own_desktop_channel` switches the desktop itself, whose release is a script that starts the same program. `own_core_channel`
needs a Core that switches its own row.

No scenario covers sideloading yet.
`headless_update` is a Core without an app that updates itself.

The chat scenario needs a checkout of quiver.chat, from `QUIVER_CHAT_DEV_PATH` (`../quiver.chat` if unset), with its
interface built once: `npm ci && npm run build` in its `frontend`. The box has no node. Without the
checkout compose stops and names the missing folder; without the built interface only that scenario fails.

## Pictures of the app and the gallery

These run in the dev container and leave their pictures in `target/pictures/`, or in the folder `OUT` names:

```
scripts/box.sh bash crates/quiver-app/capture.sh home home-scrolled:scroll=800
scripts/box.sh bash crates/quiver-app/capture_boards.sh light
scripts/box.sh bash crates/quiver-ui/capture.sh actions:light overlays:dark:dialog
```

`capture.sh` of the app starts `--demo` and takes the client area for each `name[:action...]`. The actions are
`scroll=<px>`, `click=<x>,<y>`, `rclick=<x>,<y>`, `hover=<x>,<y>`, `key=<xdotool key>` and `resize=<w>,<h>`.
`capture_boards.sh` takes every screen in `light`, `dark` or `both`, each from a start of its own. The gallery's takes
`page:mode[:open]`. `QUIVER_BOX_SLOT` gives a build folder of its own to whoever builds beside another.

## Writing a scenario (`crates/quiver-e2e/tests/`)

Every scenario is `#[ignore = "runs only in the E2E box"]`: a plain `cargo test` lists them as ignored, and
`run-native.sh` runs them with `--include-ignored`. None skips itself. What it needs and doesn't find makes it fail.

`tests/scenarios.rs` is the one test target (`--test scenarios`); each scenario is a file in `tests/scenarios/`, in
the folder of what it is about, pulled in with `#[path]`. Everything they share is in `tests/support/` (reuse it, do
not copy it):

| Module | What it gives |
| --- | --- |
| `env` | `Env::load("name")`: reads the `QUIVER_E2E_*` names the box exports. Fails when `QUIVER_E2E_APP_BINARY` is unset or no file. `required(NAME)` / `optional(NAME)` read the other variables. |
| `home` | `Home::fresh(&env, name)`: a wiped `$QUIVER_E2E_TMP/<name>` (HOME; `QUIVER_HOME` is `<HOME>/.quiver`), with the version-check TTL config; `socket()`, `self_binary()`, `daemon_log()`, `env()`, `stand_in(program, script)` for a program Quiver would start. When it goes, also after a failure, it ends every process that lives in it, keeps Core's logs beside the pictures and removes the folder. |
| `headless_core` | `HeadlessCore::on_its_socket(&env, name, binary)` / `on_a_port(..)`: a Core without the app, on a home of its own; `printed()` is what it wrote. |
| `app` | `App::launch(&env, &home)` starts the app with the bridge env and connects; `wait_ready()`, `signal`, `route`, `node`, `matching(filter)`, `gone`, `until_state(what, holds)`, `find`, `click`, `scroll_to(id, screen)` (one notch at a time until the element, which has to be painted already, is whole in sight), `enter_text`, `with_prefix`, `shot(name)` (PNG into `$QUIVER_E2E_RESULTS/<test>/`). All waits are bridge signals, `wait.node` or `wait.state`. |
| `daemon` | `Daemon::unix(socket)` / `Daemon::tcp(port)` (+ `with_bearer`): plain HTTP to a quiver.core, not through the app. `until(what, limit, check)` looks once, and again after every message of Core's WebSocket channels (`core_events`). |
| `arrows` | the arrow API of a daemon: `arrow`, `wait_arrow`, `channels`, `library`, `check_now`, `add`, `runtime`. |
| `switching` | a switch that finds its app open: `open_during_the_switch`, `wait_until_it_waits`, `wait_told` (what Downloads and the page say), `wait_switched`. |
| `upstream` | the GitHub stand-in: `Upstream::load()`, `publish_core_release(tag)`, `publish_repo_tag(repo, tag)`, `publish_manifest(repo, tag, file)`, `hits(path)`, `core_tags()`. `hold(repo, tag, asset)` gives a `Gate`: every download of that file stops in its middle, `reached()` waits until one does and `open()` lets them go on. Core gives up on a download after 30 seconds without a byte. |
| `procs` | `alive`, `pgrep`, `daemon_version`, `kill`. |
| `screen` | the windows as the X server sees them: `windows_titled(title)`, `window_titled(title)` (fails unless there is exactly one), `until_shown(title, holds)`, which waits for the server's own events (`x_events`). |
| `arrow_windows` | the windows of arrows: `wait_window(title)` (exactly one, with its page), `wait_no_window(title)`, `wait_at_rest(app, identity)`; and what the app knows of them (`wait_open`, `wait_served`). |
| `checks` | `partial` (how much of a file Core keeps), `printed` (what an arrow prints, from Core's output channel), `queue` (the jobs of the download queue), `server` (whether an arrow answers on its port), `PlacedApp` (where the desktop entry and the command of `e2e-app` lead, and what opens). |
| `desktop` | the desktop around Quiver: `browser` (a stand-in for `xdg-open`), `ink` (how wide and high the white on a picture is), `native_menu`, `version_menu` (chooses a channel), `native_alert` (`shown(app, words)` waits for the system's alert with exactly that title, text and buttons; `close` presses its OK and waits until the main window has the keyboard; `agree` goes on in a question), `window_manager`. |
| `folder_events`, `process_end` | what the file system says (`Home::until(what, limit, check)` is the way in) and the end of a process (`end_of(pid)`). |
| `wait` | `within(what, limit, wait)`: a time limit that ends a wait which failed. Nothing here sleeps or asks again by the clock. |

Per-test isolation comes from `run-native.sh` (it runs every test alone with `--exact`, a wiped `QUIVER_E2E_TMP`, a
freshly seeded stand-in, and `QUIVER_E2E_TEST_NAME`). Ids the views report are listed in
`crates/quiver-app/src/views/README.md`; the ones the scenarios rely on beyond the screen/tile/sidebar ones are
`sidebar.build` (state: `core <build>; app <build>`), `console.line.<n>` (label: the row text, state: `log:<level>`,
`cmd`, `out:stdout|stderr`, `note:<tone>`), `consent` (the dialog that asks for permissions, label: its title) with
`consent.confirm`, `consent.cancel` and `consent.port.<port>` (state: the service that opens it, empty for the arrow
itself), `remote.toast` (label: what it says) with `remote.toast.close` while it is pinned,
`tile.<namespace>.badge` (label: the badge text) and the `[focused]`
suffix on `sidebar.search`'s state. App signals: `first-frame`, `core.ready`, `connection.ready:<id>`,
`connection.announced:<id>` (after a start or a switch: announcing Quiver to that Core is over, or was left out),
`route:<path>`, `alert.native.open:<words>` (Linux: the title, the text and the buttons of the system's alert that is
shown, each on a line of its own).

A refused press is in no node: look for its alert. `arrow.notice` is a job or a run that failed later.

The tabs of the sidebar are `sidebar.mode.{discover,library,downloads}` (state `selected`). Only the page of a
tab lights it.

### Ids of the list pages

`<ns>` is the namespace without its version.

| Page | Ids |
| --- | --- |
| Every list page | `screen.<page>`, `<page>.back`, `<page>.tile.<ns>` (state `lifted` while it is raised), `<page>.skeleton`, `<page>.error`, `<page>.error.retry`, `<page>.error.engine` (only while disconnected) |
| Every card | `tile.<ns>.start` (the button of a raised card), `tile.<ns>.badge`, `<page>.tile.<ns>-parent` on an extension (label: the name of its parent) |
| The question before a parent goes | `removal`, `removal.extensions` (label: which extensions go too), `removal.confirm`, `removal.cancel` |
| `home` | `home.featured.<action>` (`install`, `reinstall`, `update`, `switch`, `start`, `stop`, `restart`, `add-to-library`), `home.featured.progress`, `home.featured.details`, `home.chip.all`, `home.chip.<tag>`, `home.popular.browse-all`, `home.library.view-all`, `home.collections.view-all`, `home.empty`, `home.empty.search`. Its cards are `home.recents.tile.<ns>`, `home.popular.tile.<ns>`, `home.library.tile.<ns>` and `home.collections.tile.<id>` |
| `library` | `library.filter.{all,running,updates}`, `library.filtered-empty`, `library.empty`, `library.empty.search` |
| `recommended` | `recommended.chip.all`, `recommended.chip.<tag>`, `recommended.empty` |
| `collections` | `collections.empty` |
| `collection` | `collection.follow`, `collection.unfollow` (state `checked`), `collection.unresolved.<ns>` |
| `search` (also an app's extensions) | `search.count`, `search.sort.{relevance,name,stars}`, `search.for.field`, `search.for.clear`, `search.for.<ns>`, `search.facet.{type,tag,host}.<value>`, `search.facets.clear`, `search.shelf.{vault,network}`, `search.sources`, `search.inspector`, `search.empty`, `search.error`, `search.error.retry` |
| `downloads` | `downloads.current.banner`, `downloads.{pause,resume,now,cancel}`, `downloads.progress`, `downloads.now.<ns>`, `downloads.cancel.<ns>`, `downloads.again.<job>`, `downloads.clear`, `downloads.empty` |

### Ids of Settings and Remote control

A row reports `<row>.row`, `<row>.description` when it has one, and `<row>.reset` when it can go back to its default.
A row that shows a value has it as the label of `<row>.value`.

| Tab | Ids |
| --- | --- |
| All of them | `screen.settings`, `settings.tab.{general,appearance,remote,engine,developer}`, `settings.search`, `settings.search.clear` |
| General | `settings.language`, `settings.unfit-arrows` (state `checked`), `settings.about.{desktop,core}` (`.update`), `settings.about.updates`, `settings.about.check` |
| Appearance | `settings.theme.{auto,manual}`, `theme-*` (the editor), `settings.side.{left,right}` |
| Remote control | `remote.control` (state `checked`), `remote.row.<host>` (`.switch`, `.remove`), `remote.add`, `remote.add.{name,url,code,continue,back,cancel,submit}`, `remote.rename.{name,save,cancel}` |
| Engine | `settings.engine.{port-start,port-end}`, `settings.engine.{logs-disk,logs-level}`, `settings.engine.channel-select`, `settings.engine.channel.retry`, `settings.engine.path.setup`, `settings.engine.retry`, `settings.core.{installed,available,actions}`, `settings.core.{check,update}` |
| Developer | `settings.autoregister`, `settings.config.<option>`, `settings.indicator`, `settings.own-components`, `settings.console.open` |

### Ids of an arrow's page

| Part | Ids |
| --- | --- |
| The page | `screen.arrow`, `arrow.missing`, `arrow.error.{retry,engine}` |
| Banner | `arrow.hero.banner` (label: the name), `arrow.action.<action>` (the actions of `home.featured`, and `run` for a custom method), `arrow.progress` (label: what it does, state: the step), `arrow.job.{pause,resume,now,cancel}`, `arrow.preview`, `arrow.preview.steps`, `arrow.preview.configure`, `arrow.more`, `arrow.notice`, `arrow.notice.close` |
| Under the banner | `arrow.open-settings`, `arrow.open-inspect`, `arrow.parent`, `arrow.auto-made`, `arrow.link.<link>` |
| Side card | `arrow.version.{channel,version}` (before the arrow is in the library), `arrow.own-versions`, `arrow.build-match`, `arrow.runs-on`, `arrow.requirements`, `arrow.network`, `arrow.maintainers` |
| Extensions | `arrow.extensions`, `arrow.extensions.search`, `arrow.extensions.kind.<kind>`, `arrow.extensions.open-in-search`, `arrow.extensions.none` |
| Settings | `arrow.settings`, `arrow.settings.{general,variables,version,extensions,dependencies}` (state `selected`), `arrow.settings.value.<variable>` (state `value=<value>`, empty for a secret), `arrow.settings.version.{channel,version}`, `arrow.settings.status`, `arrow.settings.{apply,cancel,close,update,uninstall,remove,ask-again}`, for an extension `arrow.settings.<action>.<ns>`, `arrow.settings.uninstall.<ns>` |
| Inspect | `arrow.inspect`, `arrow.inspect.{what-it-does,manifest}` (state `selected`), `arrow.inspect.platform`, `arrow.inspect.close` |

### Ids of an arrow's own window

| Part | Ids |
| --- | --- |
| The window | `arrow-window.<ns>` (label: the name) |

It is asked for like every other id, whichever window is in front, and is gone with the window. The page below the
header is the arrow's own and has no ids. `state.dump` has the open windows and what their pages asked for
(`arrowWindows`), and in the tree of X windows a window has the arrow's name as its title.

## Bridge protocol

Newline-delimited JSON-RPC 2.0 over TCP, `127.0.0.1:<port>`. The app prints `QUIVER_BRIDGE_PORT=<port>` on stdout
when it listens (`QUIVER_E2E_PORT=0` picks a free port). Element ids are the stable ids components report.
A click, a pointer and a scroll go to the window that shows the element, which is brought forward first. An
element outside its window is waited for and then refused: scroll to it. Keys, a resize and a screenshot are for the
main window.
Source of truth: `crates/quiver-e2e/src/protocol.rs` and `server.rs`.

| Method | Params | Result |
| --- | --- | --- |
| `app.ping` | | version info |
| `ui.tree` | | every element painted in the last frame (id, kind, label, enabled, state, bounds) |
| `ui.find` | `{id}` | the node or `null` |
| `ui.click` / `ui.double_click` / `ui.hover` | `{id}` | `{}`. Acts once what changed before is painted, and waits for the element to be there, enabled and inside the window |
| `ui.type` | `{id?, text}` | focuses `id` when given, types `text` |
| `ui.key` | `{keys}` | presses a chord: `enter`, `cmd-k`, `ctrl-shift-p`. `enter` is the real Return key, and the answer comes once Quiver got it |
| `ui.scroll` | `{id, dx, dy}` | logical pixels |
| `wait.signal` | `{signal, timeout_ms}` | waits for a named, latched app signal. Never a sleep; error `-32001` on timeout |
| `wait.node` | `{id? , prefix?, label_contains?, state_contains?, y_lt?, y_gt?, enabled?, present, timeout_ms}` | waits for an element matching the filter to appear (or, with `present: false`, for none to match); returns the node |
| `state.dump` | | JSON snapshot of the app state |
| `wait.state` | `{after, timeout_ms}` | `{revision, state}`: the same snapshot, once its number is above `after` (`0` answers at once). Error `-32001` on timeout |
| `logs.recent` | `{n}` | last `n` lines of the app's log, as they are in its file |
| `window.screenshot` | | `{png_base64}` |
| `window.resize` | `{width, height}` | `{}` |

Unknown method: `-32601`. Tests never sleep: they wait on `wait.signal` / `wait.node`.

### On Windows

The bridge has the mouse and the keys of the system on Linux only, by way of `xdotool`.

- **Work on Windows**: `app.ping`, `ui.tree`, `ui.find`, `wait.signal`, `wait.node`, `wait.state`, `state.dump`,
  `logs.recent`, `window.resize`, `ui.type` without an `id`, `ui.key` with any chord but `enter`, and
  `window.screenshot`, which is a picture of the whole primary screen there.
- **Refused with error `-32000`**: `ui.click`, `ui.double_click`, `ui.right_click`, `ui.hover`, `ui.scroll`,
  `ui.type` with an `id` (it clicks the field first), `ui.key` with `enter`, and `os.key`. The message names what was asked, for
  example `no click at 12, 7 of "Quiver": the bridge has the mouse and the keys of the system on Linux only`.

macOS refuses the same.

## The ids are checked

`cargo xtask check-ids` (`make check-ids`, part of the gate) fails when a scenario asks for an id the app never reports.
It reads the source of both. From the scenarios it takes whatever is passed to `click`, `node`, `find`, `gone`, `hover`,
`scroll`, `type_into`, `enter_text`, `with_prefix` and the like, and the `id` and `prefix` of a filter: a text, a
`format!`, a constant, or a variable that was given one of them in the same function. Any other text that begins like
an id of the app is checked too.

What it can't see:

- An id that is put together at run time or comes in as an argument, such as `click(&row.id)`. In a `format!`, what is
  filled in stands for any text.
- Whether the app shows the id at that moment. It knows only that the text stands somewhere in the app's source, so a
  single word such as `consent` passes when the app uses that word for something else.

## MCP server: drive the app from an agent

`quiver-mcp` (`crates/quiver-e2e`, binary `quiver-mcp`) is an MCP stdio server over the same bridge. Tools:
`app_launch {binary, env?}`, `app_stop`, `ui_tree`, `ui_find {id}`, `ui_click {id}`, `ui_type {id?, text}`,
`ui_key {keys}`, `ui_scroll {id, dx, dy}`, `wait_signal {signal, timeout_ms?}`, `wait_node {id, present?,
timeout_ms?}`, `state_dump`, `logs {n?}`, `screenshot` (returns a PNG).

Build both binaries with the bridge, then register the server, for example in `.mcp.json` at the repo root:

```
cargo build -p quiver-app --features e2e-bridge
cargo build -p quiver-e2e --bin quiver-mcp
```

```json
{
  "mcpServers": {
    "quiver": {
      "command": "target/debug/quiver-mcp",
      "args": []
    }
  }
}
```

Then ask the agent to `app_launch` with `binary` set to `target/debug/quiverdesktop` and an optional `env` such as `{"QUIVER_HOME": "/tmp/quiver-agent"}` to keep it away from your real
home. On Linux without a display run it under `xvfb-run -a` with `ZED_ALLOW_EMULATED_GPU=1`, or inside the box.

## The demo's screens

`--demo` reads these variables:

| Variable | Values |
| --- | --- |
| `QUIVER_DEMO_ROUTE` | `first-launch` (its card), `first-launch:arrow` (the page of that card), `recommended`, `library`, `downloads`, `collections`, `collection:<namespace>`, `search:<query>`, `extensions:<namespace>` (an app's extensions), `settings[:appearance\|engine\|developer]`, `remote`, `arrow:<namespace>[:settings\|variables\|inspect]` (`settings` opens Settings at General, `variables` at its variables, `inspect` opens Inspect; an unknown namespace is the 404 state) |
| `QUIVER_DEMO_THEME` | `light`, `dark`: the Manual theme in that scheme. `auto-light`, `auto-dark`: the Auto theme on a system in that mode |
| `QUIVER_DEMO_SIDEBAR` | `left\|right[:<width>]` |
| `QUIVER_DEMO_FOLDER` | The name of a folder of the library, which gets its first three arrows |
| `QUIVER_DEMO_STATE` | `empty`, `loading`, `failed`, `unreachable`: what every page and the sidebar have read |
| `QUIVER_DEMO_STRIP` | `none`: the strip that says it is a demo is left out |
| `QUIVER_DEMO_HOSTS` | any value: remote control is on, with a second host |
| `QUIVER_DEMO_EXTENSIONS` | any value: the library has the extensions of Minecraft Server |
| `QUIVER_DEMO_CORE` | What Settings read of Quiver Core: `current` or `outdated` (Quiver's own two arrows are installed, without or with an update), `changed`, `failed`, `waiting` |
| `QUIVER_DEMO_OPEN` | `consent:<namespace>`, `removal:<namespace>`, `window:<namespace>` (the arrow's own window), `toast`, `toast-failed`, `toast-pinned`: what is open at the start |
| `QUIVER_DEMO_CONSOLE` | any value: the console is open |
| `QUIVER_DEMO_PICTURES` | An address that serves `icon.png` and `banner.png`: Minecraft Server wears them |
| `QUIVER_DEMO_PICTURES_BY_NAME` | An address that serves `<slug>-icon.svg` and `<slug>-banner.svg` for the arrows that have pictures of their own |
| `QUIVER_DEMO_FEATURED` | The slug of an arrow of the library that Discover's large card shows |
| `QUIVER_DEMO_CURRENT` | `paused`, `installing`: how the large card of Downloads stands |
| `QUIVER_DEMO_NO_ANSWER` | any value: the page of an arrow never gets its answer |
