use ara1759::grafico::grafico_svg;
use ara1759::nucleo::{analyze, demo_input, parse_input, Report};
use ara1759::web::serve;
use std::process::ExitCode;

fn print_report(r: &Report) {
    let parts: Vec<String> = r.metrics.iter().map(|(k, v)| format!("{}={}", k, v)).collect();
    println!("ARA 1759 Judo Throw Notebook | {}", parts.join(" | "));
    for (i, (k, v)) in r.rows.iter().enumerate() {
        println!("{:2}. {:<28} {}", i + 1, k, v);
    }
    for note in &r.notes {
        println!("note: {}", note);
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("version") => { println!("ara1759 1.0.0"); ExitCode::SUCCESS }
        Some("demo") => { print_report(&analyze(demo_input())); ExitCode::SUCCESS }
        Some("plan") => {
            let Some(path) = args.get(1) else {
                eprintln!("usage: ara1759 plan <file.json>");
                return ExitCode::FAILURE;
            };
            match std::fs::read_to_string(path) {
                Ok(text) => { print_report(&analyze(parse_input(&text))); ExitCode::SUCCESS }
                Err(e) => { eprintln!("cannot read {}: {}", path, e); ExitCode::FAILURE }
            }
        }
        Some("grafico") => {
            let svg = grafico_svg();
            match args.get(1) {
                Some(path) => match std::fs::write(path, &svg) {
                    Ok(()) => { println!("wrote {}", path); ExitCode::SUCCESS }
                    Err(e) => { eprintln!("{}", e); ExitCode::FAILURE }
                },
                None => { print!("{}", svg); ExitCode::SUCCESS }
            }
        }
        Some("serve") => match serve() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => { eprintln!("{}", e); ExitCode::FAILURE }
        },
        _ => {
            eprintln!("usage: ara1759 <demo|plan <file.json>|grafico [out.svg]|serve|--version>");
            ExitCode::FAILURE
        }
    }
}
