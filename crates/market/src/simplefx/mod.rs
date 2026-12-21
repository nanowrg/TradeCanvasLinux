//! SimpleFX REST and WebSocket API client for TradeCanvas.
//!
//! Endpoints:
//! - REST base: `https://rest.simplefx.com`
//! - Auth: `POST /api/v3/auth/key`
//! - Instruments: `GET /utils/instruments.json`
//! - Candles: `GET /api/v3/candles`
//! - Quotes: `GET /api/v3/quotes`
//! - WebSocket quotes: `wss://web-quotes-core.simplefx.com/websocket/quotes`

pub const DEFAULT_SIMPLEFX_API_KEY: &str = "e6b8ab3f-7e79-4d24-9f8d-77a119b7010f";
pub const SIMPLEFX_REST_BASE: &str = "https://rest.simplefx.com";
pub const SIMPLEFX_WS_QUOTES: &str = "wss://web-quotes-core.simplefx.com/websocket/quotes";

use super::ports::context::MarketContext;
use super::ports::http::{Http, Request};
use super::venue::Venue;
use super::venue::candles::{Candles, NewestCandles};
use super::venue::info::{Caching, VenueInfo};
use super::venue::quotes::QuoteSource;
use super::venue::search::{Found, SearchResult, SymbolSearch};
use crate::error::ProviderError;
use degenview_market_core::{DataSource, Kline, Timeframe, VenueSymbol};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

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

#[derive(Debug, Clone, Serialize)]
struct AuthKeyRequest<'a> {
    #[serde(rename = "clientId")]
    client_id: &'a str,
    #[serde(rename = "clientSecret")]
    client_secret: &'a str,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SimpleFxAuthResponse {
    pub data: Option<SimpleFxTokenData>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SimpleFxTokenData {
    pub token: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SimpleFxCandle {
    pub time: i64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    #[serde(default)]
    pub volume: f64,
}

pub struct SimpleFxClient {
    config: SimpleFxConfig,
    http: Arc<dyn Http>,
}

impl SimpleFxClient {
    pub fn new(config: SimpleFxConfig, http: Arc<dyn Http>) -> Self {
        Self { config, http }
    }

    /// Authenticate with SimpleFX using the configured API key.
    pub fn authenticate(&self, client_id: &str) -> Result<String, String> {
        let url = format!("{}/api/v3/auth/key", self.config.rest_base);
        let body = serde_json::to_string(&AuthKeyRequest {
            client_id,
            client_secret: &self.config.api_key,
        })
        .map_err(|e| e.to_string())?;
        let req = Request::get(&url);
        let resp = self
            .http
            .post_json(&req, &body)
            .map_err(|e| e.to_string())?;
        let parsed: SimpleFxAuthResponse =
            serde_json::from_str(&resp.body).map_err(|e| e.to_string())?;
        parsed
            .data
            .map(|d| d.token)
            .ok_or_else(|| "missing token in SimpleFX auth response".to_owned())
    }

    /// Fetch instruments list from SimpleFX.
    pub fn instruments(&self) -> Result<serde_json::Value, String> {
        let url = format!("{}/utils/instruments.json", self.config.rest_base);
        let body = self
            .http
            .get(&Request::get(&url))
            .map_err(|e| e.to_string())?;
        serde_json::from_str(&body).map_err(|e| e.to_string())
    }

    /// Fetch candles for `symbol` and `timeframe` (e.g. "M1", "H1", "D1").
    pub fn candles(
        &self,
        symbol: &str,
        timeframe: &str,
        token: Option<&str>,
    ) -> Result<Vec<SimpleFxCandle>, String> {
        let url = format!(
            "{}/api/v3/candles?symbol={}&timeframe={}",
            self.config.rest_base, symbol, timeframe
        );
        let mut req = Request::get(&url);
        let auth_header;
        let headers;
        if let Some(tok) = token {
            auth_header = format!("Bearer {tok}");
            headers = [("Authorization", auth_header.as_str())];
            req.headers = &headers;
        }
        let body = self.http.get(&req).map_err(|e| e.to_string())?;
        serde_json::from_str(&body).map_err(|e| e.to_string())
    }
}

pub struct SimpleFx {
    client: SimpleFxClient,
}

impl SimpleFx {
    pub fn new(context: &MarketContext) -> Self {
        Self {
            client: SimpleFxClient::new(SimpleFxConfig::default(), context.http.clone()),
        }
    }
}

static INFO: VenueInfo = VenueInfo {
    id: DataSource::SimpleFx,
    caching: Caching::Never,
    pace: None,
};

impl Venue for SimpleFx {
    fn info(&self) -> &'static VenueInfo {
        &INFO
    }

    fn candles(&self) -> Candles<'_> {
        Candles::Newest(self)
    }

    fn search(&self) -> &dyn SymbolSearch {
        self
    }

    fn quotes(&self) -> Option<&dyn QuoteSource> {
        None
    }
}

impl NewestCandles for SimpleFx {
    fn fetch_newest(
        &self,
        symbol: &VenueSymbol,
        timeframe: Timeframe,
        _count: usize,
    ) -> Result<Vec<Kline>, ProviderError> {
        let tf = match timeframe {
            Timeframe::MINUTE_1 => "M1",
            Timeframe::MINUTE_5 => "M5",
            Timeframe::MINUTE_15 => "M15",
            Timeframe::MINUTE_30 => "M30",
            Timeframe::HOUR_1 => "H1",
            Timeframe::HOUR_4 => "H4",
            Timeframe::DAY_1 => "D1",
            Timeframe::WEEK_1 => "W1",
            _ => "H1",
        };
        let raw = self
            .client
            .candles(symbol.as_str(), tf, None)
            .map_err(|e| ProviderError::malformed(DataSource::SimpleFx, e))?;
        Ok(raw
            .into_iter()
            .map(|c| Kline {
                open_time: c.time,
                close_time: c.time,
                open: c.open,
                high: c.high,
                low: c.low,
                close: c.close,
                volume: c.volume,
            })
            .collect())
    }
}

impl SymbolSearch for SimpleFx {
    fn search_tickers(&self, query: &str) -> Result<Found, ProviderError> {
        const SYMBOLS: &[&str] = &[
            "EURUSD", "GBPUSD", "USDJPY", "USDCHF", "AUDUSD", "USDCAD", "NZDUSD",
            "XAUUSD", "XAGUSD", "BTCUSD", "ETHUSD", "SOLUSD", "US30", "SPX500", "NAS100",
        ];
        let q = query
            .trim()
            .strip_prefix("SIMPLEFX:")
            .or_else(|| query.trim().strip_prefix("simplefx:"))
            .unwrap_or(query.trim())
            .to_uppercase();
        let mut hits: Vec<SearchResult> = SYMBOLS
            .iter()
            .filter(|s| q.is_empty() || s.contains(&q))
            .map(|s| SearchResult::new(DataSource::SimpleFx, *s, format!("SIMPLEFX:{s}")))
            .collect();
        if !q.is_empty() && !SYMBOLS.contains(&q.as_str()) {
            hits.push(SearchResult::new(
                DataSource::SimpleFx,
                q.clone(),
                format!("SIMPLEFX:{q}"),
            ));
        }
        Ok(Found::answered(hits))
    }
}
