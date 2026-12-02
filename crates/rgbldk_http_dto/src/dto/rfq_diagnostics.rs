// Generated from rgb-ldk-node/crates/ln-rfq-core/src/failure.rs. Do not edit.

use serde::{Deserialize, Serialize};

/// Wire-stable sub-reason for quote rejections.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum FailureReason {
	PolicyMissing,
	Ceiling,
	Capacity,
	ChannelUnknown,
	Identity,
	Amount,
	Window,
	NoRoute,
}

/// Snapshot of one local Lightning channel observed when planning a sell BTC tail fails.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[non_exhaustive]
pub struct TailChannelSnapshot {
	pub channel_id: String,
	pub peer: String,
	pub peer_is_payee: bool,
	pub usable: bool,
	pub is_rgb: bool,
	#[serde(with = "decimal")]
	#[schema(value_type = String)]
	pub outbound_msat: u64,
	#[serde(with = "decimal")]
	#[schema(value_type = String)]
	pub next_outbound_htlc_limit_msat: u64,
	#[serde(with = "decimal")]
	#[schema(value_type = String)]
	pub next_outbound_htlc_minimum_msat: u64,
}

/// Structured local observations captured at RFQ rejection points.
///
/// Every `u64` field serializes as a decimal string for JSON precision across clients.
/// Never sent across the peer wire boundary: `FailureBody::for_peer` strips this field.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[non_exhaustive]
pub enum RfqFailureDetails {
	TailRouteUnavailable {
		payee: String,
		#[serde(with = "decimal")]
		#[schema(value_type = String)]
		required_msat: u64,
		max_path_count: u8,
		hint_count: usize,
		router_error: String,
		channels: Vec<TailChannelSnapshot>,
		channels_truncated: bool,
	},
	ChannelCapacity {
		channel_id: String,
		peer: String,
		usable: bool,
		#[serde(with = "decimal")]
		#[schema(value_type = String)]
		rgb_outbound: u64,
		#[serde(default, with = "decimal_option", skip_serializing_if = "Option::is_none")]
		#[schema(value_type = Option<String>)]
		required_rgb: Option<u64>,
		#[serde(with = "decimal")]
		#[schema(value_type = String)]
		inbound_capacity_msat: u64,
		#[serde(default, with = "decimal_option", skip_serializing_if = "Option::is_none")]
		#[schema(value_type = Option<String>)]
		carrier_msat: Option<u64>,
		#[serde(with = "decimal")]
		#[schema(value_type = String)]
		inbound_htlc_minimum_msat: u64,
		#[serde(default, with = "decimal_option", skip_serializing_if = "Option::is_none")]
		#[schema(value_type = Option<String>)]
		inbound_htlc_maximum_msat: Option<u64>,
	},
	CeilingExceeded {
		field: String,
		#[serde(with = "decimal")]
		#[schema(value_type = String)]
		quoted: u64,
		#[serde(with = "decimal")]
		#[schema(value_type = String)]
		ceiling: u64,
	},
	PhaseTransition {
		operation: String,
		expected: String,
		actual_phase: String,
		handshake: String,
		role: String,
		direction: String,
		has_terms: bool,
		has_plan: bool,
		#[serde(default, skip_serializing_if = "Option::is_none")]
		prior_failure_code: Option<String>,
		#[serde(default, skip_serializing_if = "Option::is_none")]
		prior_failure_reason: Option<FailureReason>,
		#[serde(default, skip_serializing_if = "Option::is_none")]
		prior_failure_detail: Option<String>,
	},
}

mod decimal {
	use serde::de::Error;
	use serde::{Deserialize, Deserializer, Serializer};

	pub fn serialize<S: Serializer>(value: &u64, serializer: S) -> Result<S::Ok, S::Error> {
		serializer.collect_str(value)
	}

	pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u64, D::Error> {
		let text = String::deserialize(deserializer)?;
		text.parse::<u64>().map_err(D::Error::custom)
	}
}

mod decimal_option {
	use serde::de::Error;
	use serde::{Deserialize, Deserializer, Serializer};

	pub fn serialize<S: Serializer>(value: &Option<u64>, serializer: S) -> Result<S::Ok, S::Error> {
		match value {
			Some(v) => serializer.collect_str(v),
			None => serializer.serialize_none(),
		}
	}

	pub fn deserialize<'de, D: Deserializer<'de>>(
		deserializer: D,
	) -> Result<Option<u64>, D::Error> {
		Option::<String>::deserialize(deserializer)?
			.map(|text| text.parse::<u64>().map_err(D::Error::custom))
			.transpose()
	}
}
