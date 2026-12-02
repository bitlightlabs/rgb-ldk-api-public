use rgbldk_http_dto::{
    RfqErrorDto, RfqExecutionsQuery, RfqMakerPolicyResponse, RfqPrepareBuyRequest,
    RfqSellPaymentContextDto, RfqSellPrepareRequest, RfqSetMakerPolicyRequest,
};
use serde_json::{json, Value};

#[test]
fn buy_wire_preserves_u64_precision_and_contract_alias_but_rejects_numeric_amounts() {
    let mut body = json!({
        "maker": "maker",
        "contract_id": "contract:from-node",
        "channel_id": "channel",
        "rgb_amount": u64::MAX.to_string(),
        "max_invoice_msat": "9007199254740993",
        "desired_validity_secs": 60
    });

    let request: RfqPrepareBuyRequest = serde_json::from_value(body.clone()).unwrap();

    assert_eq!(request.rgb_amount, u64::MAX);
    assert_eq!(request.max_invoice_msat, 9_007_199_254_740_993);

    let wire = serde_json::to_value(request).unwrap();

    assert_eq!(wire["asset_id"], "contract:from-node");
    assert!(wire.get("contract_id").is_none());

    for invalid in [
        json!(1),
        json!("-1"),
        json!("18446744073709551616"),
        json!("1.5"),
    ] {
        body["rgb_amount"] = invalid;
        assert!(serde_json::from_value::<RfqPrepareBuyRequest>(body.clone()).is_err());
    }
}

#[test]
fn sell_retains_original_invoice_and_separates_carrier_tail_fee_and_principal() {
    let request: RfqSellPrepareRequest = serde_json::from_value(json!({
        "maker": "maker",
        "asset_id": "contract:from-node",
        "channel_id": "channel",
        "max_rgb_amount": "16",
        "max_carrier_msat": "5000000",
        "invoice": "original-bolt11"
    }))
    .unwrap();

    assert_eq!(
        serde_json::to_value(request).unwrap()["invoice"],
        "original-bolt11"
    );

    let context: RfqSellPaymentContextDto = serde_json::from_value(json!({
        "execution_id": "11".repeat(16),
        "payment_hash": "22".repeat(32),
        "rgb_amount": "16",
        "carrier_msat": "5000000",
        "merchant_amount_msat": "20000000",
        "tail_fee_msat": "5000",
        "conversion_principal_msat": "15005000",
        "fee_bearer": "maker_btc"
    }))
    .unwrap();

    assert_eq!(
        context.conversion_principal_msat,
        context.merchant_amount_msat + context.tail_fee_msat - context.carrier_msat
    );
    assert_eq!(
        serde_json::to_value(context).unwrap()["tail_fee_msat"],
        "5000"
    );
}

#[test]
fn maker_policy_round_trips_per_asset_bid_ask_and_explicit_disable() {
    let policy = json!({
        "asset_rates": {
            "contract:from-node": {
                "base_rgb_units": "100000000",
                "buy_msat": "9007199254740993",
                "sell_msat": null
            }
        },
        "carrier_msat": "5000000",
        "quote_ttl_ms": "30000",
        "execution_window_ms": "60000",
        "height_margin": 144,
        "final_cltv_delta": 18,
        "maker_cltv_delta": 48
    });

    let update: RfqSetMakerPolicyRequest =
        serde_json::from_value(json!({"policy": policy})).unwrap();

    assert_eq!(
        serde_json::to_value(update).unwrap(),
        json!({"policy": policy})
    );

    let disable: RfqSetMakerPolicyRequest =
        serde_json::from_value(json!({"policy": null})).unwrap();

    assert_eq!(
        serde_json::to_value(disable).unwrap()["policy"],
        Value::Null
    );

    let response: RfqMakerPolicyResponse = serde_json::from_value(json!({
        "enabled": false,
        "policy": null
    }))
    .unwrap();

    assert!(!response.enabled && response.policy.is_none());
}

#[test]
fn filters_and_error_codes_preserve_recovery_context() {
    let filter: RfqExecutionsQuery = serde_json::from_value(json!({
        "direction": "rgb_to_btc",
        "local_role": "requester",
        "phase": "armed",
        "payment_hash": "11".repeat(32),
        "limit": 20,
        "cursor": "22".repeat(16)
    }))
    .unwrap();

    assert_eq!(
        filter.cursor.as_deref(),
        Some("22222222222222222222222222222222")
    );
    assert_eq!(filter.limit, Some(20));

    let error: RfqErrorDto = serde_json::from_value(json!({
        "error": "check original attempt",
        "code": "outcome_unknown"
    }))
    .unwrap();

    assert_eq!(error.code.as_deref(), Some("outcome_unknown"));
}

#[test]
fn rational_rates_require_decimal_strings_and_reject_legacy_policy_fields() {
    use rgbldk_http_dto::RfqAssetQuoteRateDto;
    let rate =
        json!({"base_rgb_units": "100000000", "buy_msat": "9007199254740993", "sell_msat": null});
    for field in ["base_rgb_units", "buy_msat", "sell_msat"] {
        for invalid in [
            json!(1),
            json!("-1"),
            json!("18446744073709551616"),
            json!("1.5"),
        ] {
            let mut body = rate.clone();
            body[field] = invalid;
            assert!(serde_json::from_value::<RfqAssetQuoteRateDto>(body).is_err());
        }
    }
    for side in ["buy_msat", "sell_msat"] {
        let mut body = json!({"base_rgb_units": "100000000"});
        body[side] = json!("833333");
        let decoded: RfqAssetQuoteRateDto = serde_json::from_value(body).unwrap();
        assert_eq!(decoded.buy_msat.is_some(), side == "buy_msat");
        assert_eq!(decoded.sell_msat.is_some(), side == "sell_msat");
    }
    assert!(serde_json::from_value::<RfqAssetQuoteRateDto>(json!({
        "buy_msat_per_rgb_unit": "1", "sell_msat_per_rgb_unit": "1"
    }))
    .is_err());
    let body = json!({"policy": {
        "asset_rates": {}, "default_rate": rate, "carrier_msat": "1000", "quote_ttl_ms": "30000",
        "execution_window_ms": "60000", "height_margin": 144, "final_cltv_delta": 18, "maker_cltv_delta": 48
    }});
    assert!(serde_json::from_value::<RfqSetMakerPolicyRequest>(body).is_err());
}

#[test]
fn all_structured_diagnostic_variants_preserve_exact_amounts_and_tags() {
    use rgbldk_http_dto::RfqFailureDetails;
    let max = u64::MAX.to_string();
    let variants = [
        json!({"kind": "ceiling_exceeded", "field": "max_rgb_amount", "quoted": max, "ceiling": "9007199254740993"}),
        json!({"kind": "channel_capacity", "channel_id": "channel", "peer": "peer", "usable": true,
            "rgb_outbound": max, "required_rgb": "9007199254740993", "inbound_capacity_msat": max,
            "carrier_msat": "1000", "inbound_htlc_minimum_msat": "1", "inbound_htlc_maximum_msat": max}),
        json!({"kind": "tail_route_unavailable", "payee": "payee", "required_msat": max, "max_path_count": 1,
            "hint_count": 0, "router_error": "route unavailable", "channels_truncated": false,
            "channels": [{"channel_id": "channel", "peer": "peer", "peer_is_payee": true, "usable": false,
                "is_rgb": false, "outbound_msat": max, "next_outbound_htlc_limit_msat": max,
                "next_outbound_htlc_minimum_msat": "1"}]}),
        json!({"kind": "phase_transition", "operation": "confirm", "expected": "quoted", "actual_phase": "preparing",
            "handshake": "idle", "role": "maker", "direction": "rgb_to_btc", "has_terms": false, "has_plan": false,
            "prior_failure_code": "quote_rejected", "prior_failure_reason": "no_route", "prior_failure_detail": "route unavailable"}),
    ];
    for value in variants {
        let decoded: RfqFailureDetails = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(decoded).unwrap(), value);
    }
    assert!(serde_json::from_value::<RfqFailureDetails>(json!({
        "kind": "ceiling_exceeded", "field": "max_rgb_amount", "quoted": 1, "ceiling": "1"
    }))
    .is_err());
}

#[test]
fn execution_and_http_errors_keep_diagnostics_and_redacted_failures() {
    use rgbldk_http_dto::{RfqExecutionDto, RfqFailureDto};
    let failure = json!({"code": "quote_rejected", "reason": "no_route", "detail": "no route to destination",
        "details": {"kind": "ceiling_exceeded", "field": "max_rgb_amount", "quoted": "9007199254740993", "ceiling": "1"}});
    let body = json!({"execution_id": "execution", "direction": "rgb_to_btc", "local_role": "maker", "phase": "failed",
        "readiness": "not_ready", "reconciliation": "none", "payment_hash": "hash", "maker": "maker", "requester": "requester",
        "terms": null, "invoice": null, "liquidity_admission": "pending", "last_failure": failure});
    let execution: RfqExecutionDto = serde_json::from_value(body).unwrap();
    let wire = serde_json::to_value(execution).unwrap();
    assert_eq!(wire["last_failure"], failure);
    assert!(wire.get("last_error").is_none());
    let redacted: RfqFailureDto = serde_json::from_value(
        json!({"code": "quote_rejected", "reason": "no_route", "detail": "route unavailable"}),
    )
    .unwrap();
    assert!(serde_json::to_value(redacted)
        .unwrap()
        .get("details")
        .is_none());
    let error: RfqErrorDto = serde_json::from_value(json!({"error": "quote rejected", "code": failure["code"], "reason": failure["reason"], "details": failure["details"]})).unwrap();
    assert_eq!(error.reason.as_deref(), Some("no_route"));
    assert_eq!(
        serde_json::to_value(error).unwrap()["details"],
        failure["details"]
    );
}
