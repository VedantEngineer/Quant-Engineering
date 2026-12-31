//! Cycle 9: the whole module through its one end-to-end entry point.
use m01_returns::*;

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "expected {expected}, got {actual}"
    );
}

#[test]
#[ignore = "cycle 9"]
fn cycle_9_report_summarises_a_price_series() {
    let report = performance_report(&[100.0, 150.0, 105.0], 4.0).unwrap();
    assert_close(report.total_return, 0.05);
    assert_close(report.annualised_volatility, 1.131_370_849_898);
    assert_close(report.sharpe_ratio, 0.353_553_390_593);
    assert_close(report.max_drawdown, 0.30);
}

#[test]
#[ignore = "cycle 9"]
fn cycle_9_report_passes_on_errors_from_bad_prices() {
    assert_eq!(
        performance_report(&[100.0, -1.0], 252.0),
        Err(MetricsError::InvalidPrice { index: 1 })
    );
}
