# Latency Reports (attos-benchmarks)

A `LatencyReport` summarizes a bounded latency sample against a declared
WCET budget.

## Percentiles

Nearest-rank, matching `attos-observability`: rank =
`ceil(p/100 * n)`, result = `sorted[rank - 1]`. `p50`, `p90`, `p99` are
always populated together so reports stay comparable across runs.

## Mean and max

- `mean` — floor of the integer sum over count (deterministic-integer
  convention, no floats in the report path).
- `max` — the worst observed sample.

## WCET margin

`margin = budget - max` (signed):

- positive — headroom under the declared budget;
- zero — worst case exactly met the budget;
- negative — the worst case exceeded it.

The sign, not magnitude, is the gate: a negative margin is a fail even
if it is small.

## Fail-closed

An empty sample is `ReportError::Empty` — no default report is invented.