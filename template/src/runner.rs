use crate::duration::PrettyDuration;
use std::time::{Duration, Instant};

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
    pub fn run(&self, input: &str, part1: bool, part2: bool) -> (Option<Duration>, Option<Duration>) {
        let mut timings = (None, None);

        if part1 {
            let started = Instant::now();
            let answer = (self.part1)(input);
            let elapsed = started.elapsed();
            println!("Day{:02} Part 1: {} ({})", self.day, answer, PrettyDuration(elapsed));
            timings.0 = Some(elapsed);
        }

        if part2 {
            let started = Instant::now();
            let answer = (self.part2)(input);
            let elapsed = started.elapsed();
            println!("Day{:02} Part 2: {} ({})", self.day, answer, PrettyDuration(elapsed));
            timings.1 = Some(elapsed);
        }

        return timings;
    }
}

#[cfg(test)]
pub(crate) mod test_support {
    use super::DayRunner;
    use std::cell::Cell;

    pub const INPUT: &str = "  raw puzzle input\r\n\n";

    thread_local! {
        pub static PART1_CALLS: Cell<usize> = const { Cell::new(0) };
        pub static PART2_CALLS: Cell<usize> = const { Cell::new(0) };
    }

    pub fn counting_day(day: u8) -> DayRunner {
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
}

#[cfg(test)]
mod tests {
    use super::test_support::*;

    #[test]
    fn runner_calls_only_selected_parts_with_unchanged_input() {
        for (part1, part2) in [(true, false), (false, true), (true, true), (false, false)] {
            PART1_CALLS.set(0);
            PART2_CALLS.set(0);
            let timings = counting_day(1).run(INPUT, part1, part2);

            assert_eq!(PART1_CALLS.get(), usize::from(part1));
            assert_eq!(PART2_CALLS.get(), usize::from(part2));
            assert_eq!(timings.0.is_some(), part1);
            assert_eq!(timings.1.is_some(), part2);
        }
    }
}
