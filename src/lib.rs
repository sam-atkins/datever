mod owner;

use std::{error::Error, fs, os::unix::fs::MetadataExt, path::PathBuf};
extern crate clap;
use chrono::{DateTime, Local};
use clap::Parser;
use owner::Owner;
use tabular::{Row, Table};
use users::{get_group_by_gid, get_user_by_uid};

type CliResult<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Cli {
    /// Files and/or directories [default: .]
    paths: Vec<String>,

    /// Long listing
    #[arg(short, long)]
    long: bool,

    /// Show all files
    #[arg(short = 'a', long = "all")]
    show_hidden: bool,
}

#[derive(Debug)]
pub struct Config {
    pub paths: Vec<String>,
    pub long: bool,
    pub show_hidden: bool,
}

pub fn get_args() -> CliResult<Config> {
    let args = Cli::parse();
    let mut paths = args.paths;
    if paths.is_empty() {
        paths = vec![".".to_string()];
    }
    let long = args.long;
    let show_hidden = args.show_hidden;
    Ok(Config {
        paths,
        long,
        show_hidden,
    })
}

pub fn run(config: Config) -> CliResult<()> {
    let paths = find_files(&config.paths, config.show_hidden)?;
    if config.long {
        println!("{}", format_output(paths)?);
    } else {
        for path in paths {
            println!("{}", path.display());
        }
    }
    Ok(())
}
