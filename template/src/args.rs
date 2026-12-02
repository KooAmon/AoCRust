use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "rustaoc")]
#[command(about = "Run Advent of Code solutions", long_about = None)]
pub struct Args {
    /// Specific day to run (1-25). If not provided, runs all days
    #[arg(short, long)]
    pub day: Option<u8>,

    /// Run only part 1 (if neither --part1 nor --part2 is specified, both run)
    #[arg(long, conflicts_with = "part2")]
    pub part1: bool,

    /// Run only part 2 (if neither --part1 nor --part2 is specified, both run)
    #[arg(long, conflicts_with = "part1")]
    pub part2: bool,

    /// Run days concurrently
    #[arg(short, long, default_value_t = false)]
    pub concurrent: bool,

    /// Benchmark each selected part 1 to 255 times, after one warm-up
    #[arg(short, long, value_parser = clap::value_parser!(u8).range(1..=255), conflicts_with = "concurrent")]
    pub benchmark: Option<u8>,

    /// Open a post-run statistics and timing dashboard, including the warm-up
    #[arg(long, requires = "benchmark")]
    pub graph: bool,
}

impl Args {
    /// Returns (should_run_part1, should_run_part2)
    pub fn parts_to_run(&self) -> (bool, bool) {
        match (self.part1, self.part2) {
            (true, false) => (true, false), // --part1 only
            (false, true) => (false, true), // --part2 only
            _             => (true, true),  // default: both
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn benchmark_and_concurrent_arguments_conflict() {
        let error = Args::try_parse_from(["rustaoc", "--benchmark", "2", "--concurrent"])
            .unwrap_err();
        assert_eq!(error.kind(), clap::error::ErrorKind::ArgumentConflict);
    }

    #[test]
    fn benchmark_argument_requires_between_1_and_255_runs() {
        for value in ["0", "256"] {
            assert!(Args::try_parse_from(["rustaoc", "--benchmark", value]).is_err());
        }
        let args = Args::try_parse_from(["rustaoc", "--benchmark", "255"]).unwrap();
        assert_eq!(args.benchmark, Some(255));
    }

    #[test]
    fn graph_is_opt_in_and_requires_benchmarking() {
        assert!(!Args::try_parse_from(["rustaoc", "--benchmark", "2"]).unwrap().graph);
        let args = Args::try_parse_from(["rustaoc", "--benchmark", "2", "--graph"]).unwrap();
        assert!(args.graph);
        assert_eq!(args.benchmark, Some(2));
        let error = Args::try_parse_from(["rustaoc", "--graph"]).unwrap_err();
        assert_eq!(error.kind(), clap::error::ErrorKind::MissingRequiredArgument);
    }
}
