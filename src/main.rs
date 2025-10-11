use matroska_demuxer::{MatroskaFile, TrackType};
use std::ffi::OsString;
use std::fs::File;
use std::path::Path;
use std::process::ExitCode;

const SETUMEI: &str = "\
assgrep v0.0.1 by hikari_no_yume (2025).

Ths is a grep-like tool for searching the subtitle text in video files,
specifically those encoded in (Advanced) Substation Alpha (.ass/.ssa) format
within a Matroska (.mkv) container.
";

const USAGE: &str = "\
Usage:
    assgrep [OPTION]... PATTERNS FILE...

Example:
    assgrep -r 'more real than the real thing' D:\\Anime\\Nisemonogatari
";

const USAGE_HINT: &str = "\
Try 'assgrep --help' for more information.
";

const OPTIONS: &str = "\
Options:
    --help
        Display this help text again.

    -r, --recursive
        Where one of the FILE arguments is a directory, search each file within
        it, recursing for any directories within. Without this option, passing
        directory arguments is an error, per tradition for command-line tools.
";

fn main() -> ExitCode {
    // Use the OsString args iterator, because expecting Windows users with
    // large anime collections to never have weird broken Unicode in their
    // filenames would be cruel.
    let args = std::env::args_os().skip(1); // skip argv[0] (bin filename)

    let mut pattern = None::<String>;
    let mut files = Vec::<OsString>::new();
    let mut recursive = false;

    for arg in args {
        if arg == "--help" {
            eprintln!("{SETUMEI}");
            eprintln!("{USAGE}");
            eprintln!("{OPTIONS}");
            return ExitCode::SUCCESS;
        } else if arg == "-r" || arg == "--recursive" {
            recursive = true;
        } else if arg.as_encoded_bytes().starts_with(b"-") {
            eprintln!("assgrep: Unrecognized option: {:?}", arg);
            return ExitCode::FAILURE;
        } else if pattern.is_none() {
            match arg.into_string() {
                Ok(string) => pattern = Some(string),
                Err(os_string) => {
                    eprintln!("assgrep: Invalid pattern (non-Unicode): {:?}", os_string);
                    return ExitCode::FAILURE;
                }
            }
        } else {
            files.push(arg);
        }
    }

    if pattern.is_none() {
        eprintln!("assgrep: No pattern specified.");
        eprintln!();
        eprintln!("{USAGE}");
        eprintln!("{USAGE_HINT}");
        return ExitCode::FAILURE;
    }

    if files.is_empty() {
        eprintln!("assgrep: No files/directories specified.");
        eprintln!();
        eprintln!("{USAGE}");
        eprintln!("{USAGE_HINT}");
        return ExitCode::FAILURE;
    }

    if !recursive {
        // Per tradition.
        for file in files.iter() {
            let path = Path::new(&file);
            if path.is_dir() {
                eprintln!("assgrep: {}: Is a directory", path.display());
                return ExitCode::FAILURE;
            }
        }
    }

    for file in files {
        let path = Path::new(&file);
        if path.is_dir() && recursive {
            todo!("recursion");
        }

        let file = match File::open(path) {
            Ok(file) => file,
            Err(e) => {
                eprintln!("assgrep: {}: {}", path.display(), e);
                continue;
            }
        };

        let file = match MatroskaFile::open(file) {
            Ok(file) => file,
            Err(e) => {
                // TODO: better error message when the file has the wrong format
                eprintln!("assgrep: {}: {}", path.display(), e);
                continue;
            }
        };

        // FIXME: actually grep subtitle tracks and don't print the path unless
        //        we find something
        println!("{}:", path.display());
        for track in file.tracks() {
            if track.track_type() != TrackType::Subtitle {
                continue;
            }
            println!(
                // TODO: Display additional track metadata.
                "- Track {}, language {}",
                track.track_number(),
                // FIXME: Why can't matroska_demuxer find the language tag
                //        sometimes?!
                track
                    .language_bcp47()
                    .or_else(|| track.language())
                    .unwrap_or("(unspecified)")
            );
        }
    }

    ExitCode::SUCCESS
}
