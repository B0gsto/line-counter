use std::fs;
use std::path::Path;
fn line_counter_file(path: &Path) -> usize {
    let file_content = fs::read_to_string(path);
    match file_content {
        Ok(text) => {
            //Number of lines that are not empty
            text.lines().filter(|line| !line.trim().is_empty()).count()
        }
        Err(error) => {
            println!("{error}");
            0
        }
    }
}

fn iterate_thru_directory(dir_path: &Path) -> usize {
    let mut total_size = 0;

    match fs::read_dir(dir_path) {
        Ok(entries) => {
            for entry in entries.flatten() {
                let path_entry = entry.path();
                if path_entry.is_file() {
                    total_size += line_counter_file(&path_entry)
                } else {
                    total_size += iterate_thru_directory(&path_entry)
                }
            }
        }

        Err(error) => {
            println!("{error}");
        }
    }
    total_size
}

fn main() {
    let source_path = Path::new("src/main.rs");
    if source_path.is_file() {
        println!("{}", line_counter_file(source_path))
    } else {
        println!("{}", iterate_thru_directory(source_path))
    }
}
