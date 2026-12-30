# Writing a view

A view draws what `quiver-state` decided. It owns GPUI state (scroll, open menus, a text field) and nothing
else: decisions live in `quiver_state::<feature>` (add a tested function there if you need a new one), colours
come from `cx.quiver().palette`, components from `quiver_ui`, strings from the translator.

## Layout

```
views/<feature>/mod.rs        the view struct + `impl Render`, short
views/<feature>/parts/*.rs    one file per section/row/state (< 300 lines each)
views/starting/               every start of a method, and what its answer opens
views/consent/                the consent dialog
views/tiles/                  the arrow card: `tiles::Cards { screen, count, columns, has_heading }.grid(&app, card)`
                              for a list, `tiles::tile(..)` for one card, `tiles::icon_of(&card)` for its icon alone,
                              `tiles::opening(tile, card, place, &app, cx)` for what a press, the menu and the flight need on a
                              card built elsewhere
views/grid_page/              what list pages share: the page, the way back, chips, placeholders, a failed read
views/banner_controls.rs      the buttons that stand on a banner
views/measured_banner.rs      the colours of a banner, read off the window's thread
views/first_launch/           the card of the first launch and the library's place beside it
views/carried_arrow/          an arrow in the person's hand (`CarriedArrow` is the drag's type)
views/caption.rs              the small capitals over a group
views/hosted.rs               a namespace for people to read, with the icon of its host
views/row_note.rs             the second line of a row in the sidebar
```

Register the module in `views/mod.rs`, then add the route arm in `shell/outlet.rs` (`page_for`).

## The model

`crate::model::{app_model, AppModel, Route, navigate, open_modal, close_modal, handle}`.

```rust
let app: Entity<AppModel> = app_model(cx);          // or pass it into your view's `new`
let m = app.read(cx);
m.services      // Arc<AppServices>: arrows, status, connections, queries, api, backend, console, ...
m.t(KEY)        // translator: `quiver_state::i18n::en::<ns>::KEY`; plurals: m.translator.t_count(KEY, n)
m.route()       // &Route (Home, Recommended, Search{query}, Extensions{app, words}, Downloads, Library,
                //          Collections, Collection{id}, Arrow{namespace}, Remote, Settings{tab})
m.home          // Query<Home> (`GET /v0/home`, kept fresh by a feed)
m.remote_control, m.hosting (the arrow windows started here), m.show_self_components, m.shell (rail width/side), m.theme, m.console_open (dock, not a route)
```

## Reading state

Stores are `quiver_state::observable::Store<T>`. A page builds its model when a store changes or the person chooses
something, keeps it in an `Rc`, and draws from it. `render` never builds a model: every hover draws the page again.

```rust
follow_store(cx, services.arrows.store(), Self::refresh);   // crate::bridge: runs `refresh` on every change
observe_store(cx, services.host.store());                   // only draws again

fn refresh(&mut self, cx: &mut Context<Self>) {
    let (catalog, arrows) = self.app.read(cx).services.arrows.with_status();
    let model = LibraryModel::of(&arrows, catalog, show_self_components, self.filter);
    if *self.model != model {
        self.model = Rc::new(model);
        cx.notify();
    }
}
```

`QueryState<T> { data, error, loading }` (`Query::snapshot()`) is the shape of every server read: render
`loading && data.is_none()` as a skeleton, `error && data.is_none()` as an error state, never blank.

## Dispatching an action

Async work runs on the tokio runtime, the result comes back on the UI thread, inside your view:

```rust
spawn_action(cx, m.handle(), async move { mutations.stop(&ns, &vars).await },
    |this: &mut MyView, result, cx| { this.ended(result, cx); });
spawn_detached(m.handle(), async move { ... });       // outcome reaches views through the stores
```

Every start of a method goes through `starting::run(&app, namespace, kind, cx)`, with the namespace of the row and its
version. It asks for consent and tells what is missing or was refused in the system's alert. Never call `Mutations` for
that.

What a press can't do is given to `AppModel::refuse`, as a `RefusedPress` of quiver-state. It is told in the main
window, one at a time.

Build other mutations with `Mutations::new(m.services.api.clone(), m.services.queries.clone())`. Navigate with
`navigate(cx, Route::arrow(namespace))` or `app.update(cx, |m, cx| m.navigate(route, cx))`;
`m.replace(route, cx)` replaces the current entry (typing in search); `m.back(cx)` / `m.forward(cx)`.

## Modals

A modal is its own view that renders `quiver_ui::Dialog` / `Sheet` with `.open(true)` and closes itself:

```rust
let view = cx.new(|cx| RenameModal::new(app.clone(), id, cx));
open_modal(cx, "remote.rename", view.into());        // later: close_modal(cx, "remote.rename")
// inside the modal: Dialog::new("remote.rename").open(true).on_dismiss(|_, cx| close_modal(cx, "remote.rename"))
```

The shell draws the stack in opening order (last on top). Opening an id twice replaces it. What is about an arrow or a host opens with
`AppModel::open_modal_of_this_host`: it closes by itself when another host is shown.

## E2E ids

Every interactive element and every screen reports a stable id with `quiver_ui::inspect::probe(id, Kind,
label, enabled, state)`, added as the LAST child of the element it describes (the parent must be `relative`).
Convention `<screen>.<element>[.<key>]`, lower-case, dashes: `sidebar.search`, `sidebar.mode.library`,
`sidebar.row.<namespace>`, `home.library.tile.<namespace>`, `tile.<namespace>.start`, `home.popular.browse-all`.
The ids of the list pages are in `docs/e2e.md`.
Screens: `views::screen_probe("home")` as the last child of the page root (id `screen.home`). `state` carries
`"selected"`, `"checked"`, `"value=..."`. Ids are part of the contract with the e2e driver: never rename one
without telling it. The shell calls `inspect::begin_frame()` once per root render; views do not.
`quiver_ui` components that take ids: `Tile::probe`, `SearchInput::probes`, `SectionHeader::link`;
for `Button`/`Switch`/... add a `probe(..)` child yourself.
