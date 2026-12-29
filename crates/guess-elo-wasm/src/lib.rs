//! The anonymizer for the website: a rec in, the anonymized rec and its answers out.

use aoe2rec::Savegame;
use guess_elo::{Answer, Colors, Names, Options};
use serde::Deserialize;
use wasm_bindgen::prelude::*;

/// What the page lets the user choose.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnonymizeOptions {
    pub remove_chat: bool,
    pub names: Names,
    pub colors: Colors,
    /// Random, from the page: the lobby ids, the heroes, the colours and the file name.
    pub seed: u32,
}

/// An anonymized rec and its answers.
#[derive(Debug)]
pub struct Anonymized {
    pub replay: Vec<u8>,
    pub answer: Answer,
    pub answer_markdown: String,
    /// The download's name without extension; never the original's, which often holds the
    /// player names and the date.
    pub file_stem: String,
}

/// Anonymizes a rec, writes it and reads it back. The leak check (`guess_elo::find_leaks`) is
/// for development and the tests, not run here.
pub fn anonymize_replay(data: &[u8], options: &AnonymizeOptions) -> Result<Anonymized, String> {
    let not_a_replay = |err: Box<dyn std::error::Error>| format!("not a readable replay: {err}");
    let mut save = Savegame::from_slice(data).map_err(not_a_replay)?;
    // Always with the intro message (the default).
    let anonymize_options = Options {
        remove_chat: options.remove_chat,
        names: options.names,
        colors: options.colors,
        seed: u64::from(options.seed),
        ..Options::default()
    };
    let answer = guess_elo::anonymize(&mut save, &anonymize_options).map_err(|e| e.to_string())?;
    let replay = save.to_bytes().map_err(|e| e.to_string())?;
    Savegame::from_slice(&replay)
        .map_err(|e| format!("the anonymized replay does not read: {e}"))?;
    let file_stem = format!("guess-the-elo-{:06x}", options.seed & 0xff_ffff);
    let answer_markdown = answer.to_markdown(&format!("{file_stem}.aoe2record"));
    Ok(Anonymized {
        replay,
        answer,
        answer_markdown,
        file_stem,
    })
}

/// [`Anonymized`] for JavaScript.
#[wasm_bindgen]
pub struct AnonymizedReplay(Anonymized);

#[wasm_bindgen]
impl AnonymizedReplay {
    /// The anonymized rec's bytes.
    #[wasm_bindgen(getter)]
    pub fn replay(&self) -> Vec<u8> {
        self.0.replay.clone()
    }

    /// The answers as a table:
    /// `{ header: string[], rows: { text: string, link: string | null }[][], rated: boolean }`.
    #[wasm_bindgen(getter, js_name = answerTable)]
    pub fn answer_table(&self) -> Result<JsValue, JsError> {
        Ok(serde_wasm_bindgen::to_value(&self.0.answer.table())?)
    }

    #[wasm_bindgen(getter, js_name = answerMarkdown)]
    pub fn answer_markdown(&self) -> String {
        self.0.answer_markdown.clone()
    }

    #[wasm_bindgen(getter, js_name = fileStem)]
    pub fn file_stem(&self) -> String {
        self.0.file_stem.clone()
    }
}

/// Anonymizes a rec; `options` is `{ removeChat, names, colors, seed }`,
/// where `names` is `numbers` or `heroes` and `colors` is `original`, `shuffled` or `ordered`.
#[wasm_bindgen]
pub fn anonymize(data: &[u8], options: JsValue) -> Result<AnonymizedReplay, JsError> {
    let options: AnonymizeOptions = serde_wasm_bindgen::from_value(options)?;
    anonymize_replay(data, &options)
        .map(AnonymizedReplay)
        .map_err(|err| JsError::new(&err))
}

#[cfg(test)]
mod tests {
    use super::*;
    use aoe2rec::summary::MatchSummary;

    /// The first local test replay (`testdata/*.aoe2record`, not committed), if any.
    fn testdata() -> Option<Vec<u8>> {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata");
        let mut recs: Vec<_> = std::fs::read_dir(dir)
            .ok()?
            .filter_map(|e| Some(e.ok()?.path()))
            .filter(|p| p.extension().is_some_and(|ext| ext == "aoe2record"))
            .collect();
        recs.sort();
        recs.first().map(|p| std::fs::read(p).unwrap())
    }

    #[test]
    fn it_anonymizes_a_replay() {
        let Some(data) = testdata() else {
            eprintln!("no test replays in testdata/: skipped");
            return;
        };
        let options = AnonymizeOptions {
            remove_chat: true,
            names: Names::Numbers,
            colors: Colors::Shuffled,
            seed: 0xabc123,
        };
        let result = anonymize_replay(&data, &options).unwrap();
        assert_eq!(result.file_stem, "guess-the-elo-abc123");
        assert!(result
            .answer_markdown
            .contains("Replay: `guess-the-elo-abc123.aoe2record`"));
        let before = MatchSummary::from_slice(&data).unwrap();
        if let (Some(elo), Some(rank)) = (before.players[0].elo, before.players[0].rank) {
            let rating = if rank < 0 {
                format!("| {elo} (unranked) |")
            } else {
                format!("| {elo} (rank {rank}) |")
            };
            assert!(result.answer_markdown.contains(&rating), "{rating}");
        }
        let after = MatchSummary::from_slice(&result.replay).unwrap();
        assert_eq!(after.players[0].name, "Player 1");
        for (old, new) in before.players.iter().zip(&after.players) {
            assert_ne!(old.color, new.color);
        }
        let intro: Vec<_> = after.chat.iter().map(|c| c.message.as_str()).collect();
        assert_eq!(intro, guess_elo::DEFAULT_INTRO.lines().collect::<Vec<_>>());
    }

    #[test]
    fn it_rejects_a_file_that_is_not_a_replay() {
        let options = AnonymizeOptions {
            remove_chat: true,
            names: Names::Numbers,
            colors: Colors::Shuffled,
            seed: 1,
        };
        let err = anonymize_replay(b"not a replay", &options).unwrap_err();
        assert!(err.starts_with("not a readable replay"), "{err}");
    }
}
