use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;

use crate::spinners::sprite::Sprite;

const SOURCES: &[&str] = &[
    include_str!("../../assets/spinners/bar-chart.svg"),
    include_str!("../../assets/spinners/bounce.svg"),
    include_str!("../../assets/spinners/busy.svg"),
    include_str!("../../assets/spinners/classic-loading.svg"),
    include_str!("../../assets/spinners/comet.svg"),
    include_str!("../../assets/spinners/dot-dot-dot.svg"),
    include_str!("../../assets/spinners/flash.svg"),
    include_str!("../../assets/spinners/framer-loading.svg"),
    include_str!("../../assets/spinners/galaxy.svg"),
    include_str!("../../assets/spinners/gradient.svg"),
    include_str!("../../assets/spinners/importing.svg"),
    include_str!("../../assets/spinners/infinite.svg"),
    include_str!("../../assets/spinners/initialising.svg"),
    include_str!("../../assets/spinners/loading.svg"),
    include_str!("../../assets/spinners/loading-gifs.svg"),
    include_str!("../../assets/spinners/loading-graph.svg"),
    include_str!("../../assets/spinners/newton.svg"),
    include_str!("../../assets/spinners/pacman.svg"),
    include_str!("../../assets/spinners/ripple.svg"),
    include_str!("../../assets/spinners/rocket.svg"),
    include_str!("../../assets/spinners/rolling-dice.svg"),
    include_str!("../../assets/spinners/saving.svg"),
    include_str!("../../assets/spinners/searching.svg"),
    include_str!("../../assets/spinners/sleepy.svg"),
    include_str!("../../assets/spinners/syncing.svg"),
    include_str!("../../assets/spinners/target.svg"),
    include_str!("../../assets/spinners/the-claw.svg"),
    include_str!("../../assets/spinners/the-great-wave.svg"),
    include_str!("../../assets/spinners/tiny-spinner.svg"),
    include_str!("../../assets/spinners/tumbleweed.svg"),
    include_str!("../../assets/spinners/unboxing.svg"),
];

pub(crate) fn pick() -> Option<Sprite> {
    let roll = RandomState::new().hash_one(SOURCES.as_ptr());
    let index = usize::try_from(roll % SOURCES.len() as u64).ok()?;
    Sprite::parse(SOURCES.get(index)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spinners::spinner_clock::STEP;

    #[test]
    fn every_sprite_parses_and_steps_with_the_clock() {
        for (index, source) in SOURCES.iter().enumerate() {
            let sprite = Sprite::parse(source).unwrap();
            assert_eq!(sprite.step, STEP, "sprite {index}");
        }
    }

    #[test]
    fn a_pick_is_one_of_the_sprites() {
        assert!(pick().is_some());
    }
}
