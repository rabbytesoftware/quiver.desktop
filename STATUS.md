WORKING the whole set on the joined Desktop 0abd75f0
2026-12-24T23:02:06Z

## `BadWindow` on claude/atlantis-join b810579e: gone
A throwaway merge of b810579e with 13b77cbe, the joined Core 01d459cd, four boxes at once. Every scenario of `arrow_apps` and `arrow_window` 25 times: **200 of 200 passed**. Quiver never ended by itself, and no log holds an X error, not even one that was survived.

| Scenario | Passed |
|---|---|
| `arrow_apps::a_late_app_gets_its_window…` | 25 of 25 |
| `arrow_apps::every_app_that_is_started…` | 25 of 25 |
| `arrow_apps::stop_on_the_page…` | 25 of 25 |
| `arrow_apps::chat::…` | 25 of 25 |
| `arrow_apps::ended::…` | 25 of 25 |
| `arrow_window::closing_the_window…` | 25 of 25 |
| `arrow_window::nothing_is_left…` | 25 of 25 |
| `arrow_window::the_window_leads_to_the_details…` | 25 of 25 |

Two of them go home by `sidebar.tab.home`, which is `sidebar.mode.discover` there; for this run I used the new id. On my own branch, without the joined windows, one of these still ends with `BadWindow` in about every second whole run.

Twice in the 25 rounds the app logged `window not found` from GPUI. Nothing followed from it.

Next: the whole set on 0abd75f0 with Core f3c684fc.
