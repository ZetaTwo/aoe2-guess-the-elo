//! Player names and profile ids, in the lobby slots and the world players.

use crate::ProfileIds;
use aoe2rec::world::player::{Player, WorldPlayerBase};
use aoe2rec::Savegame;
use aoe2rec_edit::Rng;
use serde::Deserialize;

/// The heroes of the game, one per line, from `tools/hero-names`.
const HEROES: &str = include_str!("heroes.txt");

/// The names the human players get.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Names {
    /// `Player N`, by player number.
    #[default]
    Numbers,
    /// A different random hero of the game for every player. The game and CaptureAge
    /// accept these names (tested with a 1v1).
    Heroes,
}

/// The names the players of a rec get, by player number.
pub(crate) struct Aliases {
    /// The names of players 1, 2 and so on; `Player N` for those after the last.
    heroes: Vec<&'static str>,
}

impl Aliases {
    /// Chooses the names for `save`. A hero that is the name of a player in it, human or
    /// computer, is not used.
    pub(crate) fn new(save: &Savegame, names: Names, seed: u64) -> Self {
        let heroes = match names {
            Names::Numbers => Vec::new(),
            Names::Heroes => {
                let mut taken = Vec::new();
                for info in save.chapters.iter().flat_map(|c| c.header.players()) {
                    taken.push(info.human_unsanitized_player_name.text().to_lowercase());
                    taken.push(info.ai_player_name.text().to_lowercase());
                }
                random_heroes(&taken, &mut Rng::new(seed))
            }
        };
        Self { heroes }
    }

    pub(crate) fn name(&self, number: u32) -> String {
        (number as usize)
            .checked_sub(1)
            .and_then(|index| self.heroes.get(index))
            .map_or_else(|| player_name(number), |hero| (*hero).to_string())
    }
}

/// 8 different heroes, none of them in `taken` (lowercase).
fn random_heroes(taken: &[String], rng: &mut Rng) -> Vec<&'static str> {
    let mut heroes: Vec<&str> = HEROES
        .lines()
        .filter(|hero| !taken.contains(&hero.to_lowercase()))
        .collect();
    (0..8)
        .map(|_| heroes.swap_remove(rng.below(heroes.len())))
        .collect()
}

/// The name an anonymized player gets with [`Names::Numbers`].
pub fn player_name(number: u32) -> String {
    format!("Player {number}")
}

/// Each human player's names (unsanitized and sanitized) with their replacement, longest
/// name first so that a name containing another is replaced whole.
pub(crate) fn replacements(save: &Savegame, aliases: &Aliases) -> Vec<(String, String)> {
    let mut replacements: Vec<(String, String)> = Vec::new();
    for chapter in &save.chapters {
        for info in chapter.header.players() {
            if info.humanity != 2 {
                continue;
            }
            let replacement = aliases.name(info.world_player_array_index_including_gaia);
            let names = std::iter::once(&info.human_unsanitized_player_name)
                .chain(info.human_sanitized_player_name.as_ref());
            for name in names {
                let name = name.text().into_owned();
                if !name.is_empty() && !replacements.iter().any(|(n, _)| *n == name) {
                    replacements.push((name, replacement.clone()));
                }
            }
        }
    }
    replacements.sort_by_key(|(name, _)| std::cmp::Reverse(name.len()));
    replacements
}

pub(crate) fn world_player_base(player: &mut Player) -> Option<&mut WorldPlayerBase> {
    if let Some(p) = player.human_or_coop_player.as_deref_mut() {
        return Some(&mut p.world_player_human_or_coop.base);
    }
    if let Some(p) = player.computer_player.as_deref_mut() {
        return Some(&mut p.world_player_computer.base);
    }
    if let Some(p) = player.scenario_editor_phantom_player.as_deref_mut() {
        return Some(&mut p.world_player_scenario_editor_phantom.base);
    }
    player
        .gaia_player
        .as_deref_mut()
        .map(|p| &mut p.world_player_gaia.world_player.base)
}

/// Renames the human players (when there are `aliases`) and replaces their profile ids
/// (`profile_ids`), in the lobby slots and the world players of every chapter. Computer
/// players keep their AI names.
pub(crate) fn anonymize_players(
    save: &mut Savegame,
    aliases: Option<&Aliases>,
    profile_ids: Option<&ProfileIds>,
) {
    for chapter in &mut save.chapters {
        let options = &mut chapter.header.file_header.game_options_read.game_options;
        let count = (options.num_players_excluding_gaia as usize).min(options.player_info.len());
        let mut humans = Vec::new();
        for info in &mut options.player_info[..count] {
            if info.humanity != 2 {
                continue;
            }
            let number = info.world_player_array_index_including_gaia;
            if let Some(ids) = profile_ids {
                info.rl_profile_id = ids.id(number);
            }
            let Some(aliases) = aliases else {
                continue;
            };
            let name = aliases.name(number).into_bytes();
            info.human_unsanitized_player_name.bytes = name.clone();
            if let Some(sanitized) = info.human_sanitized_player_name.as_mut() {
                sanitized.bytes = name.clone();
            }
            if let Some(unknown) = info.unknown_67.as_mut() {
                unknown.bytes.clear();
            }
            humans.push((number, name));
        }
        let players = &mut chapter.header.world.base_world.players;
        for (number, name) in humans {
            if let Some(base) = players
                .get_mut(number as usize)
                .and_then(|p| world_player_base(&mut p.val))
            {
                base.name.bytes = name;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn it_lists_different_heroes_without_blank_lines_or_padding() {
        let heroes: Vec<&str> = HEROES.lines().collect();
        assert!(heroes.iter().all(|h| !h.is_empty() && h.trim() == *h));
        let distinct: BTreeSet<_> = heroes.iter().map(|h| h.to_lowercase()).collect();
        assert_eq!(distinct.len(), heroes.len());
    }

    #[test]
    fn it_picks_different_heroes_that_are_not_taken() {
        // All but 9 heroes are taken, so that a pick ignoring it would show.
        let taken: Vec<String> = HEROES.lines().skip(9).map(str::to_lowercase).collect();
        for seed in 0..100 {
            let heroes = random_heroes(&taken, &mut Rng::new(seed));
            assert_eq!(heroes.iter().collect::<BTreeSet<_>>().len(), 8);
            assert!(heroes.iter().all(|h| !taken.contains(&h.to_lowercase())));
        }
    }
}
