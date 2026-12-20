# TradeCanvas (Fork de DegenView) — Progreso y Plan

## 1. Estado actual
- [x] **Fork creado:** Repositorio `degenview/degenview` clonado en `/home/wrg/Documentos/tradecanvas`.
- [x] **Proyecto anterior eliminado:** `/home/wrg/Documentos/LOCAL-TRADING-STATION` eliminado.
- [x] **Límite de CPU configurado:** `.cargo/config.toml` ajustado a `jobs = 3` (80% de 4 núcleos) para evitar saturación/errores en compilaciones futuras.
- [x] **Verificación de compilación inicial (`cargo check`):** Completada sin errores (32m 32s). El proyecto ya compila y puede ejecutarse con `cargo run` o `cargo run --release`.

## 2. Hallazgos en la arquitectura (`crates/market/src`)
- **Ya incluidos en DegenView:** `binance`, `bitget`, `bybit`, `okx`, `kraken`, `kucoin`, `gateio`, `mexc`, `coinbase`, `alpaca`, `oanda`, `tiingo`, `yahoo`, `polymarket`, `kalshi`, `hyperliquid`, y un módulo **`custom/`**.
- **Pendientes / en progreso:**
  1. **Gestor de APIs personalizadas (solo lectura):** Permitir al usuario configurar sus propias API keys/endpoints de forma local.
  2. **Bitget:** Habilitar soporte para API key propia en `crates/market/src/bitget` (actualmente endpoints públicos).
  3. **SimpleFX:**
     - [x] Cliente REST implementado en `crates/market/src/simplefx/mod.rs` (`SimpleFxClient`, `SimpleFxConfig`, API key configurada).
     - [ ] Registrar `DataSource::SimpleFx` y conectarlo en `venues.rs` / UI.
  4. **GitHub Actions:**
     - [x] Compilación solo manual (`workflow_dispatch`) con merge automático desde `upstream/main` antes de compilar.

## 3. Cómo retomar si se corta la sesión
1. Verificar que `cargo check` terminó sin errores.
2. Inspeccionar `crates/market/src/custom` y `crates/market/src/bitget` para seguir el patrón exacto de DegenView.
3. Implementar la UI/almacenamiento local de API keys personalizadas y completar el registro de **SimpleFX** en `venues.rs`.
