# TradeCanvas (Fork de DegenView) — Progreso y Plan

## 1. Estado actual
- [x] **Fork creado:** Repositorio `degenview/degenview` clonado en `/home/wrg/Documentos/tradecanvas`.
- [x] **Proyecto anterior eliminado:** `/home/wrg/Documentos/LOCAL-TRADING-STATION` eliminado.
- [x] **Límite de CPU configurado:** `.cargo/config.toml` ajustado a `jobs = 3` (80% de 4 núcleos) para evitar saturación/errores en compilaciones futuras.
- [x] **Verificación de compilación inicial (`cargo check`):** Completada sin errores (32m 32s). El proyecto ya compila y puede ejecutarse con `cargo run` o `cargo run --release`.

## 2. Hallazgos en la arquitectura (`crates/market/src`)
- **Ya incluidos en DegenView:** `binance`, `bitget`, `bybit`, `okx`, `kraken`, `kucoin`, `gateio`, `mexc`, `coinbase`, `alpaca`, `oanda`, `tiingo`, `yahoo`, `polymarket`, `kalshi`, `hyperliquid`, y un módulo **`custom/`**.
- **Pendientes por agregar / adaptar:**
  1. **Gestor de APIs personalizadas (solo lectura):** Permitir al usuario configurar sus propias API keys/endpoints de forma local.
  2. **Bitget:** Revisar si `crates/market/src/bitget` ya soporta credenciales propias o solo endpoints públicos, y habilitar soporte para API key propia si falta.
  3. **Bitunix:** Crear conector nuevo en `crates/market/src/bitunix` (solo lectura/análisis: velas, símbolos, etc.) y registrarlo en `venues.rs`.
  4. **SimpleFX:** Crear conector nuevo en `crates/market/src/simplefx` (solo lectura/análisis) y registrarlo en `venues.rs`.

## 3. Cómo retomar si se corta la sesión
1. Verificar que `cargo check` terminó sin errores.
2. Inspeccionar `crates/market/src/custom` y `crates/market/src/bitget` para seguir el patrón exacto de DegenView.
3. Implementar la UI/almacenamiento local de API keys personalizadas y los conectores de **Bitunix** y **SimpleFX**.
