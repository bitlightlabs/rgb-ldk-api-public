// Generated from rgb-ldk-node/crates/node-http/src/dto/rfq_maker.rs. Do not edit.

//! RFQ maker policy and runtime management HTTP DTOs. Every `u64` is a decimal string.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::serde_u64_decimal_string;

/// Per-asset bid/ask quote rate in millisatoshis per single RGB unit.
#[derive(Debug, Clone, Eq, PartialEq, Deserialize, Serialize, ToSchema)]
#[non_exhaustive]
#[serde(deny_unknown_fields)]
pub struct RfqAssetQuoteRateDto {
	/// Millisatoshis per RGB unit for requester Buy (`BtcToRgb`).
	#[serde(with = "serde_u64_decimal_string")]
	#[schema(value_type = String)]
	pub buy_msat_per_rgb_unit: u64,
	/// Millisatoshis per RGB unit for requester Sell (`RgbToBtc`).
	#[serde(with = "serde_u64_decimal_string")]
	#[schema(value_type = String)]
	pub sell_msat_per_rgb_unit: u64,
}

/// Maker pricing policy supporting per-asset bid/ask rates and an optional fallback rate.
#[derive(Debug, Clone, Eq, PartialEq, Deserialize, Serialize, ToSchema)]
#[non_exhaustive]
#[serde(deny_unknown_fields)]
pub struct RfqMakerPolicyDto {
	/// Per-asset bid/ask quote rates keyed by RGB contract id (baid64 `contract:...` or 64-char hex on input; baid64 on output).
	#[serde(default)]
	pub asset_rates: BTreeMap<String, RfqAssetQuoteRateDto>,
	/// Optional fallback bid/ask rate used when an asset is not present in `asset_rates`.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub default_rate: Option<RfqAssetQuoteRateDto>,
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
