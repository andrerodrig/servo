use walkdir::WalkDir;
use rayon::prelude::*;
use std::path::{Path, PathBuf};
use indicatif::{ProgressBar, ProgressStyle};

use crate::searcher::file_contains_pattern;

pub fn find_files_by_pattern(root: &Path, pattern: &str) -> Vec<PathBuf> {
    let total_files = WalkDir::new(root).into_iter().flatten()
    .filter(|e| e.file_type().is_file()).count();

    let pb = ProgressBar::new(total_files as u64);

    pb.set_style(ProgressStyle::with_template("[{elapsed_precise}] {bar:40.cyan/blue}] {pos}/{len} ({percent}%)").unwrap());

    let results = WalkDir::new(root).into_iter().par_bridge()
        .flatten()
        .filter(|entry| entry.file_type().is_file())
        .filter(|entry| {
            pb.inc(1); // Progress bar increment.
            file_contains_pattern(entry.path(), pattern)
        })
        .map(|entry| entry.into_path())
        .collect();

    pb.finish_with_message("Done!");

    results
}


#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{File, create_dir_all};
    use std::io::Write;
    use std::env;

    #[test]
    fn finds_only_files_with_pattern() {
        let tmp_dir = env::temp_dir().join("test_dir");
        create_dir_all(&tmp_dir).unwrap();


        let file1 = tmp_dir.join("a.txt");
        let file2 = tmp_dir.join("b.txt");

        writeln!(File::create(&file1).unwrap(), "pass here").unwrap();
        writeln!(File::create(&file2).unwrap(), "Test something").unwrap();


        let results = find_files_by_pattern(&tmp_dir, "pass");
        assert_eq!(results.len(), 1);
        assert!(results.contains(&file1));
    }
}