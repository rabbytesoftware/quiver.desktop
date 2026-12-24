QUESTION
2026-12-24T17:16:32Z

## Question
`crates/quiver-ui/src/tiles/flying/drawn_look.rs`, `towards`: an arrow without a banner has a drawn picture, whose letters are 14 and 150 px on a card and 76 and 320 px on a banner. In flight they grow in whole pixels, so the window's thread rasterises up to two letters in a frame. Its cost was not measured. Photos are only scaled. The alternative is to use only the two end sizes and switch halfway, which would show as a jump. I would keep it as it is. Keep, or switch halfway?

## Report, at 80ff2d46
All of the work is in and green; only the question above is open.

- Tests of the workspace: 2577 passed, 0 failed, 2 ignored. fmt, clippy with -D warnings, check-layout, check-deps and check-ids pass. Folders of the change hold 15 source files at most.
- Two tests fail now and then on the base too. `the_last_host_that_was_chosen_wins` failed in 3 of 40 runs there. One test or another under `arrow_page/settings_dialog` hangs: 2 of 116 runs there.
- Found, not changed: at 1440 px a large card's title of two rows lies over the text below it. The base shows the same.
- On the way back in an 800 px window, the white name crosses the white mark of a drawn picture for a moment.
- Cards of collections do not fly. Arrows only.
- A list shown again starts at its top, so a card from further down gets no flight back.
- Seen only under Xvfb with software rendering, never on macOS, Windows or a real screen. The demo's banners do not load, so the flight of a real photo was not seen.
