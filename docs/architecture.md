# Architecture

Quiver Desktop is a native Rust application on GPUI. Dependencies point one way; `cargo xtask check-deps`
enforces it (CI runs it) and `cargo xtask check-layout` enforces the size and naming rules, one type a
file, and that no file carries a comment or silences a lint.

## Crate graph

```
quiver-theme      (tokens, contrast, the colours of art, what is painted behind the window; no internal deps)
quiver-platform   (paths, settings files, keyring, fd limit, clock, menus, windows and where they open, the pages' native
                   views, the rule for links, names and places of downloads)
quiver-core-client(transports, sidecar, remote, ConnectionManager, console exec, self-announce)
quiver-arrow-host (arrow-app:// protocol, hosts, CSP, injection, sockets, a page's messages)  -> core-client
quiver-release    (release resolution, build stamp)                                    -> core-client, platform
quiver-state      (stores, queries, listeners, feature view-models, i18n)              -> core-client, release, arrow-host, platform, theme
quiver-ui         (GPUI component kit + gallery)                                       -> theme, gpui
quiver-e2e        (debug control bridge protocol/server/client/MCP)                    -> no app crates
quiver-app        (views, services glue, binaries)                                     -> everything above
xtask             (check-deps, check-layout, check-ids, gate)
```

The no-GPUI crates (`theme`, `platform`, `core-client`, `arrow-host`, `release`, `state`) may not depend on
`gpui`. `quiver-app` is the only crate that wires them to the UI.

## Rules

- Files under 300 lines, hard limit 500. No `utils`/`helpers`/`common`/`misc` modules.
- `thiserror` per library crate; `anyhow` only in `quiver-app` and `xtask`.
- No `unwrap`/`expect` outside tests (workspace clippy lints).
- Views hold no business logic: decisions live in `quiver-state`.

## Where things live

| Subject | Place |
| --- | --- |
| Connections: local, remote, their transports | `quiver-core-client` |
| The console of quiver.core | `quiver-core-client::console`, `quiver-state::console` |
| Pages of arrows | `quiver-arrow-host`, `quiver-app/src/services/arrow_windows`, `quiver-app/src/arrow_windows` |
| Quiver's own release and build stamp | `quiver-release` |
| The limit of open files, places on disk, the keyring, menus as data | `quiver-platform` |
| Windows | `quiver-app/src/window`, `quiver-platform::placement` |
| Menus | `quiver-app/src/menu`, `quiver-app/src/services/native_menu` |
| Start, end and log | `quiver-app/src/services/lifecycle/`, `main.rs`, `quiver-app/src/logging/` |
| Answers and messages of quiver.core, and what is kept of them | `quiver-state` (`domain`, `dto`, `store`, `listeners`, `queries`, `persistence`) |
| Colours, radii and sizes | `quiver-theme` |
| Widgets | `quiver-ui` |
| A feature | `quiver-state/src/<name>` (what it decides), `quiver-app/src/views/<name>` (what is drawn) |
| The script every arrow's page gets | `quiver-arrow-host/assets/shim.js` |
| End-to-end tests | `quiver-e2e` |

Features: arrow-app, arrow-details, collection, collections, console, downloads, first-launch, home, library,
recommended, remote, search, settings, shell, sidebar, theme.

## Answers from quiver.core

`quiver-state::transport::api` reads every answer, `transport/envelope.rs` holds the envelope: `success`, `error`,
`code`, `detail`, `data`, `namespace`.

- A failure becomes an `ApiError` with the status, `code` and `detail`. `error` is for people and never decides
  anything. `namespace` is the row the answer is about, which is the new one when a switch is refused after the arrow has
  its new name. A status of 0 means no answer came. An older quiver.core sends no `code`.
- Only a `GET` is retried, and only on a 502 or 504 that `TransportCoreApi` made itself because no answer came.
- A body that isn't an envelope reads as no body. A 202 with an envelope keeps its data, such as a job's id.

### Contract examples

`crates/quiver-state/tests/fixtures/contract/` holds quiver.core's example of every body and live message, byte for
byte, and `source.txt` names the commit they come from, with the heads of branches that aren't in it yet. The examples
change in quiver.core first and are then copied again. For what quiver.core has no example of, such as a runtime that
loads a file, the example is written from its DTO.

`tests/contract.rs` has one check for each file, in `tests/contract/`. It fails when the files and the checks aren't
the same set, and runs every check on its file. A check decodes the example and compares it with a whole expected
value. Fields that Desktop's types don't have are ignored. The messages of the output channel have no type in Desktop,
so those two are compared as JSON. Requests are compared the other way: what Desktop sends must be the example.

`FakeCoreApi::with_examples` answers with the same files.

## Search

One search has two lanes, and both end in `SearchStore`:

- **Local**: `GET /v0/search`, sent as soon as the words are known. A new answer replaces the one before.
- **Network**: a discovery job, started by Enter or after 600 ms without typing, whose results arrive one by one. They
  have no score, so they stay in the order they arrived.

What the store keeps, and why:

- The local answer can arrive after the network pass has begun. It fills its shelf and never takes the phase back.
- The job's summary is kept in the store, because quiver.core forgets the job 30 seconds after the pass ends.
- `submit_query` carries the words, not a flag. The field and the page are siblings, and the words may
  change between the request and the moment the page takes it.
- Restoring a page isn't a new search. The local lane runs again, and the network isn't asked.
- New words cancel both lanes. Enter cancels only the network pass, so the local answer that is on its way still counts.
  That is why `Control` has two generation counters.
- An ask runs as a task of its own and takes its words only while its counter still holds. Words that were replaced
  before its turn came are never asked, and it never asks for the words that replaced them.
- A `SearchSession` that is dropped cancels both lanes, because its tasks would outlive it. The search pages share one
  that stays as long as Quiver runs, so leaving a search page keeps its pass. The first
  search on another host gets a new controller from the same session, and the old one is cancelled then.
- The extensions on an app's page have a session of their own. An empty field there lets go of both lanes, and going on
  to the search page cancels the pass, because that page asks for the same words itself. When the sidebar's field is
  cleared, the page of a general search keeps its pass and goes on showing what was found. An app's search page goes to
  blank words instead, which cancels both lanes.
- Closing the stream is how a pass is cancelled. quiver.core has no request for it.
- Neither lane names a platform. `SearchPage` leaves out what isn't made for the host in use (`library/listing.rs`), as
  Discover does, unless the setting lists it. Both get the platform from `AppModel::lists_only_for`. The local lane asks for
  quiver.core's largest `limit`, 100, because sorting and narrowing work on the answer Desktop holds. Core counts those
  100 before anything is left out, so with more matches than that an arrow that fits can be missing. When every host has
  answered and nothing is left to show for this reason alone, `EmptyState::OnlyUnfit` names the platform.
- `SearchSession` keeps the host its search was asked on. On another host the same words are searched anew: what was
  found goes at once, and an answer of the host before is dropped (`Control`). Without words nothing is asked. A host
  that comes back is asked again only when the search on it had failed.
- A typed namespace that exists is opened, and nothing is searched. Quiver asks for the arrow and the collection of that
  name at once. Core answers 500 and not 404 when an arrow's repository is asked for as a collection, so an arrow that
  exists counts all the same. A namespace with a version is never asked for as a collection.
- For one frame after the route changes, the store may still hold the answer to the words before. The page shows an
  answer only when its words are the store's.

`SearchEntry.namespace` has no version, and `versions` carries them. `installed` and `known` say what quiver.core knows of
an arrow, which is more than the library has, so only a row of the library puts one under "In your library"; everything
else is "From the network". A `ListedArrow` puts the row of the library beside the result, and a card takes its
state and its version from that row.

A `SearchPath` says what is searched: every arrow, or the extensions of one app. Both are the same page. An app's page
starts with its extensions before a word is typed, narrows them by the types the app accepts, and reads those types from
quiver.core when the library doesn't know the app.

## Library tree

The saved tree has the order, the folders and what is folded. Each host has its own, under its own key in
`library.json`. A tree knows its host, and it ignores a catalog that comes from another. `LibraryTree::follow` is the
only way a catalog reaches it, and only one that is `Ready`: one that is still loading, or that failed, would empty the
tree. A version that was switched takes the old one's place and fold first. Arrows are added and removed after that.

Desktop doesn't always see a switch happen, so the tree finds it in this order:

- The switch was noted. Desktop writes from which version to which in the settings file (`switches`) before it sends the
  request, so the note is there after a restart too. It counts once the new version is there and the old one isn't.
- Exactly one placed version of an arrow is gone, and exactly one new version came: the new one takes its place. A
  version that was seen installing was installed beside the other, so it takes nobody's place.

While a switch that was sent has no answer, the library has both versions for a moment. The new one isn't shown until the
old one is gone.

The arrows and the runtimes have a stream each, and either can come back first or alone. So when the arrows' stream
comes back, the library and what is under way are both forgotten and both read again. `Runtimes` asks until there is an
answer. An answer counts only for the connection it was asked on, and never replaces what the stream has said of a row
since.

`version_switch` has the rules. Known limit: a version that was removed while another was added somewhere else, in one
absence or while Quiver is connected, looks like a switch. Its values go along and are never deleted.

`LibraryStore` holds the tree of the active host. `edit` changes it and saves it, in one step. `LibraryKeeper` follows
the messages of a host: it brings the library and what was installed together and gives them to the saved settings and
to the tree. When the host changes, the arrows are emptied first and the tree of the new host is loaded after that, so the
arrows of one host never reach the tree of another.

The last readable form of `library.json` is kept beside it, in `library.backup.json`. A saved tree that can't be read is
never overwritten: it is kept in the file under another name, `<host>.unreadable-1` and so on, and the host gets its
tree from the backup. A file that isn't JSON at all is kept as `library.json.unreadable-1`, and the backup takes its
place for every host, as it does for a file that is gone. Without a backup the host starts with a new tree. If the
broken one can't be set aside, nothing is saved in this session. A toast tells every edit that isn't saved, for whatever
reason (`model/toasts/unsaved.rs`). What a catalog changed is only logged.

`services/saved_files/backed_up_file.rs` is the only writer of a file with a backup. It writes the backup first, so the
backup is never older than the file. When the file then can't be written, the backup goes back to what the file has, so
a save that failed doesn't come back later. A readable file takes nothing from its backup: a host that is only in the
backup leaves it at the next start. A damaged backup beside a readable file is set aside and written anew.

When Quiver starts, `LibraryStore` and `SavedSettings` read every host once. `keep_spare` gives the backup what the file
has for a host, but only after that was read without an error, so a damaged entry never takes the place of a good spare.

`SettingsStore` keeps a change in memory only when the file has it, so what couldn't be written is written the next
time. Each file is synced before it replaces the last one, and its folder after that. A new file that couldn't be
finished is removed.

### Dragging

`placement` decides where a drop lands and `SidebarList::mark_of` which row shows it. `views/sidebar/parts/drag` finds the
row under the pointer and ends the drag. What is in the person's hand is a `CarriedArrow`, which says whether it came from
a page or from the sidebar, or a `CarriedFolder`. A `CarriedJob` of the downloads is neither, so the sidebar doesn't take
it.

## The first launch

`FirstLaunch` has its stages, their times and what the library's place in the sidebar shows. `AppModel` turns it
(`model/first_launch.rs`), `views/first_launch` draws the card and that place, and `sidebar/parts/first_launch.rs` the
resting controls. Until it is over the page of an arrow reads nothing from Core and has no way back: `Shown::of` takes
Quiver's own, which `OwnArrow` reads from the `ARROW.md` that is built into the app.

## Notes for the views

- A card acts on the version it shows. `TileInput::from_listed` and `from_arrow_entry` have the namespace of the row,
  with its version, and the tile passes it on as it is. Only the page it opens has the bare namespace, because the old
  routes compare bare ones.
- A new page takes the keyboard from whatever had it, except Search, whose field keeps it.
- GPUI ends a text in "…" only when its box has a definite width. In a box that shrinks, `TrackedText` paints the text
  and shortens it.
- Art without a banner is drawn on the colour of its icon. `ArtCache` in `quiver-state` decides it, for the window too,
  `ArtReader` reads the icon, and `ArtGrounds` in `quiver-ui` is how a card asks for it.
- `views/hosted` is how a namespace is written for people: `Forge::before` knows github.com and gitlab.com by the whole
  first segment, and `HostedText` draws the icon in place of the host. Probes, the clipboard, the search and Core get
  the whole text.
- `Sidebar::follow_jobs` gives the rows their `RowJob` when the downloads change; the list isn't built again. A job goes
  before the state of its arrow: Core still says `absent` while the files of an install come.
- A hidden sidebar is still drawn, past the edge of the window, so the Tab key reaches it. The focus in it brings it in
  as a card, as the pointer at the edge does. `AppFrame` gives the order of the keyboard: sidebar, its edge, page.
- The overview of the hosts is open or closed in `AppModel::overview`, and `quiver-state` decides what turns it and
  which host a swipe goes to. `HostCrossing` has the host that is shown and the one in use, which differ while a switch
  runs. The sidebar keeps the list of the host it leaves, so both lists are there while they
  slide. A gesture of the wheel ends when no movement comes for 130 ms, because GPUI doesn't say it on every system.

## Dialogs and the keyboard

`OpenModals` in `quiver-ui` knows the dialogs and sheets that are drawn in each window. The one on top has the keyboard.
It names its first field with `first_focus` and never takes the focus itself.

A control can go while it has the keyboard, be it the button that opened a dialog, a row or Start once an app runs. The
smallest place around it that is still drawn then holds the keyboard (`TabPlace`): Enter and Space do nothing there, and
Tab goes on to its first control. The kit's containers are such places: a card, the buttons of a large card, a list of
rows, the rail of the hosts, a `ScrollArea` with the body of a page or a dialog, a dialog or sheet itself. The shell adds
the groups of the sidebar (header, search, modes, footer), its page, and one around the whole window.
Another container becomes one with `keeps_place`. A control that is only disabled keeps the keyboard.
A place never takes a click: one on its empty space is left to what is around it.

A `RowTree` and a `CardGrid` draw only what is in view, and besides that the row or card with the keyboard, so scrolling
takes it from nobody (`is_the_holder`). A button that means something else after a press is another control: its id says
what it does, or its focus goes by its label (`focus_of_meaning`), as on the cards, whose id stays the same.

What borrows the keyboard remembers where it came from with `CameFrom`: the control and the places around it.
`ModalsInWindow` does so for dialogs, `ToastKeyboard` for a pinned toast. Afterwards the control has the keyboard again
if it is still there, or else the nearest place that is, unless the person has moved the keyboard meanwhile.

A button is pressed by keyboard only when Enter or Space went down on it and not only came up there, so the Enter that
closes a dialog doesn't press what is behind it. `Pressable`, `TreeRow` and `Tile` go through `clicked` for that.

## Motion

A person can ask their system for less motion. `quiver_platform::motion` has the answer as a `MotionPreference`, read at
the start and told again whenever it changes:

| System | What is read | How a change is heard |
| --- | --- | --- |
| macOS | `accessibilityDisplayShouldReduceMotion` | The workspace's notification about its display options |
| Windows | `SPI_GETCLIENTAREAANIMATION` | `WM_SETTINGCHANGE`, in a window that is never shown, on a thread of its own |
| Linux | `gtk-enable-animations` | The setting's notify signal, on the GTK thread |

`quiver-app/src/services/motion` hands it to `quiver_ui::WantedMotion`, the only owner of it in the interface.
Everything that moves goes through `quiver-ui/src/motion`, and no view asks by itself:

- A `Glide` is read and sent off at a `Moment`, which has the time and the wanted motion. With less motion it is where it
  belongs at every moment, also when it was on its way.
- `glided`, `followed` and `entered` make the moment themselves. What the fingers hold follows them either way.
- `Repeated` names what repeats and says which of it is essential: the spinner (`Spinner`) and the bar without a number
  (`UnknownProgress`) keep their steps, because they are the only sign that work goes on. The dots of a running arrow
  (`RunningDots`) and the arrow of a download (`DownloadingDots`) stand on their first frame, and a placeholder (`Skeleton`) has no band of light.
- `SpinnerClock` draws the spinner, the bar without a number, the dots of a running arrow and the arrow of a
  download, all together and once in 90 ms. The band of light asks for every frame for as long as a placeholder is seen: it crosses the whole window, and
  at those steps it would jump.
- A `PointerGlide` eases what the pointer does to a control, in and out. Its `watcher` is a child of that control.
- `HostPanes::slides_for` says how long a list that leaves is waited for.
- A progress with a number shows each new number at once.
- A card doesn't fly into its page nor back (`motion/flights`).

## Starting the app

The window's thread isn't a thread of the async runtime. `app::run` enters the runtime for its whole life, so a
`tokio::spawn` that a view reaches without a handle doesn't stop the app. GPUI has no HTTP client of its own, so
`app::run` gives it one for remote images.

## The log

`quiver-app/src/logging` is the only logger. `main` starts it right after it has
set the environment, which must be done while there is one thread. Every line of `log::` and every panic ends up in one
file:

| System | File |
| --- | --- |
| macOS | `~/Library/Logs/com.rabbytesoftware.quiver/quiver.log` |
| Windows | `%LOCALAPPDATA%\com.rabbytesoftware.quiver\logs\quiver.log` |
| Linux | `$XDG_STATE_HOME/com.rabbytesoftware.quiver/quiver.log`, or under `~/.local/state` when it isn't set or is relative |

- A file goes up to 5 MB, then it becomes `quiver.old.log` and replaces the one that had that name. On macOS and Linux
  only the person's account can read them, and a link or a pipe with that name is left alone: then there is no log. On
  Windows the folder's own rights see to that.
- When the file can't be opened at the start, one line on the standard error says so.
- The crates of Quiver are kept from info up, or from debug up with `QUIVER_LOG=debug`. Other crates only from warning
  up. A line of quiver.core that starts with `[core]` counts as one of Quiver's.
- `WaitingLines` holds up to 1024 lines for the thread that writes them. When it is full, or when the file can't be
  written, lines are lost and the next line that is written says how many. Nobody waits for the disk, except at the
  end: quitting waits up to a second for the lines that are left.
- A panic waits the same second for the lines before it. Then the thread that panics writes its own line to the file
  itself, without the queue or the writing thread.
- `logging/cleaning` goes over every text before it is kept: who and what is in an address, the values of names like
  `token` or `password`, tokens, values that an error quotes, and the content of a page. It is a net under the rule and
  not the rule. A line must not name a token, a variable's value, an address as a person typed it, or a page's content.
- An error of a request is logged through `Error::without_what_core_said`, which `quiver-core-client` and `quiver-state`
  both have. It keeps the status and leaves out what Core answered. When no answer came (`ApiError::is_unanswered`), the
  transport's own words are kept, also with the 502 or 504 that it uses itself. `malformed` says of an answer that can't
  be read what kind of mistake it has, and where if serde knows the place, and quotes nothing. What a person typed into
  a search isn't named.
- A type that holds one of these doesn't show it in `Debug`: `AddSubmission`, `PairingCode`, `ActiveRun`, `LastReturn`,
  `SwitchRequestDto`, `FormField`, `RawResponse` and `Headers`. A new one follows them.
- The E2E bridge hears the same cleaned lines through `e2e_bridge::logged`, which does nothing in a release.

## Arrows in quiver-state

Every decision behind the arrow page, an app's extensions, downloads and saved settings is in `quiver-state`.

| Module | What it decides |
| --- | --- |
| `arrow_details/banner` | The main button, the icon buttons, the menu and the progress block, from the state and the job |
| `arrow_details/page` | Everything on the page of an arrow, from its detail, the library and what is under way |
| `arrow_details/page/notice` | The one line of the banner about a run that failed later, without the arrow's name, the whole line for its tooltip, and what closing it closes |
| `arrow_details/run_failure` | Which step of a run failed, its error, and whether its program can say more |
| `arrow_details/settings_dialog` | The sections of an arrow's Settings and their rows |
| `arrow_details/removal` | Whether an arrow is uninstalled or leaves the library, or neither |
| `arrow_details/inspect` | The steps of each method, as the manifest declares them for a platform |
| `arrow_details/steps` | How the steps of a run and of a manifest read, and which one failed |
| `arrow_details/readme` | The blocks a README is shown in |
| `arrow_details/reading` | Which version a page shows, and its detail as Core sends it |
| `arrow_details/invoke` | Every start of a method |
| `arrow_details/tries` | What a person asked for, whether it is under way, and what can refuse it |
| `refused` | How a refused press reads: its title, its reason and the way on, and which one is told next |
| `arrow_details/version` | Channels, when Switch is offered, and the release of Quiver's own row |
| `arrow_details/variable_form` | The settings form and its limits, filled from what is saved |
| `consent` | Which permissions to ask for, and which an earlier yes covers |
| `extensions` | What is installed in an app, and what removing the app takes with it |
| `downloads` | What is under way on a host, as Downloads, the cards, the rows and the pages show it |
| `downloads/under_way` | The jobs, from the runs of quiver.core and the starts that wait for an answer |
| `downloads/printed_lines` | The last line that each failed program printed |
| `saved_settings` | An arrow's values and answers on one host |
| `version_switch` | Which version of an arrow replaced which, and what a departure from the library means |
| `arrow_app/hosting` | When an arrow's window opens, comes forward, loads its page again and closes |

`arrow_details/banner/offer.rs` says what an arrow offers now. The banner, the menus, the rows, the cards and Home all
take it from there.

### What is under way

quiver.core has no list of jobs. It has a runtime for each arrow, and a download is a step of a run that says how far it
is and where in the line it stands. `UnderWay` makes the jobs from them:

- A run of `_install` or `_update` is a job. It is loading, paused, waiting or, without a download, installing.
- An update of the row that a switch went to is a switch, for as long as this Quiver runs.
- A start that has no answer yet is a job too: quiver.core installs what an arrow needs first and answers after that. It
  goes on while one of its needs is installed, also when the answer didn't come in time.
- A run that ended is kept until Quiver ends, at most fifty of them, and a run nobody saw begin isn't told as finished.

`listeners` reads for it: `Runtimes` the whole list at each connection, `RuntimeStream` every change, `KnownStarts`
whether each version can be started, and `PrintedReasons` what a failed program printed last. The last two ask for one
thing after the other in the background, and for each version or run once.

### Starting a method

`Starts::start` is the only place that starts a method. It reads the arrow's detail, then checks that an extension has
its app, that the host has a build, that the permissions were agreed to and that the saved values are valid. When one of
these needs the person, it answers with a `StartAnswer` and has sent nothing. The caller asks and calls again with the
answer in the `StartRequest`. Restart asks before it stops anything, and gives up when the stop fails or takes more
than five minutes.

The same start, uninstall or removal is never sent twice at once. A second start or uninstall answers `UnderWay`, as
does one of a method that the arrow already runs. Stop of an arrow that has stopped answers `UpToDate`.

A start that put its arrow in the library and is refused takes it out again, before it answers. An arrow that was there
already stays, and so does one whose run began. When it can't be taken out, that is logged and the answer is about the
start.

`Starts::tries` keeps which runs were closed in the banner and what is being sent.

In `quiver-app`, `views/starting` is the way to it for the page, the sidebar and the cards. It opens the consent dialog
and tells what was refused. An answer that comes after the host changed is told as well: Core's own reason when Core
gave one, else that another host is in use. What was opened with `open_modal_of_this_host` closes when the host changes;
`AppModel` sees to it. The dialog gives a yes back to who asked for it. A late `OpenParent` opens nothing when the
person went to another page, and is told instead. An update card in Settings calls `Starts` itself, because the card
shows the update on its way, also after a yes.

### A press that is refused

What a person did in Quiver's windows and what came back refused, or couldn't be sent, is told in the system's alert.
Its title says what failed, its text is the whole reason.

- `quiver-state/src/refused` makes a `RefusedPress` of it. `reason_of` turns every error into a sentence without a code,
  JSON, or the address of a socket. A `WayOn` is the one other button: "Add to Library anyway", or "Configure", which
  opens the arrow's Settings at Variables. Everything else has OK alone.
- `model/refusals.rs` takes it (`refuse`) and `WaitingRefusals` keeps the order: one is told at a time, the next when
  that alert has ended, and none while another alert or question is open. The same one isn't told twice in a row.
  A question about a removal waits for an open alert as well (`after_alerts`).
- `views/refused` shows it over the main window. Where no alert can be shown, a pinned toast says it, with the reason.
- The banner has only what comes later without a press: a run that failed, an arrow that Quiver lost track of
  and one that isn't made for the host.
- A toast tells what nobody pressed: a host that is lost by itself, a file or tree of Quiver's own that can't be read or
  written. A value of a form that isn't valid is told at its field.

The notices of an arrow's own window are kept by `arrow_windows/telling.rs`. They have a limit, are never repeated while
one waits, and end with their window.

A `StartRequest` names its host. A start takes one `PinnedApi` for that host and uses it to the end, so a switch in
between can't send one host's secrets to another. A request made for another host answers `HostChanged`.

A run, an update or a switch of Quiver's own row also carries its release, which `OwnRelease` finds. The file is the
one for the platform of the host (`Host::platform_of`), which isn't always this computer's.

### The page of an arrow

`views/arrow_page` draws the page `/arrow/<namespace>` in the main window. `ShownArrow` reads the arrow, and
`arrow_details/page` decides what stands on it. The arrow's interface is never on this page: it has a window of its own.

| Part | What it has |
| --- | --- |
| `hero/` | The large card: the address, the name, the description or what went wrong, the buttons or what is under way, the menu and the steps of a start |
| `meta_row.rs` | The tags, the app an extension is for, Settings and Inspect |
| `extensions/` | The extensions of an app: a field that searches them, a tab for each kind, and cards |
| `overview/` | The README, and what the arrow needs while it isn't installed |
| `side_card/` | The version, the build, the maintainers, the network, the requirements, the systems and the links |
| `settings_dialog/` | General, Variables, Version, Extensions and Dependencies, each only when there is something in it |
| `inspect_dialog/` | The steps of each method for a platform, and the manifest |

- The side card stands beside the overview, and under it when the page is 760 px wide or less. An overview with neither
  a README nor requirements is left out.
- What an arrow requires stands once: large under the README until the arrow is installed, in the side card after that.
- The extensions of an installed app stand above the overview. Those of an app that isn't installed stand under it, and
  show no card until something is typed.
- An installed app without extensions has no such section, unless something is typed or a kind is chosen, or while the
  library isn't read yet.
- An app that takes more than one kind of extension shows a tab for each, also when it has none. At most three cards
  stand there; with more, a link under them says how many there are and opens the search in the app.
- Settings and Inspect close when the arrow is gone. The page then says that it couldn't be loaded.
- Settings also close when the arrow leaves the library, although Core still shows a preview of it, and when no section is
  left. What was typed goes, and nothing is saved for it any more. A question about removing an arrow ends when that arrow
  leaves the library, wherever it was asked. An arrow that Core says is installed hasn't left, also when its row
  is gone.
- The detail is read again when the arrow leaves the library, here or elsewhere.

### The window of a started arrow

`views/starting` tells `ArrowWindowsState` (`AppModel.hosting`) of every start and of its answer.
`arrow_windows/hosting.rs` asks it what to do whenever the arrows, the connection or the host change, and carries that
out through `OwnWindows`.
An arrow is known by its host and its namespace with the version.

- A window opens once Core says that the arrow's interface answers, and only for a start or a restart made here. An
  arrow without an interface gets no window.
- "Open" on a card and "Open in its own window" in its menu call `AppModel::open_own_window`. It brings the arrow's
  window forward, or opens one for an arrow that was started elsewhere. When no interface answers any more, it shows the
  arrow's page.
- A restart keeps an open window. Its page loads again when the new run answers. If the new run ends before that, the
  window closes.
- Closing the window stops the arrow, also one that is still starting. When it has stopped already, or while Core can't
  be reached, the window only closes.
- When the arrow stops, for whatever reason, its window closes. So do all of them when Quiver shows another host, and
  no arrow of the host before is stopped.
- A window that can't be opened, or whose page can't be made, is told in the system's alert. The arrow goes on.

### Saved settings

Ordinary values and answers are in `arrow-settings.json`. A sensitive value is only in the system's keychain, and the
file says that there is one. A value the keychain refuses is kept in memory for the next run.

Every field of that file has to be there when it is read. A field added after the release needs a default for the files
that are already on people's machines: `quiver-state/tests/fixtures/arrow-settings.json` has their form and never
changes.

The file has a backup and the same writer as `library.json`. When Quiver starts, a file or a host's entry that can't be
read is set aside in the same way, and its last readable form takes its place. Without one the host starts with nothing
saved. What can't be set aside is never written over, and a file that can't be opened stays where it is. An entry that
was set aside is no host. An error about this file never quotes it, because errors go to the log and the file has the
values of variables.

A toast says once that the saved settings couldn't be read, also when the file is gone and its backup is damaged. The
library tells it in the same way (`model/toasts/unreadable.rs`). These two are pinned: they stay until the person closes
them with their X, the second one after the first.

Toasts are shown one at a time (`model/toasts`). A `ToastLifetime` is `Auto`, which ends after 2.6 seconds or when
another toast is shown, or `Pinned`. Its time runs only while the main window is the active one. An `Auto` one covers
a pinned one, which is there again afterwards. A file that a page couldn't save is told in an `Auto` toast too, one
after the other, and one that was cut short is told again (`model/toasts/unsaved_files.rs`). When the X had the
keyboard and goes, `ToastKeyboard` gives the keyboard back to where it was.

The clean-up never deletes a secret that a kept copy names, so its account waits on the list until the copy is gone. The
file, its backup and the kept copies are for the person's own account only.

The file also has the library as Desktop last read it, and under `switches` every switch that was asked for and isn't
over. `begin_switch` writes the note before the request goes out, and no request goes out when it can't be written. When
quiver.core answers with another name than the one that was expected, also in a refusal, the note gets that name.

A switch gives an arrow a new row: the new one comes, then the old one goes, then the new one runs its update. The values
move when the old row goes, and they stay with the new one whether the update succeeds or not.

- **Seen live**: the `removed` message of the old row, with a note and the new row in the library.
- **After a restart or another absence**: a complete read of the library without the old row and with the new one.
- **Refused**: the old row is still in a complete read, so the note is dropped and nothing moved.
- **Without an answer**: the note stays while the old row does. Once a complete read still has the old row, the note replaces
  nothing any more, like one from before a restart.

The values and secrets that move replace those the new version had, when the switch was asked for since Quiver started.
An older note replaces nothing: when the new version has values, the old ones are held.

What nobody noted, such as a switch by another client, is known by the library alone. A complete read says what happened
to an arrow that was in it and is missing now:

- One version of the arrow is newly missing and one is new, with nothing saved: it was switched, and its values move.
- The new version was seen installing: it was installed, so it gets nothing, and the values of the missing one stay under
  `held`.
- Another version of the arrow is still there: its values stay, because it isn't sure what happened. The file lists the
  version under `held`. A held version isn't newly missing at the next read, so it neither stops the switch of another
  version nor gives its values to one that is added later. When it is read again, it is no longer held.
- Known limit: after two switches in one absence, from A to B to C, where C still has held values, A's values are held
  and C keeps its own. Nothing is replaced.
- No version is left in the library: the arrow was removed, and the values, answers and secrets of all its versions are
  deleted, held ones too.

A `removed` message deletes at once when no other version came and no switch is noted. Values of an arrow that was never in the library stay, because they can be filled
in before it is added.

So they stay as well when Quiver takes back an arrow that it had just added for a start that was refused.
`Starts::take_back` names it to `SavedSettings` before it asks Core (`keep_when_taken_back`), and the next message or
complete read without the arrow uses that up. When Core refuses, the name is taken off again. It is kept in memory only.

Every sensitive value is written to a new account, with a name that is never used again, and the file says which account
belongs to which arrow. So a switch or a removal only changes the file, at once, and never waits for the keychain:

1. The account goes on the file's list of secrets to delete, and the value is kept in memory.
2. The value is written to the keychain, without holding a lock.
3. The file names the account for the arrow that has the value by then, and takes it off the list. The account it
   replaces goes on the list.

A value that was switched to another version meanwhile goes with it. One that was cleared, removed or replaced meanwhile
stays on the list, and saving it answers `Overtaken`. So does one that was being written when Quiver closed. When the
keychain refuses a value, the value stays in memory until a run that carried it was accepted, and the old one goes.

While a new value isn't in the keychain, the file has its variable under `not_saved`, never the value. When Quiver
closes before the keychain has it, the field says at the next start that the value wasn't saved. An older value stays
until then, and saving or clearing the field takes the mark off.

Several values are saved one after the other by one `Saving`. It remembers how often the arrow had left when it began:
removed, switched to another version, or missing from the library because another client removed it. Once the arrow has
left again, every value that is still to be saved answers `ArrowGone`, so nothing is written for an arrow whose settings
were deleted. The system's alert names the values that weren't saved.

Marks and answers aren't values. A version that has only these is one with nothing saved: a switch from it replaces
nothing, and values can move to it. The other version gets its marks, but only for variables that it has no value of,
and its answers, but only for methods that it has no answer for. When values replace those of a version, its own marks
and answers stay in the same way.

A value can become sensitive with a new version of the arrow. The next run moves it to the keychain, in a task of its
own. It stays in the file until the keychain has it, so it isn't lost when the keychain refuses it.

The clean-up deletes the accounts on the list after every change and at every connect, one after the other in the
background. It skips an account that is being written or deleted. One that fails waits for the next time and stops no
other. One that isn't answered for 60 seconds is left behind, and the next one follows.

Removing a connection deletes its values, answers and secrets, also those in memory:

1. The file notes `being_removed` for the host. If that fails, the connection stays and the removal is shown as failed.
2. The connection is removed. If that fails, the note is taken off.
3. The file keeps only the secrets to delete, without the note and without waiting for the keychain.

When Quiver closes in between, the next connect finds the note. A host that is still in the list keeps everything and
loses the note. The removal of a host that isn't in the list is finished. A removal that is still under way is left
alone. A host without the note that is missing from the list keeps everything, because a damaged list reads as an empty
one.

A secret that can't be deleted is tried again at every connect, for all hosts in the file, although its host is gone
from the list. From the moment a host is removed nothing is saved for it.

The system can show a question for the keychain and keep it open for minutes. Only what needs that very secret waits:

- A run reads only the secrets of its own arrow. Each is asked for once, however many runs wait for it.
- Stop and Uninstall wait at most 3 seconds, and are then sent without the secrets that didn't come. A restart stops the
  arrow in the same way, and starts it when the secrets are there. When the keychain refuses at once, a restart says so
  and stops nothing.
- A run waits at most 60 seconds, says that the keychain didn't answer, and is never sent later. `KeychainLimits` has
  both times.
- A restart that stopped slowly still has 3 seconds to read a secret that came meanwhile. A Stop, an Uninstall or a
  removal from the library during the restart cancels its start. Another method doesn't, unless the start is waiting
  for a secret.
- Another click on the same arrow replaces a run that waits for a secret, which then answers `Replaced`. A stop is never
  replaced. `Tries` hears of every click before it answers `UnderWay`, so a run gives up only while the last click is
  another one, and a Start after a Start and a Stop is never lost.
- A Start that was sent before a Stop isn't the one clicked after it: that one is sent too, and only its failure is
  kept.
- A run reads the file again after the keychain answered. When its accounts changed meanwhile, it asks for the new ones.

Locks are taken in this order, and none is held while one before it is taken: `seen` of a host's messages, `writing`,
and last the ones inside a store, the file, the keychain, the counted departures, or the list of secrets being read.
None is held while the keychain is asked. `writing` is held while the file is written, so the window's thread never
takes it. A `SettingsStore` gives what it has while it writes. `seen` is held until a message was followed, so a removal never overtakes the switch before it.

### Connections and the library

- Connecting to another host makes it the active one first, then tells who is active, then how it went. `Host` follows
  the second message, so it never names a host that is no longer active, even when the new one doesn't answer.
- The connection manager doesn't hold its lock while it dials: a reader would wait behind the switch. One switch runs at
  a time, and one that fails to prepare changes nothing.
- A connection is watched while it is active (`manager/status/`), and `Backend::problem` says why it is lost.
- The streams are open before the status says ready, because quiver.core doesn't repeat what it sent before.
- `CatalogStatus::Ready` means that the whole library was read from the active host. A live message only changes rows:
  after a failed read the status stays `Error` until a read succeeds.
- A live message has no version, so the library is read again for it. An arrow that the read doesn't list isn't asked
  for twice.
- State for an arrow that isn't in the library yet is kept until its row arrives, for 256 arrows at most.
- The demo doesn't start the local connection. One that fails would clear the rows the demo filled in.

### Socket tests in quiver-core-client

Tests that open a socket take `SOCKET_TESTS` and run one at a time, because the deadlines they use are real and short.
A test that waits for a stream to end has a time limit only so that a mistake fails and doesn't hang the run.

### The Core of this computer

- Its home is `QUIVER_HOME`, else `~/.quiver`, on Windows `C:\Users\<name>\Documents\.quiver`. Quiver follows Core's own
  rule to the letter, because the Core that installed itself lies in `self/` below it.
- Its address never depends on when it is asked for: the socket `~/.quiver/quiver.sock`, wherever
  `QUIVER_HOME` points, or the pipe `quiver`. An address made anew at
  every connection would start a Core each time and leave the last one running.
- A debug build has a Core of its own. Its home is `.quiver` in the checkout, also for finding an installed Core. The
  path of a socket may have about 104 bytes, which a checkout can exceed, so the socket lies in the folder for temporary
  files, under a hash of the checkout's path. The pipe has the same hash in its name.

### Open files

Every request to quiver.core is a file of this process, and macOS starts an app with a limit of 256. When it is reached,
Core looks as if it were down. So Quiver raises the limit first of all, as far as the system allows. On macOS that is
`kern.maxfilesperproc`, although the hard limit says there is none. What it did is logged once there is a log.

### Requests to quiver.core

- `TransportCoreApi` answers with a 502 when quiver.core can't be reached and with a 504 when it doesn't answer within
  `ANSWER_LIMIT`. Only these two are tried again. A 502 or 504 that a server sent is an answer like any other, whatever
  its headers say.
- `Host` isn't passed on, because it names `quiver://localhost`, the address every request is built with, and not the
  remote host.

### Quiver's own row

Nothing in the manifest of Quiver Desktop can name the file to install, so its URL and checksum are found when Install,
Update or another channel or version is chosen. A release without a checksum is refused: quiver.core checks it, and would fail after the app was
already closed.

## Arrow apps

Arrow apps render in a wry child webview (`quiver-app/src/services/arrow_windows/embedded`). The webview lies in a
window of its own (`quiver-app/src/arrow_windows`). See `docs/arrow-apps.md` and `docs/decision-log.md`.

| Part of `quiver-app/src` | What it does |
| --- | --- |
| `arrow_windows/` | `OwnWindows`: one window for each arrow, its header, what closing it does, and what a failed page does |
| `services/arrow_windows/` | The supervisor of the pages: one `Window` record and one pump for each |
| `services/arrow_windows/embedded/` | Makes the pages. `launch.rs` and `pages.rs` meet through `PageJob` on the page thread |
| `embedded/page/` | One page. `gate.rs` decides what a page may load, say and ask for, `downloads/` what it saves |
| `embedded/files_thread.rs` | The one thread on which the files of downloads are touched, `page/downloads/download_desk.rs` posts to it |
| `embedded/native/` | One file or folder for each system, all with the same functions |

The layers go one way: `services`, then `window`, then `menu`, then `arrow_windows`. `services` knows no window and no
menu: a page asks through a channel, and a native menu is given its light or dark by the caller.

`quiver-platform` holds what touches AppKit, X11 or Win32 and has no GPUI (`macos/`, `linux/`, `windows/`). `quiver-app`
touches a system directly in five places, because each needs a type of wry, muda or GTK:

- `embedded/native/windows/`: WebView2, for the shortcuts, for a page that closes itself, to hear a page's
  messages, to answer its dialogs, and to free the text those calls return (`take_pwstr`).
- `embedded/native/linux/`: GTK, gdkx11 and WebKitGTK.
- `services/native_menu/`: the system's menu, through muda or GTK.
- `services/motion/gtk_motion.rs`: whether GTK animates (`gtk-enable-animations`), read and followed on its thread.
- `services/native_alert/`: the system's question before something is lost, and its notice that a press was refused or a
  page's file wasn't saved, as a sheet, a GTK dialog or a task dialog.

## One Quiver for each data folder

`main.rs` claims the data folder before anything opens a file in it. `quiver-app/src/instance/` holds the lock
(`quiver-platform::instance`) and hangs a doorbell. A second start rings it, the first window comes forward, and the
second one ends. Whatever touches the data folder at a start comes after the claim, a log file too.

## Windows

`quiver-app/src/window/` opens every window and looks after it. `quiver-platform::placement` holds the arithmetic.

| Part | What it does |
| --- | --- |
| `open.rs`, `window_plan.rs` | One way to open a window, for the main one and for an arrow's |
| `main_window.rs` | What only the main window has: the shell, the end of Quiver |
| `backing.rs` | See-through on macOS and Windows, opaque on Linux |
| `blur.rs` | macOS: the blur view, in the app's light or dark |
| `placing/` | Size, place, screen and maximized, under `quiver-window` and `quiver-window:<namespace>` |
| `placing/screen_spaces.rs` | What the system leaves of a screen, from `placement::space_of`, which each system has once |
| `closing/` | One way to close a window, by the person or by Quiver, and one way out of Quiver |
| `window_care.rs` | What a window needs while it is open: its place and its blur. Tells the watch of Core at every report of its bounds or its focus |
| `window_buttons.rs` | macOS: the traffic lights in the middle of a header, 44 px or 46 px high, and none in full screen |
| `grip/` | Moving the window by the empty places of the sidebar once the pressed pointer travels, and the double click |
| `presenting.rs` | Windows: the switch that turns composition off. It is off |

Light or dark is the person's choice, or the system's while Quiver runs: `shell/window_look.rs` follows both, and
`window_care.rs` gives the blur the new tone. A window's root paints nothing. What shows behind the content is the
theme's to paint. A new window that would lie exactly on another opens 24 px further down and to the right.

Closing the main window or quitting closes the arrows' windows first, sends no Stop, and ends the Core that Quiver
started. A Core that Quiver only found is left alone, and so is one that installs another Quiver, which the next Quiver takes over and ends. The first Ctrl+C or termination signal quits that way. A second
one ends the process at once, for a quit that hangs. A terminal that hangs up is never a second one.

## E2E

Feature `e2e-bridge` (never in release artifacts) serves a JSON-RPC bridge; `quiver_mcp` exposes it as an MCP
server. See `docs/e2e.md`.
