use crate::utilities::utils::config_dir;
use chrono::Local;
use std::fs::OpenOptions;
use std::io::Write;

pub fn deblogger(message: impl AsRef<str>) {
    let time = Local::now().format("%Y-%m-%d %H:%M:%S");
    let message = message.as_ref();
    let formatted_message = format!("[{}] {}", time, message);
    println!("{}", formatted_message);
    log(formatted_message)
}

pub fn deblogger_fatal(message: impl AsRef<str>, error: impl std::fmt::Display) -> ! {
    deblogger(format!("FATAL: {} -> {}", message.as_ref(), error));
    std::process::exit(1);
}

fn log(data: String) {
    let mut file = OpenOptions::new()
        .append(true)
        .create(true)
        .open(config_dir().join("log"))
        .expect("Error");

    writeln!(file, "{}", data).expect("Error")
}
