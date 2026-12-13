//! SimpleFX REST and WebSocket API client for TradeCanvas.
//!
//! Endpoints:
//! - REST base: `https://rest.simplefx.com`
//! - Auth: `POST /api/v3/auth/key`
//! - Instruments: `GET /utils/instruments.json`
//! - Candles: `GET /api/v3/candles`
//! - Quotes: `GET /api/v3/quotes`
//! - WebSocket quotes: `wss://web-quotes-core.simplefx.com/websocket/quotes`

pub const DEFAULT_SIMPLEFX_API_KEY: &str = "5bcb04df-83cc-41d6-9848-ef550ea915af";
pub const SIMPLEFX_REST_BASE: &str = "https://rest.simplefx.com";
pub const SIMPLEFX_WS_QUOTES: &str = "wss://web-quotes-core.simplefx.com/websocket/quotes";

#[derive(Debug, Clone)]
pub struct SimpleFxConfig {
    pub api_key: String,
    pub rest_base: String,
    pub ws_quotes_url: String,
}

impl Default for SimpleFxConfig {
    fn default() -> Self {
        Self {
            api_key: DEFAULT_SIMPLEFX_API_KEY.to_owned(),
            rest_base: SIMPLEFX_REST_BASE.to_owned(),
            ws_quotes_url: SIMPLEFX_WS_QUOTES.to_owned(),
        }
    }
}
