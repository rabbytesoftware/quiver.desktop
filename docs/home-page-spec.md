# Discover

Discover (`/`) is the first page of Quiver. `quiver-state::home` decides what it shows, and the view draws it. The
interactive board of the Atlantis canvas is the reference: where it differs from this page, the board is right.

## Heading

The title is Discover. The line above it says where the person is and how much is installed:

| Remote control | Line |
| --- | --- |
| On | `On <host> · N arrows installed` |
| Off | `N arrows installed` |

N counts every installed arrow of the library, extensions included. One whose first install is still running doesn't
count yet. Quiver's own two arrows don't count while the developer setting hides them. `HomeEyebrow` writes the line.

## Featured arrow

The first arrow of quiver.core's first shelf that has one. It stays the same when a category is chosen.

## Shelves

They stand in this order, and a shelf with nothing in it is left out.

| Shelf | What is in it | Order | Columns | Count | Link |
| --- | --- | --- | --- | --- | --- |
| Continue | The 3 arrows used last | Last used first | 3 | None | None |
| Popular | The first 6 of the chosen category | As quiver.core sent them | 3 | `N loaded` | `View all` |
| Your library | The first 8 apps | By name | 4 | `N arrows` | `View all N arrows`, or `View all` for one |
| Collections | Every followed collection | By name | 4 | `N followed` | `View all` |

- Popular keeps the arrows the person already has. They count, and their cards show the state and the version of their
  row in the library.
- Popular offers at most 8 categories, from the tags of its arrows, in the order they first appear. `N loaded` counts
  the chosen category. The Popular page (`/recommended`) has the same rules and shows every arrow.
- Your library shows apps only. Its count has the extensions too.
- An arrow that was never used isn't in Continue.

## While it loads

- Placeholders stand in for Popular while quiver.core fills an empty snapshot for the first time.
- The page is empty only when nothing is left to load and no shelf has anything. Until each list has answered or failed,
  it isn't called empty, so the empty page never flashes before the lists arrive.

## Drawing

- A shelf gets its width outright. GPUI leaves a column's children at the width of their content, so a shelf with one
  card would shrink and pull its link against its title.
- Continue always has three equal columns, however many arrows it has.
- A collection's card says only how many arrows it has. The list from quiver.core doesn't name its members, so how many
  of them are in the library isn't known here.
