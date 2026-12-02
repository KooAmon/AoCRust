use clap::Parser;
use std::{ collections::HashMap, fmt::Display, hint::black_box, time::{ Duration, Instant } };

/// Advent of Code 2015 Solutions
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

pub fn load_input(day: u8) -> String {
    const YEAR_ROOT: &str = env!("CARGO_MANIFEST_DIR");
    let file_path = format!(r"{}\src\inputs\day{:02}", YEAR_ROOT, day);

    let result = std::fs::read_to_string(&file_path);

    match result {
        Ok(content) => return content,
        Err(_) => panic!("Failed to read input file '{}' for day:{}", file_path, day),
    }
}

pub struct DayRunner {
    pub day: u8,
    pub name: &'static str,
    pub part1: fn(&str) -> String,
    pub part2: fn(&str) -> String,
}

impl DayRunner {
    pub fn run(&self, input: &str, part1: bool, part2: bool) {
        if part1 {
            let started = Instant::now();
            let answer = (self.part1)(input);
            let elapsed = started.elapsed();
            println!("Day{:02} Part 1: {} ({})", self.day, answer, PrettyDuration(elapsed));
        }

        if part2 {
            let started = Instant::now();
            let answer = (self.part2)(input);
            let elapsed = started.elapsed();
            println!("Day{:02} Part 2: {} ({})", self.day, answer, PrettyDuration(elapsed));
        }
    }
}

/// Local wrapper for pretty-printing durations.
pub struct PrettyDuration(pub Duration);

impl Display for PrettyDuration {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let nanos = self.0.as_nanos();
        let (value, unit) = if nanos >= 1_000_000_000  { (nanos as f64 / 1_000_000_000.0, "s") }
                                       else if nanos >= 1_000_000 { (nanos as f64 / 1_000_000.0, "ms") }
                                       else if nanos >= 1_000     { (nanos as f64 / 1_000.0, "µs") }
                                       else                       { (nanos as f64, "ns") };

        let mut s = format!("{:.2}", value);

        if s.contains('.') {
            while s.ends_with('0') { s.pop(); }
            if s.ends_with('.')    { s.pop(); }
        };

        return write!(f, "{}{}", s, unit);
    }
}

#[derive(Debug)]
pub struct Benchmark {
    pub times: u8,
    pub current_run: u8,
    pub results: HashMap<u8, BenchmarkDayResults>,
}

impl Benchmark {
    pub fn new(times: u8) -> Self {
        assert!(times > 0, "benchmark count must be between 1 and 255");

        return Self {
            times,
            current_run: 0,
            results: HashMap::new(),
        }
    }

    /// Starts the next run and returns its one-based number.
    pub fn next_run(&mut self) -> Option<u8> {
        if self.current_run >= self.times { return None; }

        self.current_run += 1;

        return Some(self.current_run);
    }

    pub fn record(&mut self, day: u8, part1: Option<Duration>, part2: Option<Duration>) {
        self.results
            .entry(day)
            .or_insert_with(|| BenchmarkDayResults::new(self.times))
            .record(part1, part2);
    }

    pub fn measure(&mut self, day: &DayRunner, input: &str, part1: bool, part2: bool) {
        self.current_run = 0;
        day.run(input, part1, part2);

        while self.next_run().is_some() {
            if part1 {
                let started = Instant::now();
                let _answer = black_box(black_box(day.part1)(black_box(input)));
                let elapsed = started.elapsed();
                self.record(day.day, Some(elapsed), None);
            }

            if part2 {
                let started = Instant::now();
                let _answer = black_box(black_box(day.part2)(black_box(input)));
                let elapsed = started.elapsed();
                self.record(day.day, None, Some(elapsed));
            }
        }
    }
}

impl Display for Benchmark {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut days: Vec<_> = self.results.iter().collect();
        days.sort_unstable_by_key(|entry| *entry.0);

        for (day, results) in days {
            for (part, results) in [(1, &results.part1), (2, &results.part2)] {
                if !results.is_empty() { writeln!(f, "Day{:02} Part {}: {}", day, part, results)?; }
            }
        }

        return Ok(());
    }
}

#[derive(Debug, Default)]
pub struct BenchmarkDayResults {
    pub part1: BenchmarkDayPartResults,
    pub part2: BenchmarkDayPartResults,
}

impl BenchmarkDayResults {
    pub fn new(times: u8) -> Self {
        return Self {
            part1: BenchmarkDayPartResults::new(times),
            part2: BenchmarkDayPartResults::new(times),
        };
    }

    pub fn record(&mut self, part1: Option<Duration>, part2: Option<Duration>) {
        if let Some(duration) = part1 { self.part1.record(duration); }
        if let Some(duration) = part2 { self.part2.record(duration); }
    }
}

#[derive(Debug, Default)]
pub struct BenchmarkDayPartResults(Vec<BenchmarkRunResult>);

impl BenchmarkDayPartResults {
    pub fn new(times: u8) -> Self {
        return Self(Vec::with_capacity(usize::from(times)));
    }

    pub fn record(&mut self, duration: Duration) {
        self.0.push(BenchmarkRunResult(duration));
    }

    pub fn len(&self) -> usize {
        return self.0.len();
    }

    pub fn is_empty(&self) -> bool {
        return self.0.is_empty();
    }

    pub fn min(&self) -> Option<Duration> {
        return self.0
                   .iter()
                   .map(|run| run.0)
                   .min();
    }

    pub fn max(&self) -> Option<Duration> {
        return self.0
                   .iter()
                   .map(|run| run.0)
                   .max();
    }

    /// Fractional nanoseconds are rounded down.
    pub fn avg(&self) -> Option<Duration> {
        if self.is_empty() { return None; }

        let total_nanos: u128 = self.0.iter().map(|run| run.0.as_nanos()).sum();
        let average = total_nanos / self.len() as u128;

        return Some(Duration::new(
            (average / 1_000_000_000) as u64,
            (average % 1_000_000_000) as u32,
        ));
    }

    /// Even sample counts use the midpoint, rounded down to whole nanoseconds.
    pub fn median(&self) -> Option<Duration> {
        let mut durations: Vec<_> = self.0
                                                  .iter()
                                                  .map(|run| run.0)
                                                  .collect();

        durations.sort_unstable();
        let middle = durations.len() / 2;
        let upper = *durations.get(middle)?;

        return if durations.len().is_multiple_of(2) {
            let lower = durations[middle - 1];

            Some(lower + (upper - lower) / 2)
        } else {
            Some(upper)
        };
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BenchmarkRunResult(pub Duration);

impl Display for BenchmarkDayPartResults {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (Some(min), Some(max), Some(avg), Some(median)) = (self.min(), self.max(), self.avg(), self.median())
        else { return f.write_str("not run"); };

        return write!(f, "runs: {}, min: {}, max: {}, avg: {}, median: {}", self.len(), PrettyDuration(min), PrettyDuration(max), PrettyDuration(avg), PrettyDuration(median));
    }
}

impl Display for BenchmarkRunResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return PrettyDuration(self.0).fmt(f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    mod unfinished_day {
        include!("dayTemplate.rs");
    }

    const INPUT: &str = "  raw puzzle input\r\n\n";

    thread_local! {
        static PART1_CALLS: Cell<usize> = const { Cell::new(0) };
        static PART2_CALLS: Cell<usize> = const { Cell::new(0) };
    }

    fn counting_day(day: u8) -> DayRunner {
        DayRunner {
            day,
            name: "counting",
            part1: |input| {
                assert_eq!(input, INPUT);
                PART1_CALLS.set(PART1_CALLS.get() + 1);
                "one".to_string()
            },
            part2: |input| {
                assert_eq!(input, INPUT);
                PART2_CALLS.set(PART2_CALLS.get() + 1);
                "two".to_string()
            },
        }
    }

    #[test]
    fn unfinished_template_runs_and_benchmarks() {
        let day = DayRunner {
            day: 1,
            name: "dayTemplate",
            part1: unfinished_day::part1,
            part2: unfinished_day::part2,
        };
        day.run(INPUT, true, true);

        let mut benchmark = Benchmark::new(1);
        benchmark.measure(&day, INPUT, true, true);
    }

    #[test]
    fn runner_calls_only_selected_parts_with_unchanged_input() {
        for (part1, part2) in [(true, false), (false, true), (true, true), (false, false)] {
            PART1_CALLS.set(0);
            PART2_CALLS.set(0);
            counting_day(1).run(INPUT, part1, part2);

            assert_eq!(PART1_CALLS.get(), usize::from(part1));
            assert_eq!(PART2_CALLS.get(), usize::from(part2));
        }
    }

    #[test]
    fn measurement_records_selected_parts_without_counting_the_warmup() {
        for times in [1, 3, u8::MAX] {
            for (part1, part2) in [(true, false), (false, true), (true, true)] {
                PART1_CALLS.set(0);
                PART2_CALLS.set(0);
                let day = counting_day(1);
                let mut benchmark = Benchmark::new(times);
                benchmark.measure(&day, INPUT, part1, part2);

                let calls = usize::from(times) + 1;
                assert_eq!(PART1_CALLS.get(), if part1 { calls } else { 0 });
                assert_eq!(PART2_CALLS.get(), if part2 { calls } else { 0 });
                assert_eq!(benchmark.current_run, times);
                let results = &benchmark.results[&1];
                assert_eq!(results.part1.len(), if part1 { usize::from(times) } else { 0 });
                assert_eq!(results.part2.len(), if part2 { usize::from(times) } else { 0 });
            }
        }
    }

    #[test]
    fn measurement_starts_a_fresh_batch_for_each_day() {
        PART1_CALLS.set(0);
        PART2_CALLS.set(0);
        let mut benchmark = Benchmark::new(2);
        let first = counting_day(1);
        let second = counting_day(2);
        benchmark.measure(&first, INPUT, true, false);
        benchmark.measure(&second, INPUT, false, true);

        assert_eq!(PART1_CALLS.get(), 3);
        assert_eq!(PART2_CALLS.get(), 3);
        assert_eq!(benchmark.results.len(), 2);
        assert_eq!(benchmark.results[&1].part1.len(), 2);
        assert_eq!(benchmark.results[&2].part2.len(), 2);
    }

    #[test]
    fn summary_orders_days_and_omits_unselected_parts() {
        let mut benchmark = Benchmark::new(2);
        benchmark.record(2, None, Some(Duration::from_nanos(8)));
        benchmark.record(1, Some(Duration::from_nanos(1)), None);
        benchmark.record(1, Some(Duration::from_nanos(3)), None);
        assert_eq!(format!("{}", benchmark), concat!(
            "Day01 Part 1: runs: 2, min: 1ns, max: 3ns, avg: 2ns, median: 2ns\n",
            "Day02 Part 2: runs: 1, min: 8ns, max: 8ns, avg: 8ns, median: 8ns\n",
        ));
    }

    #[test]
    fn benchmark_and_concurrent_arguments_conflict() {
        let error = Args::try_parse_from(["rustaoc", "--benchmark", "2", "--concurrent"])
            .unwrap_err();
        assert_eq!(error.kind(), clap::error::ErrorKind::ArgumentConflict);
    }

    #[test]
    fn empty_parts_have_no_statistics() {
        let results = BenchmarkDayPartResults::default();
        assert_eq!(results.min(), None);
        assert_eq!(results.max(), None);
        assert_eq!(results.avg(), None);
        assert_eq!(results.median(), None);
    }

    #[test]
    fn statistics_handle_odd_and_even_counts_without_reordering_runs() {
        let mut results = BenchmarkDayPartResults::new(4);
        for nanos in [9, 1, 6] {
            results.record(Duration::from_nanos(nanos));
        }
        assert_eq!(results.min(), Some(Duration::from_nanos(1)));
        assert_eq!(results.max(), Some(Duration::from_nanos(9)));
        assert_eq!(results.avg(), Some(Duration::from_nanos(5)));
        assert_eq!(results.median(), Some(Duration::from_nanos(6)));

        results.record(Duration::from_nanos(4));
        assert_eq!(results.avg(), Some(Duration::from_nanos(5)));
        assert_eq!(results.median(), Some(Duration::from_nanos(5)));
        assert_eq!(
            results
                .0
                .iter()
                .map(|run| run.0.as_nanos())
                .collect::<Vec<_>>(),
            vec![9, 1, 6, 4],
        );
    }

    #[test]
    fn averages_and_even_medians_do_not_overflow_duration() {
        let mut results = BenchmarkDayPartResults::new(2);
        let lower = Duration::MAX - Duration::from_nanos(1);
        results.record(lower);
        results.record(Duration::MAX);
        assert_eq!(results.avg(), Some(lower));
        assert_eq!(results.median(), Some(lower));
    }

    #[test]
    fn benchmark_tracks_all_255_runs_and_selected_parts_by_day() {
        let mut benchmark = Benchmark::new(u8::MAX);
        for run in 1..=u8::MAX {
            assert_eq!(benchmark.next_run(), Some(run));
            benchmark.record(1, Some(Duration::from_nanos(u64::from(run))), None);
            benchmark.record(2, None, Some(Duration::from_nanos(u64::from(run) * 2)));
        }
        assert_eq!(benchmark.next_run(), None);
        assert_eq!(benchmark.next_run(), None);
        assert_eq!(benchmark.current_run, u8::MAX);
        assert_eq!(benchmark.results.len(), 2);

        let day1 = &benchmark.results[&1];
        assert_eq!(day1.part1.len(), 255);
        assert_eq!(day1.part1.avg(), Some(Duration::from_nanos(128)));
        assert!(day1.part2.is_empty());

        let day2 = &benchmark.results[&2];
        assert!(day2.part1.is_empty());
        assert_eq!(day2.part2.len(), 255);
        assert_eq!(day2.part2.avg(), Some(Duration::from_nanos(256)));
    }

    #[test]
    fn benchmark_argument_requires_between_1_and_255_runs() {
        for value in ["0", "256"] {
            assert!(Args::try_parse_from(["rustaoc", "--benchmark", value]).is_err());
        }
        let args = Args::try_parse_from(["rustaoc", "--benchmark", "255"]).unwrap();
        assert_eq!(args.benchmark, Some(255));
    }
}
