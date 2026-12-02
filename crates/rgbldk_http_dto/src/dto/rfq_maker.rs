// Generated from rgb-ldk-node/crates/node-http/src/dto/rfq_maker.rs. Do not edit.

//! RFQ maker policy and runtime management HTTP DTOs. Every `u64` is a decimal string.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{serde_opt_u64_decimal_string, serde_u64_decimal_string};

/// Per-asset bid/ask price for a shared quantity of raw atomic RGB units.
#[derive(Debug, Clone, Eq, PartialEq, Deserialize, Serialize, ToSchema)]
#[non_exhaustive]
#[serde(deny_unknown_fields)]
pub struct RfqAssetQuoteRateDto {
	/// Raw atomic RGB denominator, typically `10^precision` for one display unit.
	#[serde(with = "serde_u64_decimal_string")]
	#[schema(value_type = String)]
	pub base_rgb_units: u64,
	/// Millisatoshis per `base_rgb_units` for Buy; omitted or null disables Buy.
	#[serde(default, with = "serde_opt_u64_decimal_string")]
	#[schema(value_type = Option<String>)]
	pub buy_msat: Option<u64>,
	/// Millisatoshis per `base_rgb_units` for Sell; omitted or null disables Sell.
	#[serde(default, with = "serde_opt_u64_decimal_string")]
	#[schema(value_type = Option<String>)]
	pub sell_msat: Option<u64>,
}

/// Explicit per-asset rational prices; RGB quantities are raw atomic units.
#[derive(Debug, Clone, Eq, PartialEq, Deserialize, Serialize, ToSchema)]
#[non_exhaustive]
#[serde(deny_unknown_fields)]
pub struct RfqMakerPolicyDto {
	/// Per-asset bid/ask quote rates keyed by RGB contract id (baid64 `contract:...` or 64-char hex on input; baid64 on output).
	#[serde(default)]
	pub asset_rates: BTreeMap<String, RfqAssetQuoteRateDto>,
	/// Baseline BTC carrier amount in millisatoshis attached to the RGB HTLC.
	#[serde(with = "serde_u64_decimal_string")]
	#[schema(value_type = String)]
	pub carrier_msat: u64,
	/// Quote acceptance validity duration in milliseconds.
	#[serde(with = "serde_u64_decimal_string")]
	#[schema(value_type = String)]
	pub quote_ttl_ms: u64,
	/// Execution start window after quote issuance in milliseconds.
	#[serde(with = "serde_u64_decimal_string")]
	#[schema(value_type = String)]
	pub execution_window_ms: u64,
	/// Exclusive block-height safety margin above current best height (in blocks).
	pub height_margin: u32,
	/// Final hop CLTV expiry delta in blocks.
	pub final_cltv_delta: u16,
	/// Maker hop CLTV expiry delta in blocks; at least 48 (LDK forwarding minimum).
	#[schema(minimum = 48)]
	pub maker_cltv_delta: u16,
}

/// Current maker pricing policy state.
#[derive(Debug, Clone, Eq, PartialEq, Deserialize, Serialize, ToSchema)]
#[non_exhaustive]
pub struct RfqMakerPolicyResponse {
	/// Whether maker quoting is currently enabled.
	pub enabled: bool,
	/// Active maker pricing policy when `enabled` is `true`, or `null` when disabled.
	pub policy: Option<RfqMakerPolicyDto>,
}

/// Request body to atomically update or clear (`policy: null`) the active maker pricing policy.
#[derive(Debug, Clone, Eq, PartialEq, Deserialize, Serialize, ToSchema)]
#[non_exhaustive]
#[serde(deny_unknown_fields)]
pub struct RfqSetMakerPolicyRequest {
	/// New maker pricing policy, or `null` to disable maker quoting.
	#[serde(default)]
	pub policy: Option<RfqMakerPolicyDto>,
}
