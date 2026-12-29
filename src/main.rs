use std::env;
use std::fs::File;
use std::io::{self, BufReader};
use std::process::ExitCode;

use log_summary::{summarize, Summary};

const TOP_ERRORS: usize = 5;

fn read_log(path: &str) -> io::Result<Summary> {
    if path == "-" {
        summarize(io::stdin().lock())
    } else {
        summarize(BufReader::new(File::open(path)?))
    }
}

fn print_summary(summary: &Summary) {
    println!("Lines:    {}", summary.lines);
    println!("Errors:   {}", summary.errors);
    println!("Warnings: {}", summary.warnings);
    println!("Info:     {}", summary.infos);
    println!("Debug:    {}", summary.debugs);
    println!("Other:    {}", summary.other);

    let top = summary.top_errors(TOP_ERRORS);
    if !top.is_empty() {
        println!("\nMost repeated errors:");
        for (message, count) in top {
            println!("{:>6} x {}", count, message);
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() != 1 {
        eprintln!("Usage: log-summary <log file>   (use - to read from standard input)");
        return ExitCode::from(2);
    }
    match read_log(&args[0]) {
        Ok(summary) => {
            print_summary(&summary);
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Cannot read {}: {}", args[0], error);
            ExitCode::from(2)
        }
    }
}
