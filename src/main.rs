use std::process::ExitCode;

fn main() -> ExitCode {
    println!("\nQuendor Z-Machine Interpreter\n");

    let Some(path) = std::env::args().nth(1) else {
        eprintln!("usage: quendor <story-file>");
        return ExitCode::from(2);
    };

    let story: Vec<u8> = match std::fs::read(&path) {
        Ok(story) => story,
        Err(error) => {
            eprintln!("quendor: {path}: {error}");
            return ExitCode::FAILURE;
        }
    };

    match quendor::version(&story) {
        Ok(version) => {
            println!("{path}: version {version}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("quendor: {path}: {error}");
            ExitCode::FAILURE
        }
    }
}
