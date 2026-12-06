use std::process::ExitCode;

fn main() -> ExitCode {
    match rust_cripto::app::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("Error: {err}");
            ExitCode::FAILURE
        }
    }
}
