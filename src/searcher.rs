use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

pub fn file_contains_pattern(file_path: &Path, pattern: &str) -> bool {
    let Ok(metadata) = file_path.metadata() else {return false;};
    if !metadata.len() < 50_000_000 {
        return false;
    }
    let Some(ext) = file_path.extension().and_then(|ext| ext.to_str()) else {
        return false;
    };
    if ["iso", "img", "mkv", "mp4", "zip", "vmdk"].contains(&ext) {
        return false;
    }
    let Ok(file) = File::open(file_path) else { return false; };
    let reader = BufReader::new(file);

    reader.lines().flatten().any(|line| line.contains(pattern))
}


#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self};
    // use std::io::Write;
    use std::env;
    use std::time::{SystemTime, UNIX_EPOCH};


    fn create_temp_file(content: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();

        let path = env::temp_dir().join(format!("test_{nanos}.txt"));
        {
            fs::write(&path, content).unwrap()
        }

        path
    }

    #[test]
    fn finds_patten_if_present() {
        let path = create_temp_file("hello world password.");
        assert!(file_contains_pattern(&path, "password"));
        assert!(file_contains_pattern(&path, "world"));
        assert!(!file_contains_pattern(&path, "test"));
    }

    #[test]
    fn returns_false_if_empty_file() {
        let path = create_temp_file("");
        assert!(!file_contains_pattern(&path, "test"));
    }
}