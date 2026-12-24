# Zen Browser

Copyright (c) the Zen Browser authors (https://github.com/zen-browser/desktop)

Licensed under the Mozilla Public License, Version 2.0. Full license text: [`LICENSE`](LICENSE).

Ported from release 1.24.3b: the theme colour maths and the texture images. This folder is taken from
Crowbar's `gradient` crate, which made that port, and stays under the Mozilla Public License.

Changed from Crowbar's crate:

- `Backing::Untinted`, the glass of Windows, which the system does not tint. `backdrop/veil.rs` is new: the veil painted
  under the gradient on that glass, and the grounds a theme's ink is solved over. `backdrop/conditions.rs`, `fill.rs`,
  `fill/paint.rs` and `tint/painted.rs` read it.
- `mean` in `rgb/mixing.rs` is taken out of `tint/painted.rs`, for `quiver-theme`'s edge colour.
- What no other part of Quiver calls is not public, and `mix_linear` in `rgb/mixing.rs` is Crowbar's `mix_linear_exact`: the
  wrapper of that name had no caller.
- It is a module of `quiver-theme`, not a crate: `lib.rs` is `mod.rs`, `gradient.rs` is `fill.rs`, `preset.rs` is
  `presets.rs`, with their folders, and the images are in `texture/images/`.
- The comments are removed, and the code is formatted by Quiver's `rustfmt.toml`.
