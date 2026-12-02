use clap::{Arg, Parser};
use p1::{
    app::App,
    error::Error,
    games::{
        brians_brain::{BrainCell, BrainRule},
        game_of_life::{LifeCell, LifeRule},
        langtons_ant::{LangtonCell, LangtonRule},
        wireworld::{WireCell, WireRule},
    },
    model::{cell::Cell, grid::EdgeMode, rule::Rule, sim::Simulation},
    parser::build_grid,
};
use std::num::NonZeroUsize;
use std::{process::ExitCode, thread, time::Duration};

mod tui;
#[derive(clap::ValueEnum, Clone)]
enum RuleArg {
    Life,
    BriansBrain,
    Langton,
    Wire,
}
#[derive(clap::ValueEnum, Clone)]
enum EdgeArg {
    Dead,
    Wrap,
}

#[derive(Parser)]
#[command(version, about = "Automaty Komórkowe")]
struct Args {
    /// Grid width
    #[arg(short, long, default_value = "40")]
    width: NonZeroUsize,

    /// Grid height
    #[arg(short = 'H', long, default_value = "40")]
    height: NonZeroUsize,

    /// Pattern file
    #[arg(long)]
    pattern: Option<std::path::PathBuf>,

    /// Simulation time delay
    #[arg(short, long, default_value_t = 25)]
    delay: u64,

    /// Number of iterations
    #[arg(short, long, default_value_t = 25)]
    iter: usize,

    /// Type of simulation
    #[arg(short, long, value_enum, default_value_t = RuleArg::Life)]
    rule: RuleArg,

    /// Edge logic
    #[arg(short, long, value_enum, default_value_t = EdgeArg::Dead)]
    edge: EdgeArg,

    /// Probability of a cell being randomized
    #[arg(short,long, default_value_t = 0.3, value_parser = parse_probability)]
    probability: f64,

    /// Switch to coloured version
    #[arg(long)]
    colour: bool,
    #[arg(long)]
    tui: bool,
}

fn parse_probability(s: &str) -> Result<f64, String> {
    let p: f64 = s.parse().map_err(|_| format!("'{s}' is not a number"))?;
    if (0.0..=1.0).contains(&p) {
        Ok(p)
    } else {
        Err(format!("{p} is not in range 0.0..=1.0"))
    }
}

fn run<C: Cell, R: Rule<C>>(args: &Args, rule: R) -> Result<(), Error> {
    let mode = match args.edge {
        EdgeArg::Dead => EdgeMode::Dead,
        EdgeArg::Wrap => EdgeMode::Wrap,
    };
    let grid = build_grid(
        args.pattern.as_deref(),
        args.width.get(),
        args.height.get(),
        mode,
        args.probability,
    )?;

    let mut sim = Simulation::new(grid, rule);
    if args.tui {
        let mut app = App::new(sim, Duration::from_millis(args.delay));
        tui::run_tui(&mut app)?;
    } else {
        for _ in 0..args.iter {
            print!("\x1B[2J\x1B[3J\x1B[H");
            println!("Pokolenie: {}", sim.epochs());
            if args.colour {
                println!("{}", sim.grid().colored());
            } else {
                println!("{}", sim.grid());
            }

            sim.step();
            thread::sleep(Duration::from_millis(args.delay));
        }
    }
    Ok(())
}
fn main() -> ExitCode {
    let args = Args::parse();

    let result = match args.rule {
        RuleArg::Life => run::<LifeCell, LifeRule>(&args, LifeRule),
        RuleArg::BriansBrain => run::<BrainCell, BrainRule>(&args, BrainRule),
        RuleArg::Langton => run::<LangtonCell, LangtonRule>(&args, LangtonRule),
        RuleArg::Wire => run::<WireCell, WireRule>(&args, WireRule),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Error: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;
    use clap::error::ErrorKind;

    fn parse(args: &[&str]) -> Result<Args, clap::Error> {
        Args::try_parse_from(std::iter::once("p1").chain(args.iter().copied()))
    }

    fn err_kind(args: &[&str]) -> ErrorKind {
        parse(args).err().expect("oczekiwano błędu").kind()
    }

    #[test]
    fn probability_accepts_bounds_and_middle() {
        assert_eq!(parse_probability("0"), Ok(0.0));
        assert_eq!(parse_probability("1"), Ok(1.0));
        assert_eq!(parse_probability("0.5"), Ok(0.5));
        assert_eq!(parse_probability("1.0"), Ok(1.0));
    }

    #[test]
    fn probability_rejects_out_of_range() {
        assert!(parse_probability("1.01").is_err());
        assert!(parse_probability("-0.1").is_err());
        assert!(parse_probability("inf").is_err());
    }

    #[test]
    fn probability_rejects_non_numbers() {
        assert!(parse_probability("abc").is_err());
        assert!(parse_probability("").is_err());
        assert!(parse_probability("0,5").is_err());
    }

    #[test]
    fn probability_rejects_nan() {
        assert!(parse_probability("NaN").is_err());
    }

    // ---------- Args ----------

    #[test]
    fn clap_definition_is_valid() {
        Args::command().debug_assert();
    }

    #[test]
    fn defaults() {
        let a = parse(&[]).unwrap();
        assert_eq!(a.width.get(), 40);
        assert_eq!(a.height.get(), 40);
        assert!(a.pattern.is_none());
        assert_eq!(a.delay, 25);
        assert_eq!(a.iter, 25);
        assert!(matches!(a.rule, RuleArg::Life));
        assert!(matches!(a.edge, EdgeArg::Dead));
        assert_eq!(a.probability, 0.3);
    }

    #[test]
    fn short_flags() {
        let a = parse(&[
            "-w", "10", "-H", "20", "-d", "5", "-i", "7", "-r", "langton", "-e", "wrap", "-p",
            "0.9",
        ])
        .unwrap();
        assert_eq!(a.width.get(), 10);
        assert_eq!(a.height.get(), 20);
        assert_eq!(a.delay, 5);
        assert_eq!(a.iter, 7);
        assert!(matches!(a.rule, RuleArg::Langton));
        assert!(matches!(a.edge, EdgeArg::Wrap));
        assert_eq!(a.probability, 0.9);
    }

    #[test]
    fn long_flags_and_pattern() {
        let a = parse(&[
            "--width",
            "3",
            "--height",
            "4",
            "--pattern",
            "patterns/life/life_glider.txt",
            "--rule",
            "brians-brain",
        ])
        .unwrap();
        assert_eq!((a.width.get(), a.height.get()), (3, 4));
        assert_eq!(
            a.pattern.as_deref(),
            Some(std::path::Path::new("patterns/life/life_glider.txt"))
        );
        assert!(matches!(a.rule, RuleArg::BriansBrain));
    }

    #[test]
    fn zero_size_rejected_by_non_zero_usize() {
        assert_eq!(err_kind(&["-w", "0"]), ErrorKind::ValueValidation);
        assert_eq!(err_kind(&["-H", "0"]), ErrorKind::ValueValidation);
    }

    #[test]
    fn negative_and_text_size_rejected() {
        assert_eq!(err_kind(&["-w", "abc"]), ErrorKind::ValueValidation);
        assert_eq!(err_kind(&["-w", "-5"]), ErrorKind::UnknownArgument);
    }

    #[test]
    fn probability_validated_by_clap() {
        assert_eq!(err_kind(&["-p", "2"]), ErrorKind::ValueValidation);
    }

    #[test]
    fn unknown_rule_and_edge_rejected() {
        assert_eq!(err_kind(&["-r", "aaa"]), ErrorKind::InvalidValue);
        assert_eq!(err_kind(&["-e", "bbb"]), ErrorKind::InvalidValue);
    }

    #[test]
    fn unknown_flag_rejected() {
        assert_eq!(err_kind(&["--speed", "3"]), ErrorKind::UnknownArgument);
    }
}
