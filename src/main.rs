mod cli;
mod health;
mod server;

fn main() -> std::process::ExitCode {
    match cli::run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("malt: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}
