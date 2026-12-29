use aoe2rec::summary::MatchSummary;
use aoe2rec::{Operation, Savegame};
use guess_elo::{
    anonymize, find_leaks, originals, player_name, Colors, Names, Options, ProfileIds, Steps,
    DEFAULT_PLAYED_AT, INTRO_DELAY_MS,
};
use std::path::PathBuf;

/// The local test replays (`testdata/*.aoe2record`, not committed), then the aoe2rec checkout's
/// recs when it is next to this repo. Empty in CI: the tests that need a replay then skip.
fn recs() -> Vec<PathBuf> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let aoe2rec = root.join("../aoe2rec");
    let mut recs = Vec::new();
    for dir in [
        root.join("testdata"),
        aoe2rec.join("crates/aoe2rec"),
        aoe2rec.join("recs"),
    ] {
        let mut found: Vec<PathBuf> = std::fs::read_dir(dir)
            .map(|dir| dir.filter_map(|e| Some(e.ok()?.path())).collect())
            .unwrap_or_default();
        found.retain(|p| p.extension().is_some_and(|ext| ext == "aoe2record"));
        found.sort();
        recs.extend(found);
    }
    if recs.is_empty() {
        eprintln!("no test replays in testdata/: skipped");
    }
    recs
}

/// The operations without chat (and post-game leaderboards), to compare the rest.
fn other_operations(save: &Savegame) -> Vec<Operation> {
    save.operations()
        .filter(|op| !matches!(op, Operation::Chat(_)))
        .map(|op| match op {
            Operation::PostGame(post) => {
                let mut post = post.clone();
                post.leaderboards.clear();
                Operation::PostGame(post)
            }
            op => op.clone(),
        })
        .collect()
}

fn check_rec(path: &PathBuf, options: &Options) {
    let data = std::fs::read(path).unwrap();
    let original = Savegame::from_slice(&data).unwrap();
    let before = MatchSummary::from_slice(&data).unwrap();
    let mut save = original.clone();
    let answer = anonymize(&mut save, options).unwrap();
    let bytes = save.to_bytes().unwrap();
    let written = Savegame::from_slice(&bytes).unwrap();
    let after = MatchSummary::from_slice(&bytes).unwrap();
    let name = path.display();

    let leaks = find_leaks(&bytes, &originals(&original)).unwrap();
    assert!(leaks.is_empty(), "{name}: {leaks:?}");

    // The answer is the original ratings.
    for (player, real) in answer.players.iter().zip(&before.players) {
        assert_eq!(player.number, real.number);
        // The summary reads the first leaderboard.
        let first = player.ratings.first();
        assert_eq!(
            first.map(|r| r.leaderboard_id),
            before.leaderboard_id,
            "{name}"
        );
        assert_eq!(
            (first.map(|r| r.elo), first.map(|r| r.rank)),
            (real.elo, real.rank),
            "{name}"
        );
        assert_eq!(player.civ, real.civ);
    }
    assert!(
        answer.players.iter().any(|p| !p.ratings.is_empty()),
        "{name}"
    );

    // Names, ids, ratings and the lobby are gone.
    for (player, answer) in after.players.iter().zip(&answer.players) {
        if !player.human {
            continue;
        }
        assert_eq!(player.name, answer.anonymized_name);
        if options.names == Names::Numbers {
            assert_eq!(player.name, player_name(player.number));
        }
        assert_eq!(player.sanitized_name, None);
        let expected = match &options.profile_ids {
            ProfileIds::Empty => None,
            ProfileIds::List(ids) => u64::try_from(ids[player.number as usize - 1]).ok(),
        };
        assert_eq!(player.profile_id, expected);
        let blanked = before.players[player.number as usize - 1]
            .elo
            .map(|_| (0, -1));
        assert_eq!(player.elo.zip(player.rank), blanked, "{name}");
    }
    assert_eq!(after.lobby.name, "");
    assert_ne!(after.lobby.game_id, before.lobby.game_id);
    assert_ne!(after.lobby.game_session_id, before.lobby.game_session_id);
    assert_eq!(
        written.header().file_header.date_time_played,
        options.played_at
    );
    assert!(written
        .chapters
        .iter()
        .all(|c| c.header.file_header.time_of_save == i64::from(options.played_at)));

    // The chat: removed or kept; the intro as consecutive messages.
    let intro_lines: Vec<&str> = options
        .intro_message
        .as_deref()
        .map(|t| t.lines().filter(|l| !l.trim().is_empty()).collect())
        .unwrap_or_default();
    let messages: Vec<&str> = after.chat.iter().map(|c| c.message.as_str()).collect();
    if !intro_lines.is_empty() {
        assert!(
            messages
                .windows(intro_lines.len())
                .any(|w| w == intro_lines),
            "{name}"
        );
    }
    if options.remove_chat {
        assert_eq!(messages.len(), intro_lines.len(), "{name}");
        assert!(written
            .chapters
            .iter()
            .all(|c| c.header.world.chats.is_empty()));
    } else {
        assert_eq!(
            messages.len(),
            intro_lines.len() + before.chat.len(),
            "{name}"
        );
    }

    // Everything else is unchanged.
    assert!(
        other_operations(&written) == other_operations(&original),
        "{name}"
    );
    assert_eq!(after.duration, before.duration);
}

fn options(remove_chat: bool) -> Options {
    Options {
        remove_chat,
        seed: 7,
        ..Options::default()
    }
}

#[test]
fn it_anonymizes_and_removes_the_chat() {
    for rec in recs() {
        check_rec(&rec, &options(true));
    }
}

#[test]
fn it_anonymizes_and_keeps_the_chat() {
    for rec in recs() {
        check_rec(&rec, &options(false));
    }
}

#[test]
fn it_sets_profile_ids_from_a_list() {
    let options = Options {
        profile_ids: ProfileIds::List((1..=8).map(|n| 4_000 + n).collect()),
        ..options(true)
    };
    if let Some(rec) = recs().first() {
        check_rec(rec, &options);
    }
}

#[test]
fn it_refuses_a_too_short_profile_id_list() {
    let Some(rec) = recs().into_iter().next() else {
        return;
    };
    let mut save = Savegame::from_file(&rec).unwrap();
    let options = Options {
        profile_ids: ProfileIds::List(vec![4_001]),
        ..options(true)
    };
    let err = anonymize(&mut save, &options).unwrap_err();
    assert!(
        err.to_string()
            .starts_with("1 profile ids given, the rec needs "),
        "{err}"
    );
}

#[test]
fn it_works_without_an_intro() {
    let options = Options {
        intro_message: None,
        played_at: DEFAULT_PLAYED_AT + 1,
        ..options(true)
    };
    if let Some(rec) = recs().first() {
        check_rec(rec, &options);
    }
}

#[test]
fn it_puts_each_intro_line_in_a_message_at_the_end_of_the_tick_at_the_delay() {
    let Some(rec) = recs().into_iter().next() else {
        return;
    };
    let mut save = Savegame::from_file(&rec).unwrap();
    let options = Options {
        intro_message: Some("first\n\nsecond".into()),
        ..options(true)
    };
    anonymize(&mut save, &options).unwrap();
    let ops = &save.chapters[0].operations;
    let mut elapsed = 0;
    let sync = ops
        .iter()
        .position(|op| {
            if let Operation::Sync { time_increment } = op {
                elapsed += time_increment;
            }
            elapsed >= INTRO_DELAY_MS
        })
        .unwrap();
    let tick_end = ops[sync + 1..]
        .iter()
        .position(|op| matches!(op, Operation::Sync { .. } | Operation::EndOfReplay))
        .map_or(ops.len(), |offset| sync + 1 + offset);
    let first = ops[sync..tick_end]
        .iter()
        .rposition(|op| !matches!(op, Operation::Chat(_)))
        .map(|last| sync + last + 1)
        .unwrap();
    let text = |op: &Operation| match op {
        Operation::Chat(chat) => {
            let json: serde_json::Value = serde_json::from_slice(&chat.text.bytes).unwrap();
            json["message"].as_str().unwrap().to_string()
        }
        op => panic!("not a chat: {op:?}"),
    };
    assert_eq!(text(&ops[first]), "first");
    assert_eq!(text(&ops[first + 1]), "second");
}

#[test]
fn it_writes_a_multiline_intro_as_one_message() {
    let Some(rec) = recs().into_iter().next() else {
        return;
    };
    let mut save = Savegame::from_file(&rec).unwrap();
    let options = Options {
        intro_message: Some("first\nsecond".into()),
        intro_multiline: true,
        ..options(true)
    };
    anonymize(&mut save, &options).unwrap();
    let chats = save
        .operations()
        .filter(|op| matches!(op, Operation::Chat(_)))
        .count();
    assert_eq!(chats, 1);
}

/// The colours of the players in the lobby and in the world, by player.
fn player_colors(save: &Savegame) -> Vec<(u32, u32)> {
    let players = &save.header().world.base_world.players;
    save.players()
        .iter()
        .map(|info| {
            let player = &players[info.world_player_array_index_including_gaia as usize].val;
            let base = match (&player.human_or_coop_player, &player.computer_player) {
                (Some(p), _) => &p.world_player_human_or_coop.base,
                (_, Some(p)) => &p.world_player_computer.base,
                _ => panic!("neither a human nor a computer player"),
            };
            (info.scenario_player_index, u32::from(base.color_table_id))
        })
        .collect()
}

#[test]
fn it_shuffles_the_colors_and_answers_with_the_new_ones() {
    let options = Options {
        colors: Colors::Shuffled,
        ..options(true)
    };
    for rec in recs() {
        check_rec(&rec, &options);
        let original = Savegame::from_file(&rec).unwrap();
        let mut save = original.clone();
        let answer = anonymize(&mut save, &options).unwrap();
        let written = Savegame::from_slice(&save.to_bytes().unwrap()).unwrap();
        let (before, after) = (player_colors(&original), player_colors(&written));
        for ((old, new), player) in before.iter().zip(&after).zip(&answer.players) {
            assert_ne!(old.0, new.0);
            assert_eq!(new.0, new.1);
            assert_eq!(player.color, new.0);
        }
        let distinct: std::collections::BTreeSet<_> = after.iter().collect();
        assert_eq!(distinct.len(), after.len());
    }
}

#[test]
fn it_changes_the_lobby_and_world_colors_on_their_own() {
    let Some(rec) = recs().into_iter().next() else {
        return;
    };
    let original = Savegame::from_file(&rec).unwrap();
    for (lobby_colors, world_colors) in [(true, false), (false, true)] {
        let mut save = original.clone();
        let options = Options {
            colors: Colors::Shuffled,
            steps: Steps {
                lobby_colors,
                world_colors,
                ..Steps::NONE
            },
            ..options(true)
        };
        anonymize(&mut save, &options).unwrap();
        for (old, new) in player_colors(&original).iter().zip(&player_colors(&save)) {
            assert_eq!(old.0 != new.0, lobby_colors);
            assert_eq!(old.1 != new.1, world_colors);
        }
    }
}

#[test]
fn it_orders_the_colors_by_player_number() {
    let options = Options {
        colors: Colors::Ordered,
        ..options(true)
    };
    for rec in recs() {
        check_rec(&rec, &options);
        let mut save = Savegame::from_file(&rec).unwrap();
        let answer = anonymize(&mut save, &options).unwrap();
        for (color, player) in player_colors(&save).iter().zip(&answer.players) {
            assert_eq!(*color, (player.number - 1, player.number - 1));
            assert_eq!(player.color, player.number - 1);
        }
    }
}

#[test]
fn it_keeps_the_original_colors_by_default() {
    let Some(rec) = recs().into_iter().next() else {
        return;
    };
    let original = Savegame::from_file(&rec).unwrap();
    let mut save = original.clone();
    anonymize(&mut save, &options(true)).unwrap();
    assert_eq!(player_colors(&save), player_colors(&original));
}

#[test]
fn it_names_the_players_after_different_heroes() {
    let options = Options {
        names: Names::Heroes,
        ..options(false)
    };
    let heroes: Vec<&str> = include_str!("../src/heroes.txt").lines().collect();
    for rec in recs() {
        check_rec(&rec, &options);
        let mut save = Savegame::from_file(&rec).unwrap();
        let answer = anonymize(&mut save, &options).unwrap();
        let mut names: Vec<_> = answer
            .players
            .iter()
            .filter(|p| p.human)
            .map(|p| p.anonymized_name.as_str())
            .collect();
        assert!(names.iter().all(|name| heroes.contains(name)), "{names:?}");
        let count = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), count);
    }
}
