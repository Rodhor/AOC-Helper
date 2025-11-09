use clap::Parser;
use std::fs;
use std::io::{self};

const START_YEAR: usize = 2015;
const MAX_DAYS: usize = 25;

/// Command-line options
#[derive(Parser, Debug)]
#[command(name = "aoc-reset")]
#[command(about = "Archive current Advent of Code challenge and generate a new starting point")]
struct Args {
    /// Perform a dry run (no files moved)
    #[arg(long)]
    dry_run: bool,

    /// Verbose output
    #[arg(short, long)]
    verbose: bool,
}

/// Determine next year/day folder based on existing structure
fn determine_next_challenge_state(base_dir: &str) -> io::Result<(usize, String)> {
    let current_year = match fs::read_dir(base_dir) {
        Ok(dir) => {
            let count = dir.count();
            if count == 0 {
                START_YEAR
            } else {
                START_YEAR + count - 1
            }
        }
        Err(_) => START_YEAR,
    };

    let current_day = match fs::read_dir(format!("{}/{}", base_dir, current_year)) {
        Ok(dir) => dir.count() + 1,
        Err(_) => 1,
    };

    let (year, day) = if current_day > MAX_DAYS {
        (current_year + 1, format!("{:02}", 1))
    } else {
        (current_year, format!("{:02}", current_day))
    };

    Ok((year, day))
}

/// Move files from src/ to the new completed folder
fn move_source_files(
    src_dir: &str,
    target_dir: &str,
    dry_run: bool,
    verbose: bool,
) -> io::Result<Vec<String>> {
    let mut moved_files = Vec::new();

    for entry in fs::read_dir(src_dir)? {
        let entry = entry?;
        if entry.file_type()?.is_file() {
            let file_name = entry.file_name().to_string_lossy().to_string();
            let path = entry.path();
            if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                if matches!(ext, "txt" | "rs") {
                    let dest = format!("{}/{}", target_dir, file_name);
                    if !dry_run {
                        fs::rename(&path, &dest)?;
                    }
                    moved_files.push(file_name.clone());
                    if verbose {
                        println!("Moved {}", file_name);
                    }
                }
            }
        }
    }

    Ok(moved_files)
}

/// Create new input files and a fresh main.rs
fn create_new_main(dry_run: bool, verbose: bool) -> io::Result<()> {
    if !dry_run {
        fs::write(
            "./src/input.txt",
            "Input file to test.\n\
             This file contains multiple lines.\n\
             Each line simulates real input data.\n\
             Example:\n\
             line 1: user_id=42\n\
             line 2: score=91\n\
             line 3: completed=true\n\
             End of file.\n",
        )?;

        fs::write(
            "./src/input_test.txt",
            "Test input file for debugging.\n\
             Used to verify read logic.\n\
             Contains example lines:\n\
             A\n\
             B\n\
             C\n\
             Done.\n",
        )?;
    }

    let code = r#"use std::fs;

fn main() {
    let test_input = read_test_input();
    println!("{}", test_input);

    let actual_input = read_input();
    println!("{}", actual_input);

    for line in test_input.lines() {
        println!("{}", line);
    }

    for line in actual_input.lines() {
        println!("{}", line);
    }
}

fn read_test_input() -> String {
    fs::read_to_string("./src/input_test.txt").expect("Missing test input file")
}

fn read_input() -> String {
    fs::read_to_string("./src/input.txt").expect("Missing input file")
}
"#;

    if !dry_run {
        fs::write("./src/main.rs", code)?;
    }

    if verbose {
        println!("Created new main.rs and input files");
    }

    Ok(())
}

fn main() -> io::Result<()> {
    let args = Args::parse();
    const BASEDIRCOMPLETED: &str = "completed";
    const BASEDIRSRC: &str = "src";

    let (year, day) = determine_next_challenge_state(BASEDIRCOMPLETED)?;
    let target_path = format!("{}/{}/{}", BASEDIRCOMPLETED, year, day);

    fs::create_dir_all(&target_path)?;
    if args.verbose {
        println!("Target directory: {}", target_path);
    }

    let moved_files = move_source_files(BASEDIRSRC, &target_path, args.dry_run, args.verbose)?;

    if args.verbose || args.dry_run {
        println!("\nFiles moved:");
        for file in &moved_files {
            println!(" - {}", file);
        }
    }

    create_new_main(args.dry_run, args.verbose)?;

    if args.dry_run {
        println!("\nDry run complete — no files were modified.");
    } else {
        println!("\nReset complete — ready for the next challenge.");
    }

    Ok(())
}
