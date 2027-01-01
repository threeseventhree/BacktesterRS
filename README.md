# BacktesterRS

A desktop trading strategy analysis and backtesting application built with Rust and Dioxus.

BacktesterRS allows you to organize trading strategies, analyze historical trade performance, and simulate prop firm challenges using Monte Carlo simulations.

## Screenshots

### Strategy Overview

![Strategy Overview](assets/strategy.png)

### Trade Data

![Trade Data](assets/data.png)

### Prop Firm Simulator

![Prop Firm Simulator](assets/prop-firm.png)

## Features

### Strategy Management
- Create and manage multiple trading strategies.
- Import historical trade data from CSV files.
- Configure instrument settings, including symbol, point value, currency, and quantity.
- Automatically save strategies locally using SQLite.

### Performance Analytics
- Win rate and loss rate.
- Profit factor and expectancy.
- Average and largest winning and losing trades.
- Net profit and total P&L.
- Maximum drawdown and drawdown percentage.
- Equity curve and drawdown analysis.

### Trade History
- Organize trades by trading date.
- View daily trade counts, wins, losses, and net P&L.
- Add individual trades with configurable reward and risk.
- Filter historical data by year.
- Inspect individual trades within each trading day.

### Prop Firm Simulator
- Configure custom prop firm challenge parameters.
- Set starting balance, profit target, and maximum drawdown.
- Configure static, end-of-day trailing, and intraday trailing drawdown rules.
- Set daily loss limits and trading day requirements.
- Run Monte Carlo simulations using historical trading performance.
- Analyze pass rates, failure rates, timeout rates, and average time to pass.

## Tech Stack

| Technology | Purpose |
|---|---|
| Rust | Core application logic |
| Dioxus | Desktop UI framework |
| Tailwind CSS | Styling |
| SQLite | Local data persistence |
| rusqlite | SQLite integration |
| Serde / Serde JSON | Data serialization |
| Chrono | Date and time handling |
| Rand | Monte Carlo simulation |

## Getting Started

### Requirements

- Rust and Cargo
- A supported desktop development environment

### Installation

Clone the repository:

```bash
git clone <repository-url>
cd backtester-rs
```

Run the application:

```bash
cargo run
```

For a release build:

```bash
cargo build --release
```

## Data Storage

Strategies are stored locally in an SQLite database.

On Windows, the database is located at:

```text
%APPDATA%\BacktesterRS\backtester.db
```

The database stores complete strategy information, including trade history and instrument settings. Data is loaded automatically when the application starts and saved as strategies are created or modified.

## Project Structure

```text
backtester-rs/
├── assets/
│   └── tailwind.css
├── src/
│   ├── components/
│   │   ├── dashboard/
│   │   ├── prop_firm/
│   │   └── ...
│   ├── models/
│   ├── services/
│   │   ├── analytics.rs
│   │   ├── csv_import.rs
│   │   ├── prop_firm_simulation.rs
│   │   └── storage.rs
│   └── main.rs
├── screenshots/
│   ├── strategy.png
│   ├── data.png
│   └── prop-firm.png
├── Cargo.toml
└── README.md
```

## Notes

- All strategy data is stored locally.
- Monte Carlo results are based on historical trading data and configurable challenge parameters.
- Prop firm simulation results are estimates, not guarantees of future performance.
- Challenge rules should be configured to match the specific firm's requirements.