//! Toolbox binary: thin shell over the day30 core.
//! Load `tasks.txt`, run one command, print, save, exit code.

use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let path = Path::new("tasks.txt");
    let mut tasks = match day30::load_tasks(path) {
        Ok(tasks) => tasks,
        Err(error) => {
            eprintln!("error: cannot read tasks.txt: {error}");
            return ExitCode::from(1);
        }
    };
    match day30::run(&mut tasks, &arg_refs) {
        Ok(text) => {
            println!("{text}");
            if let Err(error) = day30::save_tasks(path, &tasks) {
                eprintln!("error: cannot save tasks.txt: {error}");
                return ExitCode::from(1);
            }
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}
