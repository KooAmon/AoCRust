# Advent of Code

## Language: Rust

When using this codebase, you can run individual days of the Advent of Code challenges implemented in Rust. Each day is organized into its own module, and you can easily add more days or create a new Year.

## Output

The output of running the program will display the results for each day and part, along with the time taken to compute each part. Here's an example output:

```
Running day01
Day01 Part 1: 1195 (1.77ms)
Day01 Part 2: 6770 (1.72ms)
Running day02
Day02 Part 1: 28146997880 (8.28s)
Day02 Part 2: 40028128307 (8.39s)
Running day03
Day03 Part 1: 167549941654721 (2.68ms)
Day03 Part 2: 167549941654721 (2.73ms)
Running day04
Day04 Part 1: 1397 (218.69ms)
Day04 Part 2: 8758 (8.82s)
Running day05
Day05 Part 1: 525 (6.32ms)
Day05 Part 2: 333892124923577 (370µs)
```

> [NOTE!]
> The duration displayed for each part may not be accurate when used with *--concurrent* parameter.

## Config
Invoke-WebRequest needs a session cookie to successfully authenticate and pull input from AoC. Log into AoC from your browser, open DevTools (F12), go to the network tab and refresh the page. Under the request headers for the current year, look for "session=..." Copy the string after "=" into session.txt then run Rust-Prep.ps1 as shown below.

### How to Add a New Year

1. Open PowerShell to the root directory (same directory as this file)
2. Run Rust-Prep.ps1 with the desired year and day
3. This will create a new directory for the year and set up the necessary files.

```powershell
cd <path-to-root-directory>
.\Rust-Prep.ps1 -Year 2016 -Day 01
```
### How to Add a New Day to an Existing Year

1. In PowerShell run Rust-Prep.ps1 with the desired year and day
2. This will create a new module for the day and set up the necessary files.

> NOTE! This does not have to be done from the root directory, but it can be.

```powershell
# if in the root directory
.\Rust-Prep.ps1 -Year 2015 -Day 09
# if in the year directory
..\Rust-Prep.ps1 -Year 2015 -Day 09
```

### How to Run a Specific Year

To run a specific year, navigate to that year's directory and use Cargo to execute the program.

```powershell
cd <path-to-year-directory>
cargo run
# Example for 2015
cd e:\Repos\Random Code\AdventOfCode\rustaoc2015
cargo run
```

### How to Run a Specific Year concurrently

To run a specific year concurrently, you can use the `--concurrent` flag when executing the program.

```powershell
# This will run all days of the year concurrently.
cargo run -- --concurrent
```

>[NOTE!]
> Running concurrently will lead to interleaved output in the console, making it harder to read.

### How to Run a Specific Day

To run a specific day, you can set the 'day' parameter when executing the program.

```powershell
# This will run Day 1 of the Advent of Code challenges.
cargo run -- --day 1
```

### How to Run a Specific Part

To run a specific part, you can set the 'part1' or 'part2' parameter when executing the program.

```powershell
# This will run all part 1s of the Advent of Code challenges.
cargo run -- --part1
```

### How to Run a Specific Day and Part

To run a specific day and part, you can set the day and the 'part1' or 'part2' parameter when executing the program.

```powershell
# This will run day 1 part 1 of the Advent of Code challenges.
cargo run -- --day 1 --part1
```

### Benchmarking

Use `--benchmark N` (or `-b N`) to measure each selected part 1-255 times. Release builds give more representative timings.

```powershell
cargo run --release -- --benchmark 100
cargo run --release -- --day 1 --part1 --benchmark 100
```

Each day loads its input once and runs one warm-up, which prints the answers with their usual timings but is excluded from the summary. The measured runs do not print their answers. The final summary shows the sample count, minimum, maximum, average, and median for each selected day and part. Input loading and console output are outside the measured sections. Benchmarking cannot be combined with `--concurrent`.

### How to Update a part of a day

The code is already setup to be modular. Each day has its own module under the year directory. You can modify the code for each day in its respective module file.

Since running the Rust-Prep.ps1 script creates boilerplate code and downloads the input for the day, you can focus on implementing the logic for each day's challenge.

The logic for each day should be implemented in the `part1` and `part2` methods of the respective day's struct.

Notice the example below for Day 1:

```rust
// Example: src/day01.rs
use crate::utils::{AoCDay, load_input};

pub struct Day01(String, bool, bool);

pub fn run(part1: bool, part2: bool) {
    let day = Day01::new(part1, part2);
    day.run();
}

pub fn benchmark(part1: bool, part2: bool, benchmark: &mut crate::utils::Benchmark) {
    let day = Day01::new(part1, part2);
    benchmark.measure(&day);
}

impl AoCDay for Day01 {
    fn new(part1: bool, part2: bool) -> Self {
        Self(load_input(1), part1, part2)
    }

    fn part1(&self) -> (u8, String) {
        return (1, (self.0.len() - 2 * self.0.matches(')').count()).to_string());
    }

    fn part2(&self) -> (u8, String) {
        let mut floor: i32 = 0;

        for (i, c) in self.0.chars().enumerate() {
            floor += match c {
                '(' => 1,
                ')' => -1,
                _   => panic!("Unexpected character"),
            };

            if floor < 0 { return (1, (i + 1).to_string()); }
        }

        panic!("Never entered the basement");
    }

    fn should_run_part1(&self) -> bool {
        self.1
    }

    fn should_run_part2(&self) -> bool {
        self.2
    }
}
```

Each part returns a tuple where the first element is the day number and the second element is the result as a string.

This structure allows for the days to be ran asynchronously and independently but still be organized under a common interface.
