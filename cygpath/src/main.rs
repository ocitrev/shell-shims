fn main() {
    const TARGET: &str = "C:\\Program Files\\Git\\usr\\bin\\cygpath.exe";

    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = std::process::Command::new(TARGET).args(&args).status();

    match result {
        Ok(status) => {
            let exit_code = status.code().unwrap_or(1);
            std::process::exit(exit_code);
        }
        Err(e) => {
            eprintln!("Failed to launch '{}'. Error: {}", TARGET, e);
            std::process::exit(1);
        }
    }
}
