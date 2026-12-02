mod args;
mod benchmark;
mod benchmark_ui;
mod duration;
mod runner;

use crate::{args::Args, benchmark::Benchmark, runner::{DayRunner, load_input}};
use clap::Parser;

// Macro to automatically generate module declarations and runners
macro_rules! aoc_days {
    ($($day:ident),*) => {
        // Module declarations
        $(mod $day;)*

        #[tokio::main]
        async fn main() {
            let args = Args::parse();

            // Map day names to numbers and runner functions
            let day_runners: Vec<DayRunner> = vec![
                $(
                    DayRunner {
                        day: stringify!($day).strip_prefix("day")
                                             .and_then(|s| s.parse::<u8>().ok())
                                             .unwrap(),
                        name: stringify!($day),
                        part1: $day::part1,
                        part2: $day::part2,
                    },
                )*
            ];

            // Filter days based on CLI argument
            let days_to_run: Vec<_> = if let Some(day_num) = args.day {
                day_runners.into_iter()
                           .filter(|runner| runner.day == day_num)
                           .collect()
            } else {
                day_runners
            };

            if days_to_run.is_empty() {
                match args.day {
                    Some(day) => eprintln!("Error: Day {} not found or not implemented", day),
                    None      => eprintln!("Error: No days are registered"),
                }

                std::process::exit(1);
            }

            let (part1, part2) = args.parts_to_run();
            if let Some(times) = args.benchmark {
                let mut benchmark = Benchmark::new(times);

                for runner in days_to_run {
                    println!("Benchmarking {} (runs: {}, plus one warm-up)", runner.name, times);
                    let input = load_input(runner.day);
                    benchmark.measure(&runner, &input, part1, part2);
                }

                if args.graph {
                    if let Err(error) = benchmark_ui::show_dashboard(&benchmark) {
                        eprintln!("Error: Failed to display benchmark dashboard: {}", error);

                        std::process::exit(1);
                    }
                } else {
                    println!("\nBenchmark results:");
                    print!("{}", benchmark);
                }
            } else if args.concurrent {
                // Run each day concurrently
                let tasks: Vec<_> = days_to_run.into_iter()
                                               .map(|runner| {
                                                   tokio::spawn(async move {
                                                       println!("Running {}", runner.name);
                                                       let input = load_input(runner.day);
                                                       runner.run(&input, part1, part2);
                                                   })
                                               })
                                               .collect();

                // Wait for all tasks to complete
                for task in tasks {
                    let _ = task.await;
                }
            } else {
                // Run days sequentially
                for runner in days_to_run {
                    println!("Running {}", runner.name);
                    let input = load_input(runner.day);
                    runner.run(&input, part1, part2);
                }
            }
        }
    };
}

// Just list the days here
aoc_days!();
