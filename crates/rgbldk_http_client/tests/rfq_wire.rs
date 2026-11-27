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
                "buy_msat_per_rgb_unit": "9007199254740993",
                "sell_msat_per_rgb_unit": "0"
            }
        },
        "carrier_msat": "5000000",
        "quote_ttl_ms": "30000",
        "execution_window_ms": "60000",
        "height_margin": 144,
        "final_cltv_delta": 18,
        "maker_cltv_delta": 40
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
