use std::io::{self, BufRead};
fn main() {
    let stdin = io::stdin();
    let mut matched = 0usize;
    for line in stdin.lock().lines().map_while(Result::ok) {
        let trimmed = line.trim();
        if !trimmed.is_empty() && !trimmed.starts_with('#') && trimmed.len() <= 64 {
            matched += 1;
        }
    }
    println!("dotenv_files_ok={matched}");
}