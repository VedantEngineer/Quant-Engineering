# Module 01: Returns and performance

**Question:** a strategy turned 100 into 105. Was it any good?
You cannot say yet. You need to know how rough the ride was and how far it fell on the way.
This module builds the four numbers that answer that.

Code goes in [src/lib.rs](src/lib.rs). Tests are in [tests/functions.rs](tests/functions.rs) and [tests/report.rs](tests/report.rs).
Work through each example on paper before you code it.

## Cycle 1: Simple returns

A gain of 10 means little without the starting price. A return fixes that by dividing by it:

    return = new price / old price - 1

100 → 110 → 99 gives 110/100 - 1 = **0.10**, then 99/110 - 1 = **-0.10**.

*Rust hint:* `slice.windows(2)` walks consecutive pairs.

## Cycle 2: Not enough data

One price has no previous price, so no return exists. Return an error instead of an empty list.
An empty list would flow quietly into later calculations and surface as NaN far from the cause.

## Cycle 3: Bad prices

Real feeds contain zeros and gaps. Dividing by zero gives infinity, not a crash, so one bad row can poison a whole report.
Reject any price that is not finite and above zero, and say where it was.

Some markets can trade below zero, as oil futures did in April 2020. Simple returns stop making sense there, so this library refuses such prices.

## Cycle 4: Compounding

Predict first: up 10%, then down 10%. Are you back where you started?

100 × 1.10 × 0.90 = 99, so the total return is **-0.01**. The loss applied to a bigger amount.
Multiply the growth factors `(1 + r)`, then subtract 1. Never add simple returns across time.

## Cycle 5: Standard deviation

This measures how far values typically sit from their average. For 2, 4, 4, 4, 5, 5, 7, 9:

1. The mean is 40 / 8 = 5.
2. The squared distances are 9, 1, 1, 1, 0, 0, 4, 16, which sum to 32.
3. Divide by n - 1 = 7 and take the square root: √(32/7) ≈ **2.138**.

Why 7 and not 8? You estimated the mean from the same data, so the distances come out slightly too small. Dividing by n - 1 corrects the variance for that.

## Cycle 6: Annualised volatility

Volatility is the standard deviation of returns. To compare daily and monthly strategies, scale both to a year:

    annual volatility = volatility per period × √(periods per year)

It is a square root because variances add when returns are independent, and volatility is the square root of variance.
For 0.01 and -0.01 the variance is 0.0002. So √(0.0002 × 252) = √0.0504 ≈ **0.2245**.

**Where it misleads:** real returns are not fully independent, so this scaling is an approximation.

## Cycle 7: Sharpe ratio

How much reward did you get per unit of risk?

    Sharpe = (mean return - risk-free rate) / volatility × √(periods per year)

For 0.01 and 0.03, the mean is 0.02 and the volatility is √0.0002 ≈ 0.01414.
The ratio is 1.414 per period. With 4 periods a year, multiply by √4 = 2 to get **2.828**.
With a risk-free rate of 0.01 per period, the reward halves, and so does the ratio.

If volatility is zero, the ratio is undefined, so return an error.

**Where it misleads:** two returns prove nothing. Module 02 shows how uncertain a Sharpe ratio is.

## Cycle 8: Maximum drawdown

What is the worst fall you would have lived through? Track the highest price so far, and measure each price against it.

| Price | Peak so far | Fall |
|---|---|---|
| 100 | 100 | 0% |
| 120 | 120 | 0% |
| 90 | 120 | **25%** |
| 130 | 130 | 0% |
| 104 | 130 | 20% |

The trap is (highest - lowest) / highest = 31%. That is wrong because 130 came *after* 90. Order matters.

## Cycle 9: The report

Connect the pieces. For 100 → 150 → 105 with 4 periods a year:

- Total return: 105/100 - 1 = **0.05**
- Returns are 0.50 and -0.30, with mean 0.10 and variance 0.32
- Annual volatility: √(0.32 × 4) ≈ **1.131**
- Sharpe: 0.10 / √0.32 × 2 ≈ **0.354**
- Max drawdown: 1 - 105/150 = **0.30**

That answers the opening question: a 5% gain, at the price of a 30% fall.

## Cycle 10: Your turn to write the test

Add `log_returns(prices)`, where each value is `ln(new / old)`.

1. Write one failing test with a value you worked out yourself. Doubling a price should give ln 2 ≈ 0.6931.
2. Make it pass.
3. Write a second test for a property: log returns add up to ln(last price / first price).

Avoid tests that repeat the code's own formula. They pass even when the formula is wrong.

## Gate

Ask Claude to run the gate when you can do these without notes:

1. Explain why +50% then -50% leaves you down 25%.
2. Rewrite `max_drawdown` from an empty function.
3. Say what a flat price series does to the report, and whether you agree with that choice.
4. Name one way a high Sharpe ratio can fool you.
