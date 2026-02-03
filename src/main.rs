mod scanner;
mod searcher;

use clap::Parser;
use std::path::{Path, PathBuf};
use scanner::find_files_by_pattern;


#[derive(Parser, Debug)]
#[command(name = "servo")]
#[command(about = "Fast parallel pattern searcher through the filesystem.", long_about = None)]
struct Args {
    pattern: String,
    root: PathBuf,
}

fn main() {
    let args = Args::parse();
    let mut results = find_files_by_pattern(Path::new(&args.root), &args.pattern);
    results.sort();

    for file in &results {
        println!("{}", file.display());
    }

    println!("\nFound {} files.", results.len());
    println!("------------------------------------------------------------------------------------")
}
