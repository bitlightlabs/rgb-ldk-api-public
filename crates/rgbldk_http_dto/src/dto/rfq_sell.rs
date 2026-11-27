// Generated from rgb-ldk-node/crates/node-http/src/dto/rfq_sell.rs. Do not edit.

//! Sell RFQ HTTP bodies. Every amount is a decimal string.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::serde_u64_decimal_string;

/// Original merchant invoice and the requester's ceilings. There is no price field.
#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[non_exhaustive]
pub struct RfqSellPrepareRequest {
	/// Maker node id, hex-encoded 33 bytes.
	pub maker: String,
	/// RGB asset id: accepts standard baid64 `contract_id` (`contract:...`) or 64-char hex.
	#[serde(alias = "contract_id")]
	pub asset_id: String,
	/// Requester RGB channel id, hex-encoded 32 bytes.
	pub channel_id: String,
	#[serde(with = "serde_u64_decimal_string")]
	#[schema(value_type = String)]
	pub max_rgb_amount: u64,
	#[serde(with = "serde_u64_decimal_string")]
	#[schema(value_type = String)]
	pub max_carrier_msat: u64,
	/// Original BOLT11 invoice. Amountless and RGB invoices are refused.
	pub invoice: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[non_exhaustive]
pub struct RfqSellPreparationDto {
	/// Hex-encoded 16-byte execution id.
	pub execution_id: String,
	/// Merchant payment hash, hex-encoded.
	pub payment_hash: String,
	#[serde(with = "serde_u64_decimal_string")]
	#[schema(value_type = String)]
	pub merchant_amount_msat: u64,
}

/// Payment-context display. `R`, `C`, `B`, `F`, and the conversion principal stay separate.
#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[non_exhaustive]
pub struct RfqSellPaymentContextDto {
	pub execution_id: String,
	pub payment_hash: String,
	#[serde(with = "serde_u64_decimal_string")]
	#[schema(value_type = String)]
	pub rgb_amount: u64,
	#[serde(with = "serde_u64_decimal_string")]
	#[schema(value_type = String)]
	pub carrier_msat: u64,
	#[serde(with = "serde_u64_decimal_string")]
	#[schema(value_type = String)]
	pub merchant_amount_msat: u64,
	#[serde(with = "serde_u64_decimal_string")]
	#[schema(value_type = String)]
	pub tail_fee_msat: u64,
	#[serde(with = "serde_u64_decimal_string")]
	#[schema(value_type = String)]
	pub conversion_principal_msat: u64,
	/// `maker_btc`: the maker's BTC balance pays the tail fee.
	pub fee_bearer: String,
}
