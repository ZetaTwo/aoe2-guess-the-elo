//! Checks a written rec for anything that identified the players.

use crate::Originals;
use flate2::read::DeflateDecoder;
use regex::bytes::{Regex, RegexBuilder};
use std::io::Read;

/// An original value still found in a rec.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Leak {
    /// What was found, such as `name "Kamlesh"`.
    pub what: String,
    /// Where: `chapter 0 header` or `chapter 0 operations`.
    pub place: String,
    pub count: usize,
}

fn searcher(needle: &[u8], ignore_case: bool) -> Regex {
    let pattern: String = needle.iter().map(|b| format!("\\x{b:02x}")).collect();
    RegexBuilder::new(&pattern)
        .case_insensitive(ignore_case)
        .unicode(false)
        .build()
        .expect("escaped bytes form a valid regex")
}

/// The inflated header and the operation bytes of each chapter.
fn sections(rec: &[u8]) -> std::io::Result<Vec<(String, Vec<u8>)>> {
    let word = |pos: usize| -> std::io::Result<usize> {
        rec.get(pos..pos + 4)
            .map(|b| u32::from_le_bytes(b.try_into().unwrap()) as usize)
            .ok_or_else(|| std::io::ErrorKind::UnexpectedEof.into())
    };
    let mut sections = Vec::new();
    let mut pos = 0;
    for chapter in 0.. {
        let (header_end, next) = (word(pos)?, word(pos + 4)?);
        let end = if next == 0 { rec.len() } else { next };
        let compressed = rec
            .get(pos + 8..header_end)
            .ok_or(std::io::ErrorKind::UnexpectedEof)?;
        let mut header = Vec::new();
        DeflateDecoder::new(compressed).read_to_end(&mut header)?;
        let operations = rec
            .get(header_end..end)
            .ok_or(std::io::ErrorKind::UnexpectedEof)?;
        sections.push((format!("chapter {chapter} header"), header));
        sections.push((format!("chapter {chapter} operations"), operations.to_vec()));
        if next == 0 {
            break;
        }
        pos = next;
    }
    Ok(sections)
}

/// Searches a rec's inflated headers and operations for the original names (ignoring
/// ASCII case), profile ids (as 8-byte integers and as decimal text), lobby texts and GUIDs.
pub fn find_leaks(rec: &[u8], originals: &Originals) -> std::io::Result<Vec<Leak>> {
    let mut needles: Vec<(String, Vec<u8>, bool)> = Vec::new();
    for name in &originals.names {
        needles.push((format!("name {name:?}"), name.as_bytes().to_vec(), true));
    }
    for id in &originals.profile_ids {
        needles.push((format!("profile id {id}"), id.to_le_bytes().to_vec(), false));
        needles.push((
            format!("profile id {id} (text)"),
            id.to_string().into_bytes(),
            false,
        ));
    }
    for text in &originals.texts {
        needles.push((format!("text {text:?}"), text.as_bytes().to_vec(), false));
    }
    for guid in &originals.guids {
        needles.push((format!("guid {guid:02x?}"), guid.to_vec(), false));
    }
    let searchers: Vec<(String, Regex)> = needles
        .into_iter()
        .filter(|(_, needle, _)| !needle.is_empty())
        .map(|(what, needle, ignore_case)| (what, searcher(&needle, ignore_case)))
        .collect();
    let mut leaks = Vec::new();
    for (place, bytes) in sections(rec)? {
        for (what, searcher) in &searchers {
            let count = searcher.find_iter(&bytes).count();
            if count > 0 {
                leaks.push(Leak {
                    what: what.clone(),
                    place: place.clone(),
                    count,
                });
            }
        }
    }
    Ok(leaks)
}
