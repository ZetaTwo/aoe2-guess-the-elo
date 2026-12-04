//! Lobby metadata that finds the match online: title, GUIDs, timestamps, save name.

use aoe2rec::Savegame;
use aoe2rec_edit::Rng;

/// A random version 4 GUID, stored Windows-style like the game's (first three fields
/// little-endian).
fn random_guid(rng: &mut Rng) -> [u8; 16] {
    let mut guid = [0; 16];
    guid[..8].copy_from_slice(&rng.next_u64().to_le_bytes());
    guid[8..].copy_from_slice(&rng.next_u64().to_le_bytes());
    guid[7] = (guid[7] & 0x0f) | 0x40;
    guid[8] = (guid[8] & 0x3f) | 0x80;
    guid
}

pub(crate) fn randomize_lobby_ids(save: &mut Savegame, seed: u64) {
    let mut rng = Rng::new(seed);
    let (game_id, session_id) = (random_guid(&mut rng), random_guid(&mut rng));
    aoe2rec_edit::set_lobby_ids(save, game_id, session_id);
}

/// Sets the played-at and saved-at times (Unix seconds).
pub(crate) fn set_times(save: &mut Savegame, played_at: u32) {
    aoe2rec_edit::set_played_at(save, played_at);
    for chapter in &mut save.chapters {
        chapter.header.file_header.time_of_save = i64::from(played_at);
    }
}

/// Blanks the lobby title, the save name and the two strings after it.
pub(crate) fn clear_texts(save: &mut Savegame) {
    for chapter in &mut save.chapters {
        let header = &mut chapter.header.file_header;
        header.save_game_name.bytes.clear();
        for unknown in [&mut header.unknown_67_1, &mut header.unknown_67_2] {
            if let Some(unknown) = unknown.as_mut() {
                unknown.bytes.clear();
            }
        }
        header
            .game_options_read
            .game_options
            .game_title
            .bytes
            .clear();
    }
}
