WORKING fault found: a parent takes an extension along without a word
2026-12-25T02:59:45Z

Core de393190 (claude/atlantis-ext-lifecycle), Desktop 9184c683 with the two ids of ccbb6712.

## 1. Fault: a parent takes an extension out of the library without a word
A parent and its extension are installed, then both uninstalled, then the parent is removed from the library. The question says only "Remove E2E Parent? Its files and saved settings will be deleted.", and a Yes takes E2E Plain Theme out of the library as well. The words for it exist: "{extensions} will be removed with it."

Two halves that don't fit:
- Desktop, `quiver-state/src/extensions/removal.rs:21` (`goes_with`), looks for rows whose `parent` is the arrow.
- Core sends `parent` only while the extension is installed (http-api.md, `GET /arrow`), but keeps the link until the row leaves the library (`graph/links.go`, usecases.md 2.4), and `DELETE /arrow` goes by the link.

So after the uninstall Desktop can't know what will go. Either Core sends `parent` as long as the link is there, or Desktop names every extension of that arrow that Core would take. Red: `parent_removed_from_library::an_installed_parent_leaves_only_after…`. The first half of it holds: as long as both are installed Remove isn't offered, and Core refuses it with `arrow_installed`.

**An extension that was never installed stays**, when its parent leaves, and the question rightly doesn't name it. In the sidebar both cases look the same beforehand: the extension stands under its parent. http-api.md says "The rows of its extensions go with it" without this difference. Green: `parent_removed_from_library::a_parent_leaves_the_library_alone…`.

## 2. An extension in the library
- **Sidebar, search, its page: as you describe it.** It stands under its parent with nothing in between, the search finds it, a click opens its own page, and both the badge and the way back lead to the parent. Green: `extension_in_library::an_extension_stands_under_its_parent…`.
- **The Library page doesn't show it.** `quiver-state/src/library/library_model.rs:22` leaves every extension out, and a unit test there expects that. The docs don't say it. Red: `extension_in_library::an_installed_extension_stands_in_the_list…`. If only the sidebar is meant, say so, and the scenario asks that the page doesn't list it.
- **The Library page has no search field**, only the chips All, Running and Updates. I used the one in the sidebar.
