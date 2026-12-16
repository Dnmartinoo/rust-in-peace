pub struct LogServices;
use std::fs::OpenOptions;
use std::io::Write;

impl LogServices {}

pub fn log(input: String) {
    let now = chrono::Local::now();
    let message = format!("[{}] {}", now.format("%d-%m-%Y %H:%M:%S"), input);
    println!("{}", message);

    if let Err(e) = write_to_log(&message) {
        eprintln!("Failed to write to log file: {}", e);
    }
}

fn write_to_log(text: &str) -> std::io::Result<()> {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("backend.log")?;

    writeln!(file, "{}", text)?;
    Ok(())
}