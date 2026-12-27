# Discover

Discover (`/`) is the first page of Quiver. `quiver-state::home` decides what it shows, and the view draws it. The
interactive board of the Atlantis canvas is the reference: where it differs from this page, the board is right.

## Heading

The title is Discover, and nothing stands beside it.

## Featured arrow

The first arrow of quiver.core's first shelf that has one. It stays the same when a category is chosen. The window takes
its colours from the picture this card shows.

- The card has the arrow's address with the version it acts on, its name and its description. Its banner stands beside
  the words, and above them in a narrow window.
- It has what the arrow offers first (Install, Reinstall, Update, Start or Stop), the next thing it offers as an icon
  (Add to Library, Start or Restart), and a round button that opens the arrow's page.
- While a job or a method of the arrow is under way, the card shows its progress and leaves out what can't be done
  meanwhile.

## Shelves

They stand in this order, and a shelf with nothing in it is left out.

| Shelf | What is in it | Order | Columns | Link |
| --- | --- | --- | --- | --- |
| Continue | The 3 arrows used last | Last used first | 3 | None |
| Popular | The first 6 of the chosen category | As quiver.core sent them | 3 | `View all` |
| Your library | The first 8 apps | By name | 4 | `View all N arrows`, or `View all` for one |
| Collections | Every followed collection | By name | 4 | `View all` |

- Popular keeps the arrows the person already has. Their cards show the state and the version of their
  row in the library.
- Popular offers at most 8 categories, from the tags of its arrows, in the order they first appear. The Popular
  page (`/recommended`) has the same rules and shows every arrow.
- Your library shows apps only. The number in its link has the extensions too.
- An arrow that was never used isn't in Continue.
- Quiver's own arrows are in Continue and in Your library only when Settings shows them.

## While it loads

- Placeholders stand in for Popular while quiver.core refreshes and no shelf has an arrow. A shelf that was never filled
  and isn't being filled is an empty one. The page still asks every 3 seconds until each shelf was filled once.
- When quiver.core can't be reached and nothing is known yet, the page says so and offers to try again.
- The page is empty only when nothing is left to load and no shelf has anything. Until each list has answered or failed,
  it isn't called empty, so the empty page never flashes before the lists arrive.

## Drawing

- A card is never narrower than 190 pixels, so a narrow window has fewer columns than the table says.
- Hovering draws the page again and builds nothing: the page keeps its model until a store or the category changes.
- A collection's card says only how many arrows it has. The list from quiver.core doesn't name its members, so how many
  of them are in the library isn't known here.
