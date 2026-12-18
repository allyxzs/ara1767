use ara1767::grafico::grafico_svg;
use ara1767::nucleo::{build, demo_input, parse_input, Report};
use ara1767::web::serve;
use std::process::ExitCode;
fn print_report(r: &Report) {
    println!("weekly_min {:.0} min | accuracy {:.0}% | gap {:.0} | weeks_est {:.0}", r.weekly_min, r.accuracy, r.gap, r.weeks_est);
    println!("tactics {:.0} min | openings {:.0} min | endgames {:.0} min | games {:.0} min", r.tactics, r.openings, r.endgame, r.games);
    println!("recommendation: {}", r.recommendation);
}
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).filter(|x| x != "--lang" && !["en", "pt", "es"].contains(&x.as_str())).collect();
    match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("version") => { println!("ara1767 1.0.0"); ExitCode::SUCCESS }
        Some("demo") => { print_report(&build(demo_input())); ExitCode::SUCCESS }
        Some("plan") => {
            let Some(path) = args.get(1) else { eprintln!("usage: ara1767 plan <file.json>"); return ExitCode::FAILURE; };
            match std::fs::read_to_string(path) {
                Ok(text) => { print_report(&build(parse_input(&text))); ExitCode::SUCCESS }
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
        Some("serve") => match serve() { Ok(()) => ExitCode::SUCCESS, Err(e) => { eprintln!("{}", e); ExitCode::FAILURE } },
        _ => { eprintln!("usage: ara1767 <demo|plan <file.json>|grafico [out.svg]|serve|--version>"); ExitCode::FAILURE }
    }
}
