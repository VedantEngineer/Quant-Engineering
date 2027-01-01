//! Module 01: returns and performance metrics.
//! Replace one `todo!()` per cycle. See LESSON.md.
#![allow(unused_variables)] // delete this line once every todo!() is gone

#[derive(Debug, Clone, PartialEq)]
pub enum MetricsError {
    NotEnoughData { needed: usize, got: usize },
    /// A price that is zero, negative, NaN or infinite.
    InvalidPrice { index: usize },
    ZeroVolatility,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub total_return: f64,
    pub annualised_volatility: f64,
    /// Uses a risk-free rate of zero.
    pub sharpe_ratio: f64,
    pub max_drawdown: f64,
}

/// Fractional change between each pair of consecutive prices.
pub fn simple_returns(prices: &[f64]) -> Result<Vec<f64>, MetricsError> {
    let mut returns: Vec<f64> = Vec::new();
    if prices.len() == 1 || prices.is_empty(){
        return Err(MetricsError::NotEnoughData{
            needed : 2,
            got: prices.len(),
        });
    }
    if let Some(index) = prices.iter().position(|el| *el == 0.0 || el.is_nan() || *el == f64::INFINITY || *el == f64::NEG_INFINITY || *el < 0.0){
        return Err(MetricsError::InvalidPrice{
            index : index,
        } );
    }
    for pair in prices.windows(2){
        returns.push((pair[1]/pair[0]) - 1.0)
    }

    Ok(returns)
}

/// Compounded return over the whole series, as a fraction.
///
/// Each return `r` becomes a growth factor `1 + r`. The factors are multiplied
/// together, then the starting 1 is removed. Simple returns cannot be added
/// across time, because each one applies to the amount left by the one before.
///
/// For example, +10% then -10% gives `1.10 * 0.90 - 1 = -0.01`, a 1% loss.
/// An empty slice gives 0, meaning no change.
pub fn total_return(returns: &[f64]) -> f64 {
    let mut full_product : f64 = 1.0; 
    for i in  returns{
        full_product *= 1.0 + i; 
    }
    full_product - 1.0
}

/// Sample standard deviation: how far values typically sit from their mean.
///
/// Divides the sum of squared distances by `n - 1`, not `n`. The mean comes
/// from the same sample, which makes the distances slightly too small, and
/// the smaller divisor corrects the variance for that.
///
/// Returns `NotEnoughData` for fewer than two values. A single value has no
/// spread to measure and would give `0 / 0`, which is NaN.
pub fn sample_std_dev(values: &[f64]) -> Result<f64, MetricsError> {
    if values.len()  < 2{
        return Err(MetricsError::NotEnoughData{
            needed : 2,
            got: values.len(),
        });
    }
    let avg : f64 = values.iter().sum::<f64>() / values.len() as f64;
    let std_value : f64 = (values.iter().map(|&a| (a - avg)*(a - avg)).sum::<f64>() / (values.len() as f64 - 1.0)).sqrt();
    Ok(std_value)
}

/// Volatility of per-period returns, scaled to one year.
///
/// Multiplies the sample standard deviation by the square root of
/// `periods_per_year` (252 for daily stock data, 12 for monthly). Variances
/// add over independent periods, so volatility grows with the square root of
/// time. Real returns are not fully independent, so this is an approximation.
///
/// Returns `NotEnoughData` for fewer than two returns.
pub fn annualised_volatility(returns: &[f64], periods_per_year: f64) -> Result<f64, MetricsError> {
    if returns.len() < 2 {
        return Err(MetricsError::NotEnoughData{
            needed: 2,
            got: returns.len(),
        })
    }
    match sample_std_dev(returns) {
        Ok(volatility) => return Ok(volatility * periods_per_year.sqrt() ),
        Err(error) => return Err(error),
    }
    
}

/// Annualised Sharpe ratio. `risk_free` is a rate per period, not per year.
pub fn sharpe_ratio(
    returns: &[f64],
    risk_free: f64,
    periods_per_year: f64,
) -> Result<f64, MetricsError> {
    todo!("cycle 7")
}

/// Largest fall from a running peak, as a positive fraction.
pub fn max_drawdown(prices: &[f64]) -> Result<f64, MetricsError> {
    todo!("cycle 8")
}

pub fn performance_report(prices: &[f64], periods_per_year: f64) -> Result<Report, MetricsError> {
    todo!("cycle 9")
}
