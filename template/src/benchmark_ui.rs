use crate::{benchmark::{Benchmark, BenchmarkDayPartResults}, duration::PrettyDuration};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Layout},
    style::{Color, Style},
    symbols::Marker,
    text::Span,
    widgets::{Axis, Block, Chart, Dataset, GraphType, List, ListItem, ListState, Paragraph, Row, Table},
};
use std::{io::{self, IsTerminal}, time::Duration};

pub fn show_dashboard(benchmark: &Benchmark) -> io::Result<()> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(io::Error::other("--graph requires an interactive terminal; omit --graph for plain-text statistics"));
    }

    let result = (|| {
        let mut terminal = ratatui::try_init()?;
        BenchmarkDashboard::new(benchmark).run(&mut terminal)
    })();

    return result.and(ratatui::try_restore());
}

struct BenchmarkSelection<'a> {
    day: u8,
    part: u8,
    results: &'a BenchmarkDayPartResults,
}

struct BenchmarkDashboard<'a> {
    entries: Vec<BenchmarkSelection<'a>>,
    selection: ListState,
}

impl<'a> BenchmarkDashboard<'a> {
    fn new(benchmark: &'a Benchmark) -> Self {
        let mut days: Vec<_> = benchmark.results.iter().collect();
        days.sort_unstable_by_key(|entry| *entry.0);
        let mut entries = Vec::new();

        for (day, results) in days {
            for (part, results) in [(1, &results.part1), (2, &results.part2)] {
                if !results.is_empty() {
                    entries.push(BenchmarkSelection { day: *day, part, results });
                }
            }
        }

        let mut selection = ListState::default();
        if !entries.is_empty() { selection.select(Some(0)); }

        return Self { entries, selection };
    }

    fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        loop {
            terminal.draw(|frame| self.draw(frame))?;
            if let Event::Key(key) = event::read()? {
                if self.handle_key(key) { return Ok(()); }
            }
        }
    }

    fn handle_key(&mut self, key: KeyEvent) -> bool {
        if key.kind == KeyEventKind::Release { return false; }
        if matches!(key.code, KeyCode::Char('q') | KeyCode::Esc)
            || (key.modifiers.contains(KeyModifiers::CONTROL) && matches!(key.code, KeyCode::Char('c' | 'C'))) {
            return true;
        }
        if self.entries.is_empty() { return false; }

        let selected = self.selection.selected().unwrap_or(0);
        let last = self.entries.len() - 1;
        let next = match key.code {
            KeyCode::Down | KeyCode::Char('j') => (selected + 1).min(last),
            KeyCode::Up | KeyCode::Char('k') => selected.saturating_sub(1),
            KeyCode::Home => 0,
            KeyCode::End => last,
            _ => selected,
        };
        self.selection.select(Some(next));

        return false;
    }

    fn draw(&mut self, frame: &mut Frame<'_>) {
        let [body, footer] = Layout::vertical([Constraint::Min(0), Constraint::Length(1)])
            .areas(frame.area());
        frame.render_widget(Paragraph::new("Up/Down or j/k: select | Home/End | q/Esc/Ctrl-C: quit"), footer);

        if body.width < 60 || body.height < 14 {
            frame.render_widget(
                Paragraph::new("Resize the terminal to at least 60 x 15 to view statistics and timings.")
                    .block(Block::bordered().title("Benchmark dashboard")),
                body,
            );
            return;
        }

        let [sidebar, detail] = Layout::horizontal([Constraint::Length(20), Constraint::Min(0)])
            .areas(body);
        let items: Vec<_> = self.entries.iter()
            .map(|entry| ListItem::new(format!("Day{:02} Part {}", entry.day, entry.part)))
            .collect();
        frame.render_stateful_widget(
            List::new(items)
                .block(Block::bordered().title("Day / part"))
                .highlight_symbol("> ")
                .highlight_style(Style::new().fg(Color::White).bg(Color::DarkGray)),
            sidebar,
            &mut self.selection,
        );

        let Some(entry) = self.selection.selected().and_then(|index| self.entries.get(index))
        else {
            frame.render_widget(Paragraph::new("No benchmark results"), detail);
            return;
        };
        let [stats, chart] = Layout::vertical([Constraint::Length(8), Constraint::Min(0)])
            .areas(detail);
        let results = entry.results;
        let mut rows = vec![Row::new(["Measured runs".to_string(), results.len().to_string()])];
        for (label, duration) in [
            ("Minimum", results.min()), ("Maximum", results.max()),
            ("Average", results.avg()), ("Median", results.median()),
        ] {
            if let Some(duration) = duration {
                rows.push(Row::new([label.to_string(), PrettyDuration(duration).to_string()]));
            }
        }
        if let Some(warmup) = results.warmup() {
            rows.push(Row::new(["Warm-up (W)".to_string(), PrettyDuration(warmup).to_string()])
                .style(Style::new().fg(Color::Yellow)));
        }
        frame.render_widget(
            Table::new(rows, [Constraint::Length(15), Constraint::Min(0)])
                .block(Block::bordered().title(format!("Day{:02} Part {} - statistics", entry.day, entry.part))),
            stats,
        );

        let plot = BenchmarkPlot::new(results);
        let mut datasets = vec![Dataset::default()
            .marker(Marker::Braille)
            .graph_type(GraphType::Line)
            .style(Style::new().fg(Color::Cyan))
            .data(&plot.points)];
        if results.warmup().is_some() {
            datasets.push(Dataset::default()
                .marker(Marker::Dot)
                .style(Style::new().fg(Color::Yellow))
                .data(&plot.points[..1]));
        }
        let end = results.len() as f64;
        let mut run_labels = vec![Span::raw(if results.warmup().is_some() { "W" } else { "0" })];
        if results.len() > 1 { run_labels.push(Span::raw((end / 2.0).to_string())); }
        run_labels.push(Span::raw(results.len().to_string()));
        let [low, high] = plot.time_bounds;
        let time_labels = [low, (low + high) / 2.0, high].map(|value| {
            Span::raw(if value >= 1_000_000.0 { format!("{value:.2e}") } else { format!("{value:.2}") })
        });
        frame.render_widget(
            Chart::new(datasets)
                .block(Block::bordered()
                    .title(format!("Timings ({}) - raw run order", plot.unit))
                    .title_bottom("Run (W = warm-up; excluded from stats)"))
                .x_axis(Axis::default()
                    .bounds([0.0, end.max(1.0)])
                    .labels(run_labels))
                .y_axis(Axis::default()
                    .bounds(plot.time_bounds)
                    .labels(time_labels)),
            chart,
        );
    }
}

struct BenchmarkPlot {
    points: Vec<(f64, f64)>,
    time_bounds: [f64; 2],
    unit: &'static str,
}

impl BenchmarkPlot {
    fn new(results: &BenchmarkDayPartResults) -> Self {
        let samples: Vec<_> = results.warmup().into_iter()
            .chain(results.runs().iter().map(|run| run.0))
            .collect();
        let max = samples.iter().copied().max().unwrap_or(Duration::ZERO).as_nanos();
        let (scale, unit) = if max >= 1_000_000_000 { (1_000_000_000.0, "s") }
                           else if max >= 1_000_000 { (1_000_000.0, "ms") }
                           else if max >= 1_000 { (1_000.0, "µs") }
                           else { (1.0, "ns") };
        let first_run = usize::from(results.warmup().is_none());
        let points: Vec<_> = samples.iter().enumerate()
            .map(|(index, duration)| ((index + first_run) as f64, duration.as_nanos() as f64 / scale))
            .collect();
        let high = max as f64 / scale;
        let min = points.iter().map(|point| point.1).fold(high, f64::min);
        let low = if min == high { 0.0 } else { min };

        return Self { points, time_bounds: [low, high.max(1.0)], unit };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{benchmark::test_support::set_warmup, runner::test_support::*};
    use ratatui::{Terminal, backend::TestBackend};

    fn dashboard_screen(dashboard: &mut BenchmarkDashboard<'_>) -> String {
        let mut terminal = Terminal::new(TestBackend::new(100, 28)).unwrap();
        terminal.draw(|frame| dashboard.draw(frame)).unwrap();

        return terminal.backend().buffer().content.chunks(100)
            .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
    }

    #[test]
    fn dashboard_orders_selected_parts_and_navigates_without_rerunning() {
        PART1_CALLS.set(0);
        PART2_CALLS.set(0);
        let mut benchmark = Benchmark::new(2);
        benchmark.measure(&counting_day(2), INPUT, false, true);
        benchmark.measure(&counting_day(1), INPUT, true, true);
        let mut dashboard = BenchmarkDashboard::new(&benchmark);
        assert_eq!(dashboard.entries.iter().map(|entry| (entry.day, entry.part)).collect::<Vec<_>>(),
            vec![(1, 1), (1, 2), (2, 2)]);

        for (key, expected) in [
            (KeyCode::Up, 0), (KeyCode::Down, 1), (KeyCode::Char('j'), 2),
            (KeyCode::Down, 2), (KeyCode::Char('k'), 1), (KeyCode::End, 2), (KeyCode::Home, 0),
        ] {
            assert!(!dashboard.handle_key(KeyEvent::new(key, KeyModifiers::NONE)));
            assert_eq!(dashboard.selection.selected(), Some(expected));
            let entry = &dashboard.entries[expected];
            let title = format!("Day{:02} Part {} - statistics", entry.day, entry.part);
            let screen = dashboard_screen(&mut dashboard);
            assert!(screen.contains(&title));
            assert_eq!(screen.matches("- statistics").count(), 1);
        }
        assert_eq!(PART1_CALLS.get(), 3);
        assert_eq!(PART2_CALLS.get(), 6);

        let release = KeyEvent::new_with_kind(KeyCode::Down, KeyModifiers::NONE, KeyEventKind::Release);
        assert!(!dashboard.handle_key(release));
        assert_eq!(dashboard.selection.selected(), Some(0));
        for key in [
            KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE),
            KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE),
            KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
        ] {
            assert!(dashboard.handle_key(key));
        }
    }

    #[test]
    fn dashboard_preserves_run_order_and_keeps_warmup_out_of_statistics() {
        let mut benchmark = Benchmark::new(4);
        for nanos in [8, 1, 6, 2] {
            benchmark.record(1, Some(Duration::from_nanos(nanos)), None);
        }
        set_warmup(&mut benchmark, 1, 1, Some(Duration::from_nanos(10)));
        let summary = benchmark.to_string();
        let mut dashboard = BenchmarkDashboard::new(&benchmark);
        let plot = BenchmarkPlot::new(dashboard.entries[0].results);
        assert_eq!(plot.points, vec![(0.0, 10.0), (1.0, 8.0), (2.0, 1.0), (3.0, 6.0), (4.0, 2.0)]);
        assert_eq!(plot.time_bounds, [1.0, 10.0]);
        let screen = dashboard_screen(&mut dashboard);
        assert!(screen.contains("Warm-up (W)"));
        assert!(screen.contains("excluded from stats"));
        assert!(screen.contains('•'), "the warm-up marker must not be covered by labels");
        assert_eq!(benchmark.to_string(), summary);
        let results = &benchmark.results[&1].part1;
        assert_eq!(results.len(), 4);
        assert_eq!(results.max(), Some(Duration::from_nanos(8)));
        assert_eq!(results.runs().iter().map(|run| run.0.as_nanos()).collect::<Vec<_>>(), vec![8, 1, 6, 2]);
    }

    #[test]
    fn dashboard_keeps_all_samples_in_one_chart_for_any_run_count() {
        for times in [1, u8::MAX] {
            let mut benchmark = Benchmark::new(times);
            for run in 1..=times {
                benchmark.record(1, Some(Duration::from_nanos(u64::from(run))), None);
            }
            set_warmup(&mut benchmark, 1, 1, Some(Duration::from_nanos(u64::from(times) + 1)));
            benchmark.record(2, None, Some(Duration::from_nanos(5)));
            let mut dashboard = BenchmarkDashboard::new(&benchmark);
            let plot = BenchmarkPlot::new(dashboard.entries[0].results);
            assert_eq!(plot.points.len(), usize::from(times) + 1);
            assert_eq!(plot.points.last(), Some(&(f64::from(times), f64::from(times))));
            let screen = dashboard_screen(&mut dashboard);
            assert_eq!(screen.matches("raw run order").count(), 1);
            assert!(screen.contains("Day01 Part 1 - statistics"));
            assert!(!screen.contains("Day02 Part 2 - statistics"));
            assert!(screen.contains("q/Esc/Ctrl-C: quit"));
            assert!(screen.contains(&times.to_string()));
        }
    }

    #[test]
    fn dashboard_scrolls_the_day_list_to_the_selected_part() {
        let mut benchmark = Benchmark::new(1);
        for day in 1..=25 {
            benchmark.record(day, Some(Duration::ZERO), Some(Duration::ZERO));
        }
        let mut dashboard = BenchmarkDashboard::new(&benchmark);
        dashboard.handle_key(KeyEvent::new(KeyCode::End, KeyModifiers::NONE));
        let screen = dashboard_screen(&mut dashboard);
        assert!(dashboard.selection.offset() > 0);
        assert!(screen.contains("> Day25 Part 2"));
        assert!(screen.contains("Day25 Part 2 - statistics"));
        assert!(!screen.contains("Day01 Part 1"));
    }

    #[test]
    fn dashboard_handles_constant_zero_and_maximum_durations() {
        for duration in [Duration::ZERO, Duration::from_nanos(5), Duration::MAX] {
            for warmup in [None, Some(duration)] {
                let mut benchmark = Benchmark::new(1);
                benchmark.record(1, Some(duration), None);
                set_warmup(&mut benchmark, 1, 1, warmup);
                let mut dashboard = BenchmarkDashboard::new(&benchmark);
                let plot = BenchmarkPlot::new(dashboard.entries[0].results);
                assert_eq!(plot.points.len(), 1 + usize::from(warmup.is_some()));
                assert!(plot.points.iter().all(|(x, y)| x.is_finite() && y.is_finite()));
                assert!(plot.time_bounds.iter().all(|bound| bound.is_finite()));
                assert!(plot.time_bounds[0] < plot.time_bounds[1]);
                assert!(dashboard_screen(&mut dashboard).contains("Day01 Part 1 - statistics"));
                assert_eq!(benchmark.results[&1].part1.len(), 1);
            }
        }

        let mut results = BenchmarkDayPartResults::new(2);
        results.record(Duration::MAX - Duration::from_nanos(1));
        results.record(Duration::MAX);
        let plot = BenchmarkPlot::new(&results);
        assert!(plot.time_bounds[0] < plot.time_bounds[1]);
    }

    #[test]
    fn dashboard_chart_keeps_edge_peaks_unobstructed() {
        let mut benchmark = Benchmark::new(2);
        benchmark.record(1, Some(Duration::from_nanos(1)), None);
        benchmark.record(1, Some(Duration::from_nanos(9)), None);
        let mut dashboard = BenchmarkDashboard::new(&benchmark);
        let mut terminal = Terminal::new(TestBackend::new(100, 28)).unwrap();
        terminal.draw(|frame| dashboard.draw(frame)).unwrap();

        let peak = &terminal.backend().buffer()[(98, 9)];
        assert_eq!(peak.fg, Color::Cyan);
        assert!(peak.symbol().chars().any(|cell| ('\u{2800}'..='\u{28ff}').contains(&cell)));
    }

    #[test]
    fn dashboard_handles_empty_results_and_small_terminals() {
        let benchmark = Benchmark::new(1);
        let mut dashboard = BenchmarkDashboard::new(&benchmark);
        assert!(dashboard_screen(&mut dashboard).contains("No benchmark results"));
        assert!(!dashboard.handle_key(KeyEvent::new(KeyCode::End, KeyModifiers::NONE)));
        assert_eq!(dashboard.selection.selected(), None);

        for (width, height) in [(59, 12), (1, 1), (0, 0)] {
            let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
            terminal.draw(|frame| dashboard.draw(frame)).unwrap();
            if width == 59 {
                let screen: String = terminal.backend().buffer().content.iter().map(|cell| cell.symbol()).collect();
                assert!(screen.contains("Resize the terminal"));
            }
        }
    }
}
