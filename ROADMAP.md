# Roadmap: low-latency quant developer

Main language Rust, with C++ added in module 14 and a little Python for research in module 8.
Assumes you can already program. Finance and statistics are taught from zero.

Hours are planning estimates. The total is about 405 hours, or roughly 41 weeks at 10 hours a week.
Move on when you pass a module's gate, not when its hours run out.

## Phase 1: Measure

| Module | You learn | You build | Gate | Hours |
|---|---|---|---|---|
| 01 Returns and performance | Returns, compounding, volatility, Sharpe, drawdown | Metrics library | Explain why +10% then -10% loses money; report test passes | 10 |
| 02 Probability and statistics | Distributions, estimation, standard error, correlation, regression | Seeded simulator and estimators | Put an error range on a Sharpe ratio | 20 |
| 03 Markets and instruments | Bid, ask, spread, order types, ticks, lots, fees | Exact integer price and quantity types | Compute the full cost of a round trip by hand and in code | 10 |

## Phase 2: Market plumbing

| Module | You learn | You build | Gate | Hours |
|---|---|---|---|---|
| 04 Limit order book | Price-time priority, depth, order lifecycle | Order book with add, cancel, modify | Matches a slow, simple model on random order streams | 25 |
| 05 Matching engine | Crossing, partial fills, order policies | Deterministic matching engine | Quantity is always conserved; replay gives identical output | 20 |
| 06 Feed handler | Binary protocols, sequence gaps, snapshots | Parser and book rebuilder | Recovers from lost, repeated and reordered messages | 25 |

## Phase 3: Decide and control risk

| Module | You learn | You build | Gate | Hours |
|---|---|---|---|---|
| 07 Backtester | Events, look-ahead bias, slippage, latency | Event-driven backtester | A test proves strategies cannot see the future | 30 |
| 08 Signals and overfitting | Time series, walk-forward testing, multiple testing | Research workflow, some Python | Correctly reject a strategy fitted to noise | 25 |
| 09 Portfolio and risk | Sizing, covariance, VaR, expected shortfall, limits | Risk engine with pre-trade checks | No order can breach a limit in randomised tests | 20 |
| 10 Options | No-arbitrage, binomial trees, Black-Scholes, Greeks, Monte Carlo | Pricing library | Three pricing methods agree within a stated error | 30 |

## Phase 4: Make it fast

| Module | You learn | You build | Gate | Hours |
|---|---|---|---|---|
| 11 Performance | Caches, allocation, branch cost, tail latency | Benchmarks and a faster order book | Measured p99 improvement, with every old test still passing | 25 |
| 12 Concurrency | Atomics, memory ordering, false sharing | Single-producer, single-consumer ring buffer | Survives systematic interleaving tests; you can justify each ordering | 30 |
| 13 Networking | UDP multicast, TCP, sessions, reconnects | Order gateway and simulated exchange | Never sends a duplicate order after a disconnect | 25 |
| 14 C++ for Rust engineers | Ownership without a borrow checker, templates, undefined behaviour | C++ port of the order book | Same test vectors pass in both languages, sanitizers clean | 35 |

## Phase 5: Prove it

| Module | You learn | You build | Gate | Hours |
|---|---|---|---|---|
| 15 Capstone | System design, monitoring, kill switches | Feed → book → strategy → risk → gateway, against a simulated exchange | One-hour replay is deterministic, within limits, with a latency report | 50 |
| 16 Interviews | Probability, systems, order book and C++ questions | Portfolio write-up | Three timed mock interviews with no major gap | 25 |

## What passing a gate means

1. All module tests pass, including the ones you wrote.
2. You can rebuild the central function from an empty file without notes.
3. You can explain its assumptions and one way it misleads people.
4. You fix a bug that Claude plants, starting with a failing test.

## Out of scope

Live trading with real money, FPGA development, exotic derivatives, and deep learning.
Finishing this makes you ready for interviews and junior-to-mid work. Professional mastery also needs production experience.
