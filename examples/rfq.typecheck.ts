import type {
  RfqMakerPolicyDto,
  RfqPrepareBuyRequest,
  RfqSellPrepareRequest,
} from "@bitlightlabs/rgbldk-node-api-types";

import { u64 } from "@bitlightlabs/rgbldk-node-api-types";

const buy: RfqPrepareBuyRequest = {
  maker: "02" + "11".repeat(32),
  asset_id: "contract:real-baid64-from-node",
  channel_id: "22".repeat(32),
  rgb_amount: u64("9007199254740993"),
  max_invoice_msat: u64("20000000"),
  desired_validity_secs: 60,
};

const sell: RfqSellPrepareRequest = {
  maker: buy.maker,
  asset_id: buy.asset_id,
  channel_id: buy.channel_id,
  max_rgb_amount: u64("20"),
  max_carrier_msat: u64("5000000"),
  invoice: "lnbcrt...",
};

const policy: RfqMakerPolicyDto = {
  asset_rates: {
    [buy.asset_id]: {
      buy_msat_per_rgb_unit: u64("1000000"),
      sell_msat_per_rgb_unit: u64("1100000"),
    },
  },
  carrier_msat: u64("5000000"),
  quote_ttl_ms: u64("30000"),
  execution_window_ms: u64("60000"),
  height_margin: 144,
  final_cltv_delta: 40,
  maker_cltv_delta: 144,
};

const numericBuy: RfqPrepareBuyRequest = {
  ...buy,
  // @ts-expect-error RFQ wire quantities are decimal strings.
  rgb_amount: 9007199254740993,
};

const scalarPolicy: RfqMakerPolicyDto = {
  ...policy,
  // @ts-expect-error Rate maps contain structured bid/ask rates.
  asset_rates: { asset: "1000000" },
};

void [buy, sell, policy, numericBuy, scalarPolicy];
