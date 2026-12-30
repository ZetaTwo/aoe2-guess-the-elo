//! Prints the names of the heroes in AoE2:DE, one per line, sorted:
//!
//! ```sh
//! cargo run --release -- "/path/to/steamapps/common/AoE2DE" > ../../crates/guess-elo/src/heroes.txt
//! ```

use genieutils::common::UnitType;
use genieutils::DatFile;
use regex::Regex;
use std::collections::{BTreeSet, HashMap};
use std::error::Error;
use std::path::Path;

const DAT: &str = "resources/_common/dat/empires2_x2_p1.dat";
/// The base game's strings and those of Chronicles.
const STRINGS: [&str; 2] = [
    "resources/en/strings/key-value/key-value-strings-utf8.txt",
    "resources/en/strings/key-value/key-value-paphos-strings-utf8.txt",
];

/// Units with the hero flag that are not a named character, or are another version of one.
const SKIPPED: &[&str] = &[
    // Titles and generic units
    "Archbishop",
    "Archer of the Eyes",
    "Armored Elephant",
    "Crusader Knight",
    "Cuman Chief",
    "Emperor in a Barrel",
    "Emperor in a Litter",
    "Envoy",
    "Frankish Paladin",
    "Hunting Wolf",
    "Imam",
    "Khan",
    "King",
    "Master of the Templar",
    "Merchant",
    "Mounted Samurai",
    "Norse Chieftain",
    "Polemarch",
    "Queen",
    "Rabid Wolf",
    "Saboteur",
    "Scythian Scout",
    "Scythian Wild Woman",
    "Shah",
    "Siege Elephant",
    "Sosso Guard",
    "Sunda Royal Fighter",
    "Thracian Chieftain",
    // Vehicles
    "Abraha Elephant",
    "Dreki",
    "Ox Cart",
    "Ox Wagon",
    "The Middlebrook",
    // Other versions of a listed hero
    "El Cid Campeador",
    "Harald",
    "Ismail",
    "Joan the Maid",
    "Princess Yodit",
    "Prithvi",
    "Themistocles, Warship",
    "Young Babur",
    "Young Jadwiga",
];

/// Parses lines like `5623 "Charlemagne"`. The first of several strings with the same id wins.
fn read_strings(game: &Path) -> Result<HashMap<i32, String>, Box<dyn Error>> {
    let line = Regex::new(r#"(?m)^\s*(\d+)\s+"([^"]*)""#)?;
    let mut strings = HashMap::new();
    for file in STRINGS {
        let path = game.join(file);
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        for captures in line.captures_iter(&text) {
            strings
                .entry(captures[1].parse()?)
                .or_insert_with(|| captures[2].to_string());
        }
    }
    Ok(strings)
}

fn hero_names(datfile: &DatFile, strings: &HashMap<i32, String>) -> BTreeSet<String> {
    datfile
        .master_players
        .iter()
        .flat_map(|civ| civ.master_objects.iter().flatten())
        // Buildings can have the hero flag too
        .filter(|unit| unit.master_type == UnitType::TribeCombat)
        .filter(|unit| unit.tribe_combat.as_ref().is_some_and(|c| c.hero_flag != 0))
        .filter_map(|unit| strings.get(&unit.string_id))
        // "Cao Cao (Campaign)", "Alexander (Dismounted)"
        .map(|name| name.split(" (").next().unwrap_or(name).trim().to_string())
        .filter(|name| !name.is_empty())
        .collect()
}

fn main() -> Result<(), Box<dyn Error>> {
    let game = std::env::args_os()
        .nth(1)
        .ok_or("usage: hero-names <AoE2DE directory>")?;
    let game = Path::new(&game);
    let dat = game.join(DAT);
    let data = std::fs::read(&dat).map_err(|e| format!("{}: {e}", dat.display()))?;
    let datfile = DatFile::parse_compressed(&data).map_err(|e| e.to_string())?;

    let mut names = hero_names(&datfile, &read_strings(game)?);
    for skipped in SKIPPED {
        if !names.remove(*skipped) {
            eprintln!("warning: no hero is named {skipped:?}, remove it from SKIPPED");
        }
    }
    for name in &names {
        println!("{name}");
    }
    eprintln!("{} heroes", names.len());
    Ok(())
}
