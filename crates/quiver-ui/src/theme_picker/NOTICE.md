# Zen Browser

Copyright (c) the Zen Browser authors (https://github.com/zen-browser/desktop)

Licensed under the Mozilla Public License, Version 2.0. Full license text: [`LICENSE`](LICENSE).

Ported from release 1.24.3b: the theme editor. This folder is taken from Crowbar's `themepicker` crate, which
made that port, and stays under the Mozilla Public License.

Changed from Crowbar's crate:

- `PickerMemory` is removed. The picker is given a look and reports what the person makes of it.
- `picker_words.rs` is new: the caller hands over the words, in place of Crowbar's own texts and translations.
- The controls stand on the page without the card Crowbar draws around them, in Quiver's colours, radii and focus ring.
- It is a module of `quiver-ui`, not a crate, in one folder a control: `dot_field` is `theme_field`, `opacity_wave` is
  `strength_slider`, `swatches` is `swatch_page` and `texture_knob` is `texture_dial`. `theme_picker.rs` is `picker.rs`.
- The comments are removed, and the code is formatted by Quiver's `rustfmt.toml`.
