// Generated from rgb-ldk-node/crates/node-http/src/dto/rfq.rs. Do not edit.

//! RFQ buy request and response DTOs. Every `u64` is a decimal string.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::serde_u64_decimal_string;
use super::rfq_diagnostics::RfqFailureDetails;

/// Standard error payload returned by all RFQ HTTP routes.
#[derive(Debug, Clone, Eq, PartialEq, Deserialize, Serialize, ToSchema)]
pub struct RfqErrorDto {
	/// Human-readable error message.
	pub error: String,
	/// Machine-readable snake_case RFQ error code, when applicable.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub code: Option<String>,
	/// Machine-readable snake_case quote rejection sub-reason, when applicable.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub reason: Option<String>,
	/// Structured local diagnostic snapshot when available.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub details: Option<RfqFailureDetails>,
}

/// Structured last-failure diagnostic on an RFQ execution.
///
/// On the maker, `detail` and `details` reflect the local diagnostic snapshot; on the
/// requester, they reflect the redacted diagnostic received from the peer (`details` omitted).
#[derive(Debug, Clone, Eq, PartialEq, Deserialize, Serialize, ToSchema)]
pub struct RfqFailureDto {
	/// Machine-readable snake_case RFQ error code.
	pub code: String,
	/// Machine-readable snake_case quote rejection sub-reason, when applicable.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub reason: Option<String>,
	/// Diagnostic detail (full locally on maker; coarse static text on requester).
	pub detail: String,
	/// Optional structured local diagnostic snapshot (omitted when absent or redacted).
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub details: Option<RfqFailureDetails>,
}

/// Requester prepare. There is no maker-price field.
#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[non_exhaustive]
pub struct RfqPrepareBuyRequest {
	/// Maker node id, hex-encoded.
	pub maker: String,
	/// RGB asset id: accepts standard baid64 `contract_id` (`contract:...`) or 64-char hex.
	#[serde(alias = "contract_id")]
	pub asset_id: String,
	#[serde(with = "serde_u64_decimal_string")]
	#[schema(value_type = String)]
	pub rgb_amount: u64,
	/// Maker-to-receiver channel id, hex-encoded.
	pub channel_id: String,
	#[serde(with = "serde_u64_decimal_string")]
	#[schema(value_type = String)]
	pub max_invoice_msat: u64,
	pub desired_validity_secs: u32,
}

/// Local invoice material. The invoice is not published yet.
#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[non_exhaustive]
pub struct RfqBuyPreparationDto {
	pub execution_id: String,
	pub payment_hash: String,
}

/// Confirmed maker terms. The requester does not supply these prices.
#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[non_exhaustive]
pub struct RfqTermsDto {
	pub quote_id: String,
	pub terms_hash: String,
	pub direction: String,
	pub maker: String,
	pub requester: String,
	pub asset_id: String,
	pub payment_hash: String,
	/// RGB quantity `R` in raw atomic units (`10^precision` atoms per display unit).
	#[serde(with = "serde_u64_decimal_string")]
	#[schema(value_type = String)]
	pub rgb_amount: u64,
	/// Direction-dependent BOLT11 invoice amount in millisatoshis:
	/// Buy (`BtcToRgb`) = ordinary BOLT11 amount `Q`; Sell (`RgbToBtc`) = merchant invoice amount `B`.
	#[serde(with = "serde_u64_decimal_string")]
	#[schema(value_type = String)]
	pub invoice_amount_msat: u64,
	/// BTC carrier `C` in millisatoshis attached to the RGB HTLC.
	#[serde(with = "serde_u64_decimal_string")]
	#[schema(value_type = String)]
	pub carrier_msat: u64,
	/// Maximum BTC routing fee in millisatoshis covered by the quote.
	#[serde(with = "serde_u64_decimal_string")]
	#[schema(value_type = String)]
	pub max_routing_fee_msat: u64,
	/// Quote confirmation deadline in Unix epoch milliseconds.
	#[serde(with = "serde_u64_decimal_string")]
	#[schema(value_type = String)]
	pub accept_before_unix_ms: u64,
	/// HTLC execution start deadline in Unix epoch milliseconds.
	#[serde(with = "serde_u64_decimal_string")]
	#[schema(value_type = String)]
	pub start_before_unix_ms: u64,
	/// Exclusive Bitcoin block height deadline.
	pub expires_at_height: u32,
	/// Final hop CLTV expiry delta in blocks.
	pub final_cltv_delta: u16,
	/// Maker hop CLTV expiry delta in blocks.
	pub maker_cltv_delta: u16,
}

/// One RFQ execution.
#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[non_exhaustive]
/// Execution quantities, including the nested terms' `rgb_amount`, use raw atomic RGB units.
pub struct RfqExecutionDto {
	pub execution_id: String,
	pub direction: String,
	pub local_role: String,
	pub phase: String,
	pub readiness: String,
	pub reconciliation: String,
	pub payment_hash: String,
	pub maker: String,
	pub requester: String,
	pub terms: Option<RfqTermsDto>,
	/// Direction-dependent BOLT11 invoice: locally published ordinary BTC invoice for Buy
	/// (`BtcToRgb`), or the original merchant BOLT11 invoice for Sell (`RgbToBtc`).
	pub invoice: Option<String>,
	pub liquidity_admission: String,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub last_failure: Option<RfqFailureDto>,
}

/// Ordinary BOLT11 published after the maker is armed.
#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[non_exhaustive]
pub struct RfqBuyInvoiceDto {
	pub execution_id: String,
	pub invoice: String,
	#[serde(with = "serde_u64_decimal_string")]
	#[schema(value_type = String)]
	pub amount_msat: u64,
	/// Remaining invoice validity in seconds from the read timestamp.
	pub expires_in_secs: u32,
}

/// Query parameters for `GET /rfq/executions`.
#[derive(Debug, Clone, Default, Deserialize, Serialize, ToSchema)]
pub struct RfqExecutionsQuery {
	/// Optional direction filter (`btc_to_rgb` or `rgb_to_btc`).
	#[serde(default)]
	pub direction: Option<String>,
	/// Optional local role filter (`maker` or `requester`).
	#[serde(default)]
	pub local_role: Option<String>,
	/// Optional phase filter (`preparing`, `armed`, `executing`, `settled`, `failed`, `cancelled`, `expired`).
	#[serde(default)]
	pub phase: Option<String>,
	/// Optional 64-char hex payment hash filter.
	#[serde(default)]
	pub payment_hash: Option<String>,
	/// Maximum number of executions to return in one page.
	#[serde(default)]
	pub limit: Option<usize>,
	/// Exclusive 32-char hex execution id cursor from the previous page's `X-Next-Cursor` header.
	#[serde(default)]
	pub cursor: Option<String>,
}

/// Reconciliation of one execution against engine evidence.
#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[non_exhaustive]
pub struct RfqReconciliationDto {
	pub execution_id: String,
	pub reconciliation: String,
	pub phase: String,
}
