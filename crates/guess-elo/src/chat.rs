//! The chat: in-game chat operations and the lobby chat saved in the header.

use crate::Error;
use aoe2rec::{ChatOperation, ChatText, Operation, Savegame};
use regex::bytes::{Regex, RegexBuilder};
use std::borrow::Cow;

/// Drops every chat operation and the header's lobby chat.
pub(crate) fn remove(save: &mut Savegame) {
    aoe2rec_edit::remove_chat(save);
    for chapter in &mut save.chapters {
        chapter.header.world.chats.clear();
    }
}

/// Replaces names, ignoring case. `replacements` is longest name first.
struct Replacer<'a> {
    regex: Regex,
    replacements: &'a [(String, String)],
}

impl<'a> Replacer<'a> {
    fn new(replacements: &'a [(String, String)]) -> Option<Self> {
        if replacements.is_empty() {
            return None;
        }
        let pattern = replacements
            .iter()
            .map(|(name, _)| regex::escape(name))
            .collect::<Vec<_>>()
            .join("|");
        let regex = RegexBuilder::new(&pattern)
            .case_insensitive(true)
            .build()
            .expect("escaped names form a valid regex");
        Some(Self {
            regex,
            replacements,
        })
    }

    fn replace<'t>(&self, text: &'t [u8]) -> Cow<'t, [u8]> {
        self.regex
            .replace_all(text, |caps: &regex::bytes::Captures| {
                let found = String::from_utf8_lossy(&caps[0]).to_lowercase();
                self.replacements
                    .iter()
                    .find(|(name, _)| name.to_lowercase() == found)
                    .map_or_else(|| caps[0].to_vec(), |(_, r)| r.as_bytes().to_vec())
            })
    }

    fn replace_str(&self, text: &str) -> String {
        String::from_utf8_lossy(&self.replace(text.as_bytes())).into_owned()
    }
}

/// The chat JSON with the names replaced in its text fields; the raw bytes with the names
/// replaced when it is not JSON.
fn replace_in_message(replacer: &Replacer, bytes: &[u8]) -> Vec<u8> {
    let Ok(serde_json::Value::Object(mut message)) = serde_json::from_slice(bytes) else {
        return replacer.replace(bytes).into_owned();
    };
    for value in message.values_mut() {
        if let serde_json::Value::String(text) = value {
            *text = replacer.replace_str(text);
        }
    }
    serde_json::to_vec(&message).expect("a JSON object serializes")
}

/// Replaces the human players' names in the chat with `Player N`.
pub(crate) fn replace_names(save: &mut Savegame, replacements: &[(String, String)]) {
    let Some(replacer) = Replacer::new(replacements) else {
        return;
    };
    for chapter in &mut save.chapters {
        for chat in &mut chapter.header.world.chats {
            chat.chat_str = replacer.replace(&chat.chat_str).into_owned();
        }
        for op in &mut chapter.operations {
            if let Operation::Chat(chat) = op {
                chat.text.bytes = replace_in_message(&replacer, &chat.text.bytes);
            }
        }
    }
}

/// A notice: the game shows `messageAGP`, and without a leading `@#<player>` colour code it
/// shows it in the box at the top with the game's own notices, not in the chat. Messages with
/// an empty `messageAGP` (the copy of the chat at the start of a rec) are not shown.
///
/// From gaia, this shape works on the statistics screen; gaia chat as `@#0<text>` without
/// `destinationMap` crashed it (which of the two differences matters is not known).
fn chat_operation(text: &str, player: u32) -> Operation {
    let message = serde_json::json!({
        "player": player,
        "channel": 0,
        "message": text,
        "tauntNumber": -1,
        "messageAGP": text,
        "destinationMap": 1020,
    });
    Operation::Chat(Box::new(ChatOperation {
        channel: -1,
        text: ChatText::from(message.to_string()),
    }))
}

/// Inserts the intro as chat messages in the first tick of the first chapter that is
/// `crate::INTRO_DELAY_MS` in (the last tick of a shorter one), after its other operations and before
/// its chat: one message per non-blank line, or one message holding the whole text when
/// `multiline`.
pub(crate) fn add_intro(
    save: &mut Savegame,
    intro: &str,
    multiline: bool,
    sender: u32,
) -> Result<(), Error> {
    let operations = &mut save.chapters[0].operations;
    let mut elapsed = 0u32;
    let mut sync = None;
    for (index, op) in operations.iter().enumerate() {
        if let Operation::Sync { time_increment } = op {
            sync = Some(index);
            elapsed = elapsed.saturating_add(*time_increment);
            if elapsed >= crate::INTRO_DELAY_MS {
                break;
            }
        }
    }
    let sync = sync.ok_or(Error::NoSync)?;
    // Within a tick, chat comes after everything else (sync, checkpoint, viewlock, actions);
    // the game stops a replay at chat placed before any of them.
    let tick_end = operations[sync + 1..]
        .iter()
        .position(|op| matches!(op, Operation::Sync { .. } | Operation::EndOfReplay))
        .map_or(operations.len(), |offset| sync + 1 + offset);
    let position = operations[..tick_end]
        .iter()
        .rposition(|op| !matches!(op, Operation::Chat(_)))
        .map_or(tick_end, |last| last + 1);
    let messages: Vec<Operation> = if multiline {
        vec![chat_operation(intro, sender)]
    } else {
        intro
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(|line| chat_operation(line, sender))
            .collect()
    };
    operations.splice(position..position, messages);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_replaces_names_ignoring_case_longest_first() {
        let replacements = vec![
            ("Kamlesh2".to_string(), "Player 2".to_string()),
            ("Kamlesh".to_string(), "Player 1".to_string()),
        ];
        let replacer = Replacer::new(&replacements).unwrap();
        assert_eq!(
            replacer.replace(b"gg KAMLESH and kamlesh2"),
            &b"gg Player 1 and Player 2"[..]
        );
    }

    #[test]
    fn it_replaces_names_only_in_json_text() {
        let replacements = vec![("player".to_string(), "Player 1".to_string())];
        let replacer = Replacer::new(&replacements).unwrap();
        let out = replace_in_message(&replacer, br#"{"player":1,"message":"hi player"}"#);
        assert_eq!(out, br#"{"player":1,"message":"hi Player 1"}"#);
    }
}
