//! Manual checks of DMX-12 (`specs/001-DMX-12-venue-model/quickstart.md`).
//!
//! ```text
//! cargo run -p venue --example venue_check -- import <v1 file>
//! cargo run -p venue --example venue_check -- save <v1 file> <folder>
//! cargo run -p venue --example venue_check -- compare <folder> <v1 file>
//! ```
//!
//! `import` prints the report of the v1 import (SC-001). `save` imports the v1 file and saves it as
//! a venue folder. `compare` loads a venue folder, imports the v1 file again and fails when the two
//! venues differ or the load gives a problem the import does not (SC-007).

use std::error::Error;
use std::path::Path;
use std::process::ExitCode;

use venue::{ImportReport, Venue, import_v1, load, save};

const USAGE: &str =
    "usage: venue_check import <v1 file> | save <v1 file> <folder> | compare <folder> <v1 file>";

fn main() -> ExitCode {
    // nosemgrep: opengrep.rules.open.rust.lang.security.args -- E-003
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args.as_slice() {
        ["import", file] => run_import(Path::new(file)),
        ["save", file, folder] => run_save(Path::new(file), Path::new(folder)),
        ["compare", folder, file] => run_compare(Path::new(folder), Path::new(file)),
        _ => Err(USAGE.into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("venue_check: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run_import(file: &Path) -> Result<(), Box<dyn Error>> {
    let (venue, report) = import_v1(file)?;
    print_summary(&venue);
    print_report(&report);
    print_problems(&venue);
    Ok(())
}

fn run_save(file: &Path, folder: &Path) -> Result<(), Box<dyn Error>> {
    let (venue, _) = import_v1(file)?;
    save(&venue, folder)?;
    print_summary(&venue);
    println!("saved to {}", folder.display());
    Ok(())
}

fn run_compare(folder: &Path, file: &Path) -> Result<(), Box<dyn Error>> {
    let loaded = load(folder)?;
    let (imported, _) = import_v1(file)?;
    print_summary(&loaded);
    print_problems(&loaded);
    let extra: Vec<_> = loaded
        .problems()
        .iter()
        .filter(|p| !imported.problems().contains(p))
        .collect();
    if loaded.parts() != imported.parts() {
        return Err("the loaded venue differs from the import of the v1 file".into());
    }
    if !extra.is_empty() {
        return Err(format!(
            "the load gives {} problems the import does not",
            extra.len()
        )
        .into());
    }
    println!("equal: the loaded venue matches the import, no extra problems");
    Ok(())
}

fn print_summary(venue: &Venue) {
    let parts = venue.parts();
    println!(
        "venue {} \"{}\": {} profiles, {} fixtures, {} groups, room {}, {} zones",
        parts.id.as_str(),
        parts.name,
        parts.profiles.len(),
        parts.fixtures.len(),
        parts.groups.len(),
        if parts.room.is_some() { "yes" } else { "no" },
        parts.zones.as_ref().map_or(0, Vec::len),
    );
    for fixture in &parts.fixtures {
        println!(
            "  fixture {} at {}/{}: output {}",
            fixture.id.as_str(),
            fixture.address.universe,
            fixture.address.channel,
            if venue.has_output(&fixture.id) {
                "on"
            } else {
                "off"
            },
        );
    }
}

fn print_report(report: &ImportReport) {
    println!("skipped ({}):", report.skipped.len());
    for note in &report.skipped {
        println!("  {}: {}", note.path, note.text);
    }
    println!("guessed ({}):", report.guessed.len());
    for note in &report.guessed {
        println!("  {}: {}", note.path, note.text);
    }
}

fn print_problems(venue: &Venue) {
    println!("problems ({}):", venue.problems().len());
    for problem in venue.problems() {
        println!("  {problem}");
    }
}
