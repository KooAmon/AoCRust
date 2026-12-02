use std::{fmt::Display, time::Duration};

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
