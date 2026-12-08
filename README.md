# Rust Backtester

A learning project for building a small SMA crossover backtester in Rust. The
same strategy will be implemented in three stages: with functions, with structs
and methods, and as a synchronous event-driven system. The functional version
is complete; the current branch develops the struct-based version.

The project focuses on Rust fundamentals through working code: ownership and
borrowing, iterators, error handling, modules, testing, and CSV file I/O.

## Roadmap

Each implementation stage is kept on its own branch so its behavior can be
compared with the other stages.

| Stage | Approach | Planned result | Branch |
| --- | --- | --- | --- |
| 1 | Functional | Free functions for indicators, signals, configuration input, and backtesting | `feature/functional` |
| 1.1 | Functional with vectorization | Explore array-based calculations while preserving execution rules | `feature/functional-vectorized` |
| 2 | Structs and methods | Model the same behavior with structs and methods; add traits where they help | `feature/oop` |
| 2.1 | Structs with vectorization | Apply vectorized calculations within that design | `feature/structs-vectorized` |
| 3 | Event-driven | Process explicit events in a synchronous loop | `feature/event-driven` |
| 3.1 | Asynchronous events | Explore asynchronous event processing | `feature/event-driven-async` |

Stage 1 is complete as a working prototype. Stage 2 is in progress on
`feature/oop`; its results are checked against the functional implementation.
Stateful position accounting still requires processing observations in order,
including in vectorized versions.

## Current behavior

The current struct-based program:

1. Reads OHLCV data from a CSV file.
2. Prompts for execution prices, initial cash, leverage, reverse logic, fast
   and slow SMA periods, and signal shift.
3. Calculates both SMAs from `Close` and creates a long/flat crossover signal.
4. Shifts the signal by the requested number of rows. The shift must be at
   least one row so a close-based signal is not executed on the same row.
5. Runs `BacktestEngine` and writes equity, signed position weights, and the
   run configuration to CSV files.

The SMA indicator and crossover signal are represented by `Sma` and
`SmaCrossover` structs. `BacktestEngine` holds a borrowed `RunConfig` and
mutable cash and lot state. The configuration input and series preparation
remain free functions.

For each bar, the backtester uses the selected `Open` or `Close` series for
execution and valuation. On an entry it sizes whole lots as
`floor(leverage * cash / price)`. Reverse logic opens a short position. The
position is held until the signal becomes false. There are no commissions,
slippage, or interest charges.

Equity is calculated as:

```text
equity = cash + signed_position_lots * price
weight = signed_position_lots * price / equity
```

The weight is positive for a long position, negative for a short position, and
zero while flat. If equity becomes non-finite or non-positive, the backtest
returns an error because the weight cannot be calculated meaningfully.

## OHLCV input

The input file is named `{TICKER}.csv` and must contain these columns in this
order:

```csv
Date,Open,High,Low,Close,Volume
```

Dates use `YYYY-MM-DD`. OHLCV rows must have increasing dates, finite prices,
positive OHLC values, non-negative volume, and valid candle bounds.

Set these environment variables in a local `.env` file:

```dotenv
READ_DIR=/path/to/ohlcv
SAVE_DIR=/path/to/results
TICKER=SYMBOL
```

`READ_DIR` and `SAVE_DIR` are directories. `.env` is ignored by Git; keep local
paths and credentials out of tracked files.

Run the program from the repository root:

```sh
cargo run --offline
```

The program asks for the following values, one per line:

1. Execution price: `O` for Open or `C` for Close.
2. Initial cash, greater than zero.
3. Leverage, finite and greater than zero.
4. Reverse logic: `Y` or `N`.
5. Fast SMA period, greater than zero.
6. Slow SMA period, greater than zero.
7. Signal shift in bars, at least one.

## Output files

For ticker `SYMBOL`, the program writes these files under `SAVE_DIR`:

- `SYMBOL_equity.csv`: date and account equity.
- `SYMBOL_weights.csv`: date and signed asset exposure weight.
- `SYMBOL_config.csv`: the parameters used for the run.

The reference fixture in [`docs/fixtures/`](docs/fixtures/README.md) records
equity, separate asset and cash weights, positions, signals, and fills. The
current program does not yet match that full accounting contract: it marks
equity at the selected execution-price series and writes only the signed asset
weight. Fixture parity remains future work.

## Source layout

```text
src/
  main.rs        Connects configuration, data loading, backtest, and output
  data.rs        Reads and validates OHLCV CSV; writes result CSV files
  run_cfg.rs     Run configuration, validation, and configuration CSV output
  runners.rs     Reads interactive parameters and composes a backtest run
  backtest_engine.rs  Struct-based position accounting and parity tests
  indicators.rs       Sma indicator and parity tests
  signals.rs          SmaCrossover signal object and parity tests
  backtest.rs         Functional reference implementation, test builds only
  sma.rs              Functional SMA reference, test builds only
  sma_crossover.rs    Functional crossover reference, test builds only
  utils.rs       Series shifting and its tests
docs/fixtures/   Frozen reference inputs, outputs, and verifier
```

## Tests and local checks

Run the Rust tests and fixture verifier with:

```sh
cargo test --offline
python3 docs/fixtures/verify_fixtures.py
```

The pre-commit hook checks formatting, offline tests, Clippy warnings, and
whitespace. Enable it after cloning and run it manually with:

```sh
git config --local core.hooksPath .githooks
.githooks/pre-commit
```

## Project conventions

- Keep each implementation stage on its own branch for comparison.
- Preserve the trading rules and use the same fixtures to check parity.
- Keep learning steps small and explain the Rust concepts they introduce.
- Exclude private names, code, paths, and dependencies on private repositories.
- Add new datasets only with clear source and redistribution terms.
- Leave changes in the working tree; the repository owner creates commits.
