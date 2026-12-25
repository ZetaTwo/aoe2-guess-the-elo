//! Anonymizes AoE2:DE recorded games for "Guess the Elo": removes the player names, profile
//! ids, lobby metadata and post-game ratings, optionally the chat, and optionally adds an
//! introductory chat message. Only strings, ids, timestamps, chat and post-game data change,
//! so the rec still plays in the game.

mod chat;
mod civs;
mod leaks;
mod metadata;
mod names;
mod postgame;

pub use civs::civ_display_name;
pub use leaks::{find_leaks, Leak};
pub use names::player_name;
pub use postgame::{Answer, AnswerPlayer, AnswerTable, Cell, Rating};

use aoe2rec::Savegame;
use std::fmt;

/// 2020-01-01T00:00:00Z, the default played-at time.
pub const DEFAULT_PLAYED_AT: u32 = 1_577_836_800;

/// The default introductory chat message, one chat message per line.
pub const DEFAULT_INTRO: &str = "This replay was anonymized for Guess the Elo.\n\
Player names, profiles, lobby info and post-game ratings were removed.\n\
Created by https://aoe2gte.zeta-two.com";

/// How far into the replay the intro is shown, in milliseconds of game time. The game did not
/// always show chat placed in the first tick.
pub const INTRO_DELAY_MS: u32 = 10_000;

#[derive(Debug, Clone)]
pub struct Options {
    /// Drop every chat message (in-game and the lobby chat in the header). When false, the
    /// chat is kept with the player names replaced.
    pub remove_chat: bool,
    /// An introductory chat message at the start of the game, one message per line.
    pub intro_message: Option<String>,
    /// Write the intro as one message with embedded newlines instead of one per line.
    pub intro_multiline: bool,
    /// The player who sends the intro: gaia (0, which CaptureAge shows as "Unknown") by
    /// default.
    pub intro_sender: u32,
    /// The profile ids the human players get.
    pub profile_ids: ProfileIds,
    /// Unix seconds written as the played-at and saved-at times.
    pub played_at: u32,
    /// Seed for the random lobby GUIDs.
    pub seed: u64,
    /// Which edits to make (all by default); for finding an edit that breaks playback.
    pub steps: Steps,
}

/// The edits [`anonymize`] makes, each on its own switch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Steps {
    /// Human player names to `Player N` (lobby slots and world players).
    pub names: bool,
    /// Human profile ids replaced (see [`Options::profile_ids`]).
    pub profile_ids: bool,
    /// Random lobby game and session GUIDs.
    pub lobby_ids: bool,
    /// Played-at and saved-at times.
    pub times: bool,
    /// Lobby title, save name and the other header strings blanked.
    pub texts: bool,
    /// The chat: removed, or names replaced (see [`Options::remove_chat`]).
    pub chat: bool,
    /// The intro message (when [`Options::intro_message`] is set).
    pub intro: bool,
    /// The post-game leaderboards emptied.
    pub postgame: bool,
}

impl Steps {
    pub const ALL: Self = Self {
        names: true,
        profile_ids: true,
        lobby_ids: true,
        times: true,
        texts: true,
        chat: true,
        intro: true,
        postgame: true,
    };
    pub const NONE: Self = Self {
        names: false,
        profile_ids: false,
        lobby_ids: false,
        times: false,
        texts: false,
        chat: false,
        intro: false,
        postgame: false,
    };

    /// Each step on its own, by name.
    pub fn each() -> Vec<(&'static str, Self)> {
        let none = Self::NONE;
        vec![
            (
                "names",
                Self {
                    names: true,
                    ..none
                },
            ),
            (
                "profile-ids",
                Self {
                    profile_ids: true,
                    ..none
                },
            ),
            (
                "lobby-ids",
                Self {
                    lobby_ids: true,
                    ..none
                },
            ),
            (
                "times",
                Self {
                    times: true,
                    ..none
                },
            ),
            (
                "texts",
                Self {
                    texts: true,
                    ..none
                },
            ),
            ("chat", Self { chat: true, ..none }),
            (
                "intro",
                Self {
                    intro: true,
                    ..none
                },
            ),
            (
                "postgame",
                Self {
                    postgame: true,
                    ..none
                },
            ),
        ]
    }
}

impl Default for Steps {
    fn default() -> Self {
        Self::ALL
    }
}

impl Default for Options {
    fn default() -> Self {
        Self {
            remove_chat: true,
            intro_message: Some(DEFAULT_INTRO.to_string()),
            intro_multiline: false,
            intro_sender: 0,
            profile_ids: ProfileIds::Empty,
            played_at: DEFAULT_PLAYED_AT,
            seed: 0,
            steps: Steps::ALL,
        }
    }
}

/// The profile ids the anonymized human players get. CaptureAge shows no names or chat for
/// players with id 0, and blank names for ids 1–8.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum ProfileIds {
    /// -1, as in an empty lobby slot: CaptureAge shows the names in the rec. The game crashes
    /// when its statistics screen opens.
    #[default]
    Empty,
    /// Player N gets the Nth id, such as the profiles of known players.
    List(Vec<i64>),
}

/// Profile ids of known players (from their aoe2insights.com pages), for
/// [`ProfileIds::List`]: player N gets the Nth.
pub const PRO_PROFILE_IDS: [i64; 8] = [
    347269,  // ACCM
    251265,  // MbL
    506898,  // Liereyy
    199325,  // Hera
    196240,  // TheViper
    2783660, // Sebastian
    271202,  // Vinchester
    197964,  // MrYo
];

impl ProfileIds {
    /// The profiles of known players ([`PRO_PROFILE_IDS`]).
    pub fn pros() -> Self {
        Self::List(PRO_PROFILE_IDS.to_vec())
    }

    fn id(&self, number: u32) -> i64 {
        match self {
            Self::Empty => -1,
            Self::List(ids) => ids[number as usize - 1],
        }
    }
}

#[derive(Debug)]
pub enum Error {
    /// The rec has no `Sync` operation to put the intro message after.
    NoSync,
    /// [`ProfileIds::List`] has fewer ids than the highest player number.
    TooFewProfileIds { needed: u32, given: usize },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSync => write!(f, "the rec has no sync operation for the intro message"),
            Self::TooFewProfileIds { needed, given } => {
                write!(f, "{given} profile ids given, the rec needs {needed}")
            }
        }
    }
}

impl std::error::Error for Error {}

/// What identified the players before anonymizing: the values [`find_leaks`] looks for.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct Originals {
    /// Human player names (unsanitized and sanitized), longest first.
    pub names: Vec<String>,
    /// Profile ids of the human players.
    pub profile_ids: Vec<i64>,
    /// Lobby titles and save names (non-empty).
    pub texts: Vec<String>,
    /// Lobby game and session GUIDs.
    pub guids: Vec<[u8; 16]>,
}

/// Collects what identifies the players in `save`.
pub fn originals(save: &Savegame) -> Originals {
    let mut originals = Originals::default();
    for chapter in &save.chapters {
        let header = &chapter.header.file_header;
        let options = &header.game_options_read.game_options;
        for info in chapter.header.players() {
            if info.humanity != 2 {
                continue;
            }
            let names = std::iter::once(&info.human_unsanitized_player_name)
                .chain(info.human_sanitized_player_name.as_ref());
            for name in names {
                let name = name.text().into_owned();
                if !name.is_empty() && !originals.names.contains(&name) {
                    originals.names.push(name);
                }
            }
            if info.rl_profile_id > 0 && !originals.profile_ids.contains(&info.rl_profile_id) {
                originals.profile_ids.push(info.rl_profile_id);
            }
        }
        for text in [&options.game_title, &header.save_game_name] {
            let text = text.text().into_owned();
            if !text.is_empty() && !originals.texts.contains(&text) {
                originals.texts.push(text);
            }
        }
        for guid in [options.game_id, options.game_session_id] {
            if guid != [0; 16] && !originals.guids.contains(&guid) {
                originals.guids.push(guid);
            }
        }
    }
    originals
        .names
        .sort_by_key(|name| std::cmp::Reverse(name.len()));
    originals
}

/// Anonymizes `save` in place and returns the real answer (the post-game ratings).
pub fn anonymize(save: &mut Savegame, options: &Options) -> Result<Answer, Error> {
    let answer = postgame::answer(save);
    let replacements = names::replacements(save);
    let steps = options.steps;
    if let ProfileIds::List(ids) = &options.profile_ids {
        let needed = save
            .players()
            .iter()
            .map(|info| info.world_player_array_index_including_gaia)
            .max()
            .unwrap_or(0);
        if ids.len() < needed as usize {
            return Err(Error::TooFewProfileIds {
                needed,
                given: ids.len(),
            });
        }
    }
    let profile_ids = steps.profile_ids.then_some(&options.profile_ids);
    names::anonymize_players(save, steps.names, profile_ids);
    if steps.lobby_ids {
        metadata::randomize_lobby_ids(save, options.seed);
    }
    if steps.times {
        metadata::set_times(save, options.played_at);
    }
    if steps.texts {
        metadata::clear_texts(save);
    }
    if steps.chat {
        if options.remove_chat {
            chat::remove(save);
        } else {
            chat::replace_names(save, &replacements);
        }
    }
    if let (true, Some(intro)) = (steps.intro, &options.intro_message) {
        chat::add_intro(save, intro, options.intro_multiline, options.intro_sender)?;
    }
    if steps.postgame {
        postgame::clear(save);
    }
    Ok(answer)
}
