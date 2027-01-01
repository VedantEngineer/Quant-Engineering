# Quant Engineer

I'm learning low-latency quant development by building each piece in Rust, test-first.

**Status:** module 1 of 16, with cycles 1–6 of 10 done: calculating returns, rejecting bad input, compounding, standard deviation and annualised volatility. Next is the Sharpe ratio.

## What I'm building

| Phase | Modules | Main builds |
|---|---|---|
| 1. Measure | 01–03 | Performance metrics, statistics, exact price types |
| 2. Market plumbing | 04–06 | Order book, matching engine, feed handler |
| 3. Decide and control risk | 07–10 | Backtester, signal research, risk engine, option pricing |
| 4. Make it fast | 11–14 | Benchmarks, lock-free queue, order gateway, C++ port |
| 5. Prove it | 15–16 | Complete simulated trading system |

The [roadmap](ROADMAP.md) lists what I must prove to pass each module. This is a learning project and never trades real money.

## Module 01: Returns and performance

A strategy turned 100 into 105. Was it any good? This library will answer that with four numbers: total return, annualised volatility, Sharpe ratio and maximum drawdown.

- [Lesson](m01-returns/LESSON.md), with every expected value worked by hand
- [Code](m01-returns/src/lib.rs)
- [Function tests](m01-returns/tests/functions.rs) and the [end-to-end report test](m01-returns/tests/report.rs)

## Run it

You need [Rust](https://rustup.rs) 1.85 or newer. There are no other dependencies.

```
cargo test
```

Tests marked `ignored` belong to cycles I haven't reached yet.

## How I work

Each step starts with a failing test, then only enough code to pass it. I commit both, so the history shows the process. Details are in [WORKFLOW.md](WORKFLOW.md), and finance terms are in the [glossary](GLOSSARY.md).

## What's mine

I write the implementations. The roadmap, this README, the module 01 lesson and its first 10 tests were written with Claude, an AI assistant.

## Progress

- [ ] 01 Returns and performance
- [ ] 02 Probability and statistics
- [ ] 03 Markets and instruments
- [ ] 04 Limit order book
- [ ] 05 Matching engine
- [ ] 06 Feed handler
- [ ] 07 Backtester
- [ ] 08 Signals and overfitting
- [ ] 09 Portfolio and risk
- [ ] 10 Options
- [ ] 11 Performance
- [ ] 12 Concurrency
- [ ] 13 Networking
- [ ] 14 C++ for Rust engineers
- [ ] 15 Capstone
- [ ] 16 Interviews
