//! Measures how regularly input reports arrive.

use std::time::Duration;

/// How regularly reports arrive. This is not button-to-screen latency.
#[derive(Debug, PartialEq)]
pub struct Pace {
    pub hz: f64,
    median: Duration,
    p99: Duration,
    max: Duration,
}

impl Pace {
    pub fn of(mut gaps: Vec<Duration>) -> Option<Self> {
        let total: Duration = gaps.iter().sum();
        if total.is_zero() {
            return None;
        }
        gaps.sort_unstable();
        Some(Self {
            hz: gaps.len() as f64 / total.as_secs_f64(),
            median: gaps[gaps.len() / 2],
            p99: gaps[gaps.len() * 99 / 100],
            max: gaps[gaps.len() - 1],
        })
    }
}

impl std::fmt::Display for Pace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let ms = |d: Duration| d.as_secs_f64() * 1000.0;
        write!(
            f,
            "Reports: {:.1} Hz | gap median {:.1} ms, p99 {:.1} ms, max {:.1} ms",
            self.hz,
            ms(self.median),
            ms(self.p99),
            ms(self.max)
        )
    }
}

#[cfg(test)]
#[path = "../tests/pace.rs"]
mod tests;
