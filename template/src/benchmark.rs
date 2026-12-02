use crate::{duration::PrettyDuration, runner::DayRunner};
use std::{collections::HashMap, fmt::Display, hint::black_box, time::{Duration, Instant}};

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
        let warmup = day.run(input, part1, part2);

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

        if let Some(results) = self.results.get_mut(&day.day) {
            if part1 { results.part1.warmup = warmup.0; }
            if part2 { results.part2.warmup = warmup.1; }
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
pub struct BenchmarkDayPartResults {
    warmup: Option<Duration>,
    runs: Vec<BenchmarkRunResult>,
}

impl BenchmarkDayPartResults {
    pub fn new(times: u8) -> Self {
        return Self {
            warmup: None,
            runs: Vec::with_capacity(usize::from(times)),
        };
    }

    pub fn record(&mut self, duration: Duration) {
        self.runs.push(BenchmarkRunResult(duration));
    }

    pub fn warmup(&self) -> Option<Duration> {
        return self.warmup;
    }

    /// Measured runs in execution order, excluding the warm-up.
    pub fn runs(&self) -> &[BenchmarkRunResult] {
        return &self.runs;
    }

    pub fn len(&self) -> usize {
        return self.runs.len();
    }

    pub fn is_empty(&self) -> bool {
        return self.runs.is_empty();
    }

    pub fn min(&self) -> Option<Duration> {
        return self.runs
                   .iter()
                   .map(|run| run.0)
                   .min();
    }

    pub fn max(&self) -> Option<Duration> {
        return self.runs
                   .iter()
                   .map(|run| run.0)
                   .max();
    }

    /// Fractional nanoseconds are rounded down.
    pub fn avg(&self) -> Option<Duration> {
        if self.is_empty() { return None; }

        let total_nanos: u128 = self.runs.iter().map(|run| run.0.as_nanos()).sum();
        let average = total_nanos / self.len() as u128;

        return Some(Duration::new(
            (average / 1_000_000_000) as u64,
            (average % 1_000_000_000) as u32,
        ));
    }

    /// Even sample counts use the midpoint, rounded down to whole nanoseconds.
    pub fn median(&self) -> Option<Duration> {
        let mut durations: Vec<_> = self.runs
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
pub(crate) mod test_support {
    use super::*;

    pub fn set_warmup(benchmark: &mut Benchmark, day: u8, part: u8, warmup: Option<Duration>) {
        let results = benchmark.results.get_mut(&day).expect("record measured runs before setting the warm-up");
        match part {
            1 => results.part1.warmup = warmup,
            2 => results.part2.warmup = warmup,
            _ => panic!("invalid benchmark part: {}", part),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runner::test_support::*;

    mod unfinished_day {
        include!("dayTemplate.rs");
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
                assert_eq!(results.part1.warmup.is_some(), part1);
                assert_eq!(results.part2.warmup.is_some(), part2);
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
                .runs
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
}
