use std::{env, fs, process};
use std::error::Error;

/// A program that takes all files in a given directory and displays their metadata in an easy format
/// @todo: read: https://doc.rust-lang.org/std/fs/struct.Metadata.html

fn main() {
    let args: Vec<String> = env::args().collect();
    let config = Config::build(&args).unwrap_or_else(|err| {
        println!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    if let Err(e) = run(config) {
        println!("Application error: {e}");
        process::exit(1);
    }
}

fn run(config: Config) -> Result<(), Box<dyn Error>> {
    for entry in fs::read_dir(config.directory)? {
        let entry = entry?;
        let path = entry.path();

        // Complain if provided arg is not a file
        if !path.is_file() {
            return Err(format!("{:?} is not a file", path).into());
        }

        // else if path.is_dir() && recursive && current_level < 2 {
        // }

        let metadata = fs::metadata(&path)?;
        println!("File size: {} bytes", metadata.len());
        println!("Is a file: {}", metadata.is_file());
        println!("Is a directory: {}", metadata.is_dir());
        println!("Read-only: {}", metadata.permissions().readonly());
        if let Ok(modified) = metadata.modified() {
            println!("Last modified: {:?}", modified);
        }
    }

    Ok(())
}

struct Config {
    directory: String,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 2 {
            return Err("Not enough arguments");
        }

        Ok(Config {
            directory: String::from(&args[1]),
        })
    }
}