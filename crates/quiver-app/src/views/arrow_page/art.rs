use quiver_state::arrow_details::page::Hero;
use quiver_state::domain::ArrowDetail;
use quiver_state::tile::{build_tile, TileInput};
use quiver_ui::TileArt;

use crate::views::tiles;

pub(super) fn art_of(
    hero: &Hero,
    detail: &ArrowDetail,
) -> TileArt {
    let input = TileInput {
        banner: hero.banner.clone(),
        icon: hero.icon.clone(),
        ..TileInput::arrow(&detail.namespace, &hero.name)
    };
    tiles::art(&build_tile(&input))
}
