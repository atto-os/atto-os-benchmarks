//! attos-benchmarks: latency report foundation.
//!
//! A `LatencyReport` summarizes a bounded sample of latencies with
//! nearest-rank percentiles (p50/p90/p99), mean, max, and a WCET margin
//! against a declared budget. Fail-closed on empty samples.

/// Nearest-rank percentile over sorted samples (shared convention with
/// attos-observability): rank = ceil(p/100 * n), result = sorted[rank-1].
pub fn percentile(sorted: &[u64], p: u32) -> Option<u64> {
    if sorted.is_empty() || p == 0 || p > 100 {
        return None;
    }
    let rank = ((p as usize) * sorted.len()).div_ceil(100);
    Some(sorted[rank - 1])
}

/// Summary of a latency sample against a budget.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LatencyReport {
    pub p50: u64,
    pub p90: u64,
    pub p99: u64,
    pub mean: u64,
    pub max: u64,
    /// Budget minus max: positive means headroom, zero or negative means
    /// the worst case met or exceeded the declared WCET budget.
    pub margin: i64,
}

/// Build a report from raw samples and a budget. Errors when empty.
pub fn report(samples: &[u64], budget: u64) -> Result<LatencyReport, ReportError> {
    if samples.is_empty() {
        return Err(ReportError::Empty);
    }
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    let sum: u64 = sorted.iter().sum();
    let mean = sum / sorted.len() as u64;
    let max = *sorted.last().unwrap();
    Ok(LatencyReport {
        p50: percentile(&sorted, 50).unwrap(),
        p90: percentile(&sorted, 90).unwrap(),
        p99: percentile(&sorted, 99).unwrap(),
        mean,
        max,
        margin: budget as i64 - max as i64,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReportError {
    Empty,
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn golden_percentiles_on_known_sample() {
        let mut s: Vec<u64> = (1..=10).collect();
        s.sort_unstable();
        assert_eq!(percentile(&s, 50), Some(5));
        assert_eq!(percentile(&s, 90), Some(9));
        assert_eq!(percentile(&s, 99), Some(10));
        // Out-of-range and empty fail closed.
        assert_eq!(percentile(&s, 0), None);
        assert_eq!(percentile(&s, 101), None);
        assert_eq!(percentile(&[], 50), None);
    }

    #[test]
    fn empty_samples_error() {
        assert_eq!(report(&[], 100), Err(ReportError::Empty));
    }

    #[test]
    fn report_matches_hand_computed_values() {
        // Samples 10..=19: n=10.
        let samples: Vec<u64> = (10..20).collect();
        let r = report(&samples, 25).unwrap();
        assert_eq!(r.p50, 14); // rank 5 -> 14
        assert_eq!(r.p90, 18); // rank 9 -> 18
        assert_eq!(r.p99, 19); // rank 10 -> 19
        assert_eq!(r.mean, 14); // 145/10 = 14 (floor)
        assert_eq!(r.max, 19);
        assert_eq!(r.margin, 6); // 25 - 19
    }

    #[test]
    fn margin_sign_reflects_budget() {
        let samples = [30u64, 40, 50];
        // Budget above worst case: positive headroom.
        let r = report(&samples, 100).unwrap();
        assert!(r.margin > 0);
        // Budget equal to worst case: zero margin.
        let r = report(&samples, 50).unwrap();
        assert_eq!(r.margin, 0);
        // Budget below worst case: negative margin.
        let r = report(&samples, 20).unwrap();
        assert!(r.margin < 0);
    }
}
