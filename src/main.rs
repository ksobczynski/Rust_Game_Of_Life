use clap::{Arg, Parser};
use p1::{
    error::Error,
    games::{
        brians_brain::{BrainCell, BrainRule},
        game_of_life::{self, LifeCell, LifeRule},
        langtons_ant::{LangtonCell, LangtonRule},
    },
    model::{
        cell::Cell,
        grid::{EdgeMode, Grid},
        rule::Rule,
        sim::Simulation,
    },
    parser::build_grid,
};
use std::{process::ExitCode, thread, time::Duration};

#[derive(clap::ValueEnum, Clone)]
enum RuleArg {
    Life,
    BriansBrain,
    Langton,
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
    #[arg(short, long, default_value_t = 40)]
    width: usize,

    /// Grid height
    #[arg(short = 'H', long, default_value_t = 40)]
    height: usize,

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

    /// Probability of a non-default value while randomizing grid
    #[arg(short,long, default_value_t = 0.3, value_parser = parse_probability)]
    probability: f64,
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
        args.width,
        args.height,
        mode,
        args.probability,
    )?;
    let mut sim = Simulation::new(grid, rule);
    for _ in 0..args.iter {
        print!("\x1B[2J\x1B[3J\x1B[H");
        println!("Pokolenie: {}", sim.epochs());
        println!("{}", sim.grid());
        sim.step();
        thread::sleep(Duration::from_millis(args.delay));
    }
    Ok(())
}
fn main() -> ExitCode {
    let args = Args::parse();

    let result = match args.rule {
        RuleArg::Life => run::<LifeCell, LifeRule>(&args, LifeRule),
        RuleArg::BriansBrain => run::<BrainCell, BrainRule>(&args, BrainRule),
        RuleArg::Langton => run::<LangtonCell, LangtonRule>(&args, LangtonRule),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Error: {e}");
            ExitCode::FAILURE
        }
    }
}
