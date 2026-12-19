// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
//! Binance USDⓈ-M futures adapters implementing the `robson-exec` ports.
//!
//! Relocated from `robsond` unchanged (ADR-0056 steps 1 and 3).

pub mod exchange;
pub mod market_data;
pub mod ohlcv;

#[cfg(test)]
mod conformance_tests;

pub use exchange::BinanceExchangeAdapter;
pub use market_data::{
    BinanceUsdmTradeFeed, MAINNET_MARKET_WS_ENDPOINT, TESTNET_MARKET_WS_ENDPOINT,
};
pub use ohlcv::BinanceOhlcvAdapter;
