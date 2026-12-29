//! Integration: benchmarks' nearest-rank percentile against
//! attos-observability's `Histogram::percentile`.
//!
//! Both crates document the same convention: rank = ceil(p/100 * n),
//! result = sorted[rank - 1]. The two implementations must agree on
//! every percentile, and their empty / out-of-range handling must
//! agree in spirit (None vs Err).

use attos_benchmarks::{percentile, report};
use attos_observability::{HistError, Histogram};

fn histogram(samples: &[u64]) -> Histogram<16> {
    let mut h = Histogram::default();
    for &s in samples {
        h.record(s).unwrap();
    }
    h
}

#[test]
fn percentiles_agree_on_known_sample() {
    let samples = [42u64, 7, 19, 3, 88, 15, 60, 1, 27, 33];
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    let h = histogram(&samples);
    for p in [1u32, 10, 25, 50, 75, 90, 99, 100] {
        assert_eq!(
            h.percentile(p).unwrap(),
            percentile(&sorted, p).unwrap(),
            "percentile {p}"
        );
    }
}

#[test]
fn latency_report_percentiles_match_histogram() {
    let samples = [5u64, 9, 2, 14, 7, 11, 3];
    let r = report(&samples, 20).unwrap();
    let h = histogram(&samples);
    assert_eq!(r.p50, h.percentile(50).unwrap());
    assert_eq!(r.p90, h.percentile(90).unwrap());
    assert_eq!(r.p99, h.percentile(99).unwrap());
}

#[test]
fn empty_and_out_of_range_agree_in_spirit() {
    let h: Histogram<4> = Histogram::default();
    assert_eq!(h.percentile(50), Err(HistError::Empty));
    assert_eq!(percentile(&[], 50), None);

    let h = histogram(&[1, 2, 3]);
    assert_eq!(h.percentile(0), Err(HistError::BadPercentile(0)));
    assert_eq!(h.percentile(101), Err(HistError::BadPercentile(101)));
    assert_eq!(percentile(&[1, 2, 3], 0), None);
    assert_eq!(percentile(&[1, 2, 3], 101), None);
}
