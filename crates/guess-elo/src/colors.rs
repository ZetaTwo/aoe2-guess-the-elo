//! The player colours, in the lobby slots and the world players. The rest of the rec refers to
//! players by number, not colour.

use crate::names::world_player_base;
use aoe2rec::Savegame;
use aoe2rec_edit::Rng;
use serde::Deserialize;

/// A random permutation of the 8 colours that keeps none in place. Only these 8: the game crashes
/// on recs with colours 8 and 9, and 14 and 15.
fn permutation(rng: &mut Rng) -> [u8; 8] {
    loop {
        let mut colors = [0, 1, 2, 3, 4, 5, 6, 7];
        for last in (1..colors.len()).rev() {
            colors.swap(last, rng.below(last + 1));
        }
        if colors.iter().zip(0u8..).all(|(&new, old)| new != old) {
            return colors;
        }
    }
}

/// The colours the players get.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Colors {
    /// The colours they played with.
    #[default]
    Original,
    /// Another colour for every player, at random. Players with different colours keep
    /// different colours.
    Shuffled,
    /// By player number: player 1 blue, player 2 red and so on.
    Ordered,
}

/// Sets the colours in every chapter: in the lobby slots (`lobby`) and the world players
/// (`world`), which agree in the game's own recs.
pub(crate) fn set(save: &mut Savegame, colors: Colors, seed: u64, lobby: bool, world: bool) {
    let shuffled = permutation(&mut Rng::new(seed));
    let new_color = |number: u32, old: u32| match colors {
        Colors::Original => old,
        Colors::Shuffled => shuffled
            .get(old as usize)
            .map_or(old, |&new| u32::from(new)),
        Colors::Ordered => number.saturating_sub(1),
    };
    for chapter in &mut save.chapters {
        let options = &mut chapter.header.file_header.game_options_read.game_options;
        let count = (options.num_players_excluding_gaia as usize).min(options.player_info.len());
        let players = &mut chapter.header.world.base_world.players;
        for info in &mut options.player_info[..count] {
            let number = info.world_player_array_index_including_gaia;
            let color = new_color(number, info.scenario_player_index);
            if world {
                if let Some(base) = players
                    .get_mut(number as usize)
                    .and_then(|p| world_player_base(&mut p.val))
                {
                    // The lobby's colour, as the two agree.
                    base.color_table_id = u8::try_from(color).unwrap_or(base.color_table_id);
                }
            }
            if lobby {
                info.scenario_player_index = color;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_permutes_the_colors_and_keeps_none_in_place() {
        for seed in 0..1000 {
            let colors = permutation(&mut Rng::new(seed));
            let mut sorted = colors;
            sorted.sort_unstable();
            assert_eq!(sorted, [0, 1, 2, 3, 4, 5, 6, 7], "seed {seed}");
            assert!(
                (0u8..).zip(colors).all(|(old, new)| old != new),
                "seed {seed}"
            );
        }
    }
}
