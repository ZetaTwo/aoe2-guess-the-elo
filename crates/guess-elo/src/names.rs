//! Player names and profile ids, in the lobby slots and the world players.

use crate::ProfileIds;
use aoe2rec::world::player::{Player, WorldPlayerBase};
use aoe2rec::Savegame;

/// The name an anonymized player gets.
pub fn player_name(number: u32) -> String {
    format!("Player {number}")
}

/// Each human player's names (unsanitized and sanitized) with their replacement, longest
/// name first so that a name containing another is replaced whole.
pub(crate) fn replacements(save: &Savegame) -> Vec<(String, String)> {
    let mut replacements: Vec<(String, String)> = Vec::new();
    for chapter in &save.chapters {
        for info in chapter.header.players() {
            if info.humanity != 2 {
                continue;
            }
            let replacement = player_name(info.world_player_array_index_including_gaia);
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

fn world_player_base(player: &mut Player) -> Option<&mut WorldPlayerBase> {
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

/// Renames the human players to `Player N` (`names`) and replaces their profile ids
/// (`profile_ids`), in the lobby slots and the world players of every chapter. Computer
/// players keep their AI names.
pub(crate) fn anonymize_players(
    save: &mut Savegame,
    names: bool,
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
            if !names {
                continue;
            }
            let name = player_name(number).into_bytes();
            info.human_unsanitized_player_name.bytes = name.clone();
            if let Some(sanitized) = info.human_sanitized_player_name.as_mut() {
                sanitized.bytes = name;
            }
            if let Some(unknown) = info.unknown_67.as_mut() {
                unknown.bytes.clear();
            }
            humans.push(number);
        }
        let players = &mut chapter.header.world.base_world.players;
        for number in humans {
            if let Some(base) = players
                .get_mut(number as usize)
                .and_then(|p| world_player_base(&mut p.val))
            {
                base.name.bytes = player_name(number).into_bytes();
            }
        }
    }
}
