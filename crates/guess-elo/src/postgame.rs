//! The post-game ratings: read out as the answer, then blanked.

use aoe2rec::{Operation, Savegame};
use serde::Serialize;

/// The real ratings of an anonymized game.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Answer {
    pub players: Vec<AnswerPlayer>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AnswerPlayer {
    /// The player number (1 to 8), as in the anonymized name `Player N`.
    pub number: u32,
    pub human: bool,
    pub civ: i32,
    pub color: u32,
    /// 1 for no team.
    pub team: u8,
    /// The player's rating on each leaderboard of the post-game data, in its order. A team
    /// game has two: 3 (1v1) and 4 (team).
    pub ratings: Vec<Rating>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Rating {
    pub leaderboard_id: u32,
    pub elo: i32,
    /// -1 when the player is not ranked on this leaderboard.
    pub rank: i32,
}

pub(crate) fn answer(save: &Savegame) -> Answer {
    let leaderboards: Vec<_> = save
        .operations()
        .find_map(|op| match op {
            Operation::PostGame(post) => Some(&post.leaderboards),
            _ => None,
        })
        .into_iter()
        .flatten()
        .collect();
    let players = save
        .players()
        .iter()
        .map(|info| {
            let number = info.world_player_array_index_including_gaia;
            let ratings = leaderboards
                .iter()
                .filter_map(|board| {
                    board
                        .players
                        .iter()
                        // The leaderboard numbers players from 0, the lobby from 1.
                        .find(|p| u32::try_from(p.player_number + 1) == Ok(number))
                        .map(|p| Rating {
                            leaderboard_id: board.id,
                            elo: p.elo,
                            rank: p.rank,
                        })
                })
                .collect();
            AnswerPlayer {
                number,
                human: info.humanity == 2,
                civ: info.civilization_choice.specific_civilization_id,
                color: info.scenario_player_index,
                team: info.resolved_team,
                ratings,
            }
        })
        .collect();
    Answer { players }
}

/// Blanks every rating (Elo 0, rank -1, as for an unranked player). The entries stay: the
/// game's replay preview cannot read a post-game block with no leaderboards.
pub(crate) fn clear(save: &mut Savegame) {
    for chapter in &mut save.chapters {
        for op in &mut chapter.operations {
            if let Operation::PostGame(post) = op {
                for player in post.leaderboards.iter_mut().flat_map(|b| &mut b.players) {
                    player.elo = 0;
                    player.rank = -1;
                }
            }
        }
    }
}

/// The leaderboards seen in recs: 3 (1v1 random map) and 4 (team random map).
fn leaderboard_name(id: u32) -> String {
    match id {
        3 => "1v1 RM".to_string(),
        4 => "Team RM".to_string(),
        id => format!("Leaderboard {id}"),
    }
}

/// The player colours by `scenario_player_index`.
const COLORS: [&str; 8] = [
    "Blue", "Red", "Green", "Yellow", "Cyan", "Purple", "Grey", "Orange",
];

fn color_name(color: u32) -> String {
    COLORS
        .get(color as usize)
        .map_or_else(|| format!("Colour {color}"), |name| (*name).to_string())
}

/// The answers as a table: the players with one rating column per leaderboard.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AnswerTable {
    pub header: Vec<String>,
    pub rows: Vec<Vec<String>>,
    /// Whether the game has any ratings (it was ranked).
    pub rated: bool,
}

impl Answer {
    pub fn table(&self) -> AnswerTable {
        let mut boards: Vec<u32> = Vec::new();
        for rating in self.players.iter().flat_map(|p| &p.ratings) {
            if !boards.contains(&rating.leaderboard_id) {
                boards.push(rating.leaderboard_id);
            }
        }
        let mut header: Vec<String> = ["Player", "Colour", "Civilization", "Team"]
            .map(String::from)
            .to_vec();
        header.extend(
            boards
                .iter()
                .map(|&b| format!("{} Elo", leaderboard_name(b))),
        );
        let rows = self
            .players
            .iter()
            .map(|player| {
                let ai = if player.human { "" } else { " (AI)" };
                let team = match player.team {
                    0 | 1 => "–".to_string(),
                    team => (team - 1).to_string(),
                };
                let mut row = vec![
                    format!("{}{ai}", crate::player_name(player.number)),
                    color_name(player.color),
                    crate::civs::civ_display_name(player.civ),
                    team,
                ];
                row.extend(boards.iter().map(|&board| {
                    match player.ratings.iter().find(|r| r.leaderboard_id == board) {
                        None => "–".to_string(),
                        Some(r) if r.rank < 0 => format!("{} (unranked)", r.elo),
                        Some(r) => format!("{} (rank {})", r.elo, r.rank),
                    }
                }));
                row
            })
            .collect();
        AnswerTable {
            header,
            rows,
            rated: !boards.is_empty(),
        }
    }

    /// The answers as a Markdown document for the anonymized rec `replay_name`.
    pub fn to_markdown(&self, replay_name: &str) -> String {
        let table = self.table();
        let mut md = format!("# Guess the Elo: answers\n\nReplay: `{replay_name}`\n\n");
        if !table.rated {
            md.push_str("This game has no ratings: it was not a ranked game.\n\n");
        }
        let line = |cells: &[String]| format!("| {} |\n", cells.join(" | "));
        md.push_str(&line(&table.header));
        md.push_str(&format!("|{}\n", "---|".repeat(table.header.len())));
        for row in &table.rows {
            md.push_str(&line(row));
        }
        md.push_str("\nMade with https://aoe2gte.zeta-two.com\n");
        md
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn player(number: u32, team: u8, ratings: Vec<Rating>) -> AnswerPlayer {
        AnswerPlayer {
            number,
            human: true,
            civ: 9,
            color: number - 1,
            team,
            ratings,
        }
    }

    #[test]
    fn it_writes_a_table_with_a_column_per_leaderboard() {
        let rating = |leaderboard_id, elo, rank| Rating {
            leaderboard_id,
            elo,
            rank,
        };
        let answer = Answer {
            players: vec![
                player(1, 2, vec![rating(3, 1230, 11290), rating(4, 1254, 15847)]),
                player(2, 3, vec![rating(3, 917, -1)]),
            ],
        };
        assert_eq!(
            answer.to_markdown("guess-the-elo-abc123.aoe2record"),
            "# Guess the Elo: answers\n\n\
             Replay: `guess-the-elo-abc123.aoe2record`\n\n\
             | Player | Colour | Civilization | Team | 1v1 RM Elo | Team RM Elo |\n\
             |---|---|---|---|---|---|\n\
             | Player 1 | Blue | Saracens | 1 | 1230 (rank 11290) | 1254 (rank 15847) |\n\
             | Player 2 | Red | Saracens | 2 | 917 (unranked) | – |\n\
             \nMade with https://aoe2gte.zeta-two.com\n"
        );
    }

    #[test]
    fn it_says_when_there_are_no_ratings() {
        let answer = Answer {
            players: vec![player(1, 1, vec![])],
        };
        let md = answer.to_markdown("x.aoe2record");
        assert!(md.contains("This game has no ratings"));
        assert!(md.contains("| Player 1 | Blue | Saracens | – |\n"));
    }
}
