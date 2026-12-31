//! Cycles 1 to 8. Unlock one at a time by deleting its `#[ignore]` line.
//! Expected values are worked by hand in LESSON.md, not computed here.
use m01_returns::*;

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn cycle_1_returns_are_fractional_changes_between_prices() {
    let returns = simple_returns(&[100.0, 110.0, 99.0]).unwrap();
    assert_eq!(returns.len(), 2);
    assert_close(returns[0], 0.10);
    assert_close(returns[1], -0.10);
}

#[test]
#[ignore = "cycle 2"]
fn cycle_2_one_price_is_not_enough_for_a_return() {
    assert_eq!(
        simple_returns(&[100.0]),
        Err(MetricsError::NotEnoughData { needed: 2, got: 1 })
    );
    assert_eq!(
        simple_returns(&[]),
        Err(MetricsError::NotEnoughData { needed: 2, got: 0 })
    );
}

#[test]
#[ignore = "cycle 3"]
fn cycle_3_bad_prices_are_rejected_with_their_position() {
    for bad in [0.0, -5.0, f64::NAN, f64::INFINITY] {
        assert_eq!(
            simple_returns(&[100.0, bad, 101.0]),
            Err(MetricsError::InvalidPrice { index: 1 }),
            "price {bad} should be rejected"
        );
    }
    assert_eq!(
        simple_returns(&[100.0, 101.0, 0.0]),
        Err(MetricsError::InvalidPrice { index: 2 })
    );
}

#[test]
#[ignore = "cycle 4"]
fn cycle_4_equal_gain_and_loss_still_loses_money() {
    assert_close(total_return(&[0.10, -0.10]), -0.01);
}

#[test]
#[ignore = "cycle 5"]
fn cycle_5_standard_deviation_uses_the_sample_divisor() {
    let values = [2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0];
    assert_close(sample_std_dev(&values).unwrap(), 2.138_089_935_299_395);
    assert_eq!(
        sample_std_dev(&[2.0]),
        Err(MetricsError::NotEnoughData { needed: 2, got: 1 })
    );
}

#[test]
#[ignore = "cycle 6"]
fn cycle_6_volatility_scales_with_the_square_root_of_time() {
    let volatility = annualised_volatility(&[0.01, -0.01], 252.0).unwrap();
    assert_close(volatility, 0.224_499_443_206_436);
}

#[test]
#[ignore = "cycle 7"]
fn cycle_7_sharpe_is_excess_return_per_unit_of_volatility() {
    let returns = [0.01, 0.03];
    assert_close(sharpe_ratio(&returns, 0.0, 4.0).unwrap(), 2.828_427_124_746);
    assert_close(sharpe_ratio(&returns, 0.01, 4.0).unwrap(), 1.414_213_562_373);
    assert_eq!(
        sharpe_ratio(&[0.01, 0.01], 0.0, 4.0),
        Err(MetricsError::ZeroVolatility)
    );
}

#[test]
#[ignore = "cycle 8"]
fn cycle_8_drawdown_measures_falls_from_an_earlier_peak() {
    assert_close(max_drawdown(&[100.0, 120.0, 90.0, 130.0, 104.0]).unwrap(), 0.25);
    assert_close(max_drawdown(&[90.0, 100.0, 120.0]).unwrap(), 0.0);
    assert_eq!(
        max_drawdown(&[]),
        Err(MetricsError::NotEnoughData { needed: 1, got: 0 })
    );
    assert_eq!(
        max_drawdown(&[100.0, 0.0]),
        Err(MetricsError::InvalidPrice { index: 1 })
    );
}
