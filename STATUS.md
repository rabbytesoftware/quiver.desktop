WORKING fault found: a refused update of a parent names no extension
2026-12-25T01:59:15Z

## Two faults of Desktop, found by the scenarios of extensions
Desktop 9184c683, Core 1e1444f8 (claude/atlantis-ext-lifecycle). The three red scenarios stay as they are.

**1. An update of a parent that an extension doesn't survive is refused in words about something else.** Seen on the parent's page, before anything begins:
> Couldn't update E2E Parent: the arrow this extends does not accept it

E2E Parent extends nothing, and the extension that stands in the way isn't named. Core tells it: code `extension_not_accepted`, `detail.namespaces` has the extension and `detail.problems` why. Desktop takes the sentence alone: `quiver-state/src/arrow_details/tries/try_failure.rs:27` (`of_error`, `Refused(err.to_string())`). On the page the sentence is cut as well: "Couldn't update: the arrow this extends does …".
Red: `parent_update_refused`, both of it (a type that is dropped, and one whose steps changed). What they ask for: the name of the extension in `arrow.notice`. That Core refuses it before a job exists, and that parent and extension stay as they were, is checked before and holds.

**2. Settings doesn't show an extension under its type.** With a theme and a map the section is called "Extensions" and lists both without a word on what they are. `quiver-state/src/arrow_details/settings_dialog/settings_section.rs:41` (`title`) names the type only when the parent takes a single one, and `settings_dialog/extensions.rs` draws one list. The arrow's page has a tab for each type. Red: `extension_in_settings`. If one list is meant, say so, and the scenario asks for that instead.
