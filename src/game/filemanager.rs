// FileManager.rs //

use std::{fs, env, path::Path};

use owo_colors::OwoColorize;

pub fn load_file(file_path: &Path) -> String {
    let exe_path = env::current_exe()
        .expect("Unable to get executable path");

    let exe_dir = exe_path.parent()
        .expect("Unable to get executable directory");

    let file_path = exe_dir.join(file_path);

    match fs::read_to_string(file_path) {
        Ok(value) => value,
        Err(error) => {
            println!("{0}: {error}", "Unable to read file".red());
            "Error! Nothing to return!".to_string()
        }
    }
}