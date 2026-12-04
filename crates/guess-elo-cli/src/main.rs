use aoe2rec::summary::MatchSummary;
use aoe2rec::Savegame;
use clap::{Parser, Subcommand};
use guess_elo::{
    anonymize, find_leaks, originals, Options, ProfileIds, Steps, DEFAULT_INTRO, DEFAULT_PLAYED_AT,
};
use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Parser)]
#[command(about = "Anonymize AoE2:DE recorded games for Guess the Elo")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Anonymize a rec and write the real ratings to an answer file.
    Anonymize {
        input: PathBuf,
        #[arg(short, long)]
        output: PathBuf,
        /// The answer file (default: <output>.answer.json).
        #[arg(long)]
        answer: Option<PathBuf>,
        /// Keep the chat, with the player names replaced.
        #[arg(long)]
        keep_chat: bool,
        /// Do not add an introductory chat message.
        #[arg(long, conflicts_with = "intro")]
        no_intro: bool,
        /// The introductory chat message; one chat message per line.
        #[arg(long)]
        intro: Option<String>,
        /// Write the intro as one message with embedded newlines (to test in the game).
        #[arg(long, hide = true)]
        intro_multiline: bool,
        /// The player who sends the intro (0 = gaia).
        #[arg(long, default_value_t = 0)]
        intro_sender: u32,
        /// Profile ids for the human players: `empty` (-1), `pros` (known players' profiles)
        /// or a comma-separated list, where player N gets the Nth id.
        #[arg(long, default_value = "empty", value_parser = parse_profile_ids)]
        profile_ids: ProfileIds,
        /// The played-at time to write (RFC 3339; default 2020-01-01T00:00:00Z).
        #[arg(long, value_parser = parse_time)]
        played_at: Option<u32>,
        /// Seed for the random lobby GUIDs (default: from the clock).
        #[arg(long)]
        seed: Option<u64>,
    },
    /// Write one rec per edit, to find an edit that breaks playback in the game:
    /// `00-roundtrip` (no edits, only read and written back), each edit alone, and `99-all`.
    Bisect {
        input: PathBuf,
        /// The directory to write the recs to.
        dir: PathBuf,
    },
    /// Print a rec's match summary as JSON.
    Summary { rec: PathBuf },
    /// Check an anonymized rec for anything identifying left from the original.
    Check {
        original: PathBuf,
        anonymized: PathBuf,
    },
}

fn parse_profile_ids(value: &str) -> Result<ProfileIds, String> {
    match value {
        "empty" => return Ok(ProfileIds::Empty),
        "pros" => return Ok(ProfileIds::pros()),
        _ => {}
    }
    value
        .split(',')
        .map(|id| id.trim().parse::<i64>().map_err(|e| format!("{id:?}: {e}")))
        .collect::<Result<_, _>>()
        .map(ProfileIds::List)
}

fn parse_time(value: &str) -> Result<u32, String> {
    let time = chrono::DateTime::parse_from_rfc3339(value).map_err(|e| e.to_string())?;
    u32::try_from(time.timestamp()).map_err(|_| "time out of range".to_string())
}

fn clock_seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64)
}

/// Prints the leaks of `rec` and returns whether there were none.
fn check(original: &Savegame, rec: &[u8]) -> Result<bool, Box<dyn Error>> {
    let leaks = find_leaks(rec, &originals(original))?;
    for leak in &leaks {
        eprintln!("leak: {} in {} ({}×)", leak.what, leak.place, leak.count);
    }
    Ok(leaks.is_empty())
}

fn default_answer_path(output: &Path) -> PathBuf {
    let mut name = output.as_os_str().to_owned();
    name.push(".answer.json");
    name.into()
}

fn run(cli: Cli) -> Result<bool, Box<dyn Error>> {
    match cli.command {
        Command::Anonymize {
            input,
            output,
            answer,
            keep_chat,
            no_intro,
            intro,
            intro_multiline,
            intro_sender,
            profile_ids,
            played_at,
            seed,
        } => {
            let original = Savegame::from_file(&input)?;
            let mut save = original.clone();
            let options = Options {
                remove_chat: !keep_chat,
                intro_message: (!no_intro)
                    .then(|| intro.unwrap_or_else(|| DEFAULT_INTRO.to_string())),
                intro_multiline,
                intro_sender,
                profile_ids,
                played_at: played_at.unwrap_or(DEFAULT_PLAYED_AT),
                seed: seed.unwrap_or_else(clock_seed),
                steps: Steps::ALL,
            };
            let result = anonymize(&mut save, &options)?;
            let bytes = save.to_bytes()?;
            Savegame::from_slice(&bytes).map_err(|e| format!("the output does not parse: {e}"))?;
            let clean = check(&original, &bytes)?;
            std::fs::write(&output, &bytes)?;
            let answer = answer.unwrap_or_else(|| default_answer_path(&output));
            std::fs::write(&answer, serde_json::to_string_pretty(&result)? + "\n")?;
            eprintln!("wrote {} and {}", output.display(), answer.display());
            Ok(clean)
        }
        Command::Bisect { input, dir } => {
            let original = Savegame::from_file(&input)?;
            std::fs::create_dir_all(&dir)?;
            let stem = input.file_stem().unwrap_or_default().to_string_lossy();
            let mut variants = vec![("00-roundtrip".to_string(), Steps::NONE, true)];
            for (index, (name, steps)) in Steps::each().into_iter().enumerate() {
                variants.push((format!("{:02}-{name}", index + 1), steps, true));
            }
            let chat = Steps::each()
                .into_iter()
                .find(|(n, _)| *n == "chat")
                .unwrap()
                .1;
            variants.push(("10-chat-replace".to_string(), chat, false));
            variants.push(("99-all".to_string(), Steps::ALL, true));
            for (name, steps, remove_chat) in variants {
                let mut save = original.clone();
                let options = Options {
                    remove_chat,
                    steps,
                    seed: 1,
                    ..Options::default()
                };
                anonymize(&mut save, &options)?;
                let path = dir.join(format!("{name}-{stem}.aoe2record"));
                std::fs::write(&path, save.to_bytes()?)?;
                eprintln!("wrote {}", path.display());
            }
            Ok(true)
        }
        Command::Summary { rec } => {
            let summary = MatchSummary::from_slice(&std::fs::read(rec)?)?;
            println!("{}", serde_json::to_string_pretty(&summary)?);
            Ok(true)
        }
        Command::Check {
            original,
            anonymized,
        } => {
            let clean = check(
                &Savegame::from_file(&original)?,
                &std::fs::read(anonymized)?,
            )?;
            if clean {
                eprintln!("no leaks");
            }
            Ok(clean)
        }
    }
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(2),
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}
