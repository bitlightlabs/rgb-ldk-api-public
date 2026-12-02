# RFQ maker operator setup guide

This runbook walks through standing up an RFQ market maker node from scratch,
configuring its channels and liquidity topology, setting pricing policy,
verifying Buy and Sell flows, and running day-2 operations.

## Reader navigation

| Goal | Section |
| --- | --- |
| Understand maker capital flows and economics | [What a maker does](#what-a-maker-does) → [Economics](rfq-frontend-guide.md#economics) |
| Stand up and fund a maker node | [Task 1: Prepare the maker node](#task-1-node) |
| Plan and open RGB + BTC channels | [Task 2: Channel and liquidity topology](#task-2-topology) |
| Configure startup and live pricing policy | [Task 3: Pricing policy](#task-3-policy) → [Policy DTOs](rfq-frontend-guide.md#policy-dtos) |
| Run a minimal Buy and Sell smoke test | [Task 4: Smoke test](#task-4-smoke-test) |
| Monitor, replan, rebalance, and pause quoting | [Task 5: Day-2 operations](#task-5-day2) |
| Diagnose quote and execution failures | [Troubleshooting](#troubleshooting) → [Error recovery](rfq-frontend-guide.md#error-recovery) |

All HTTP paths below use the `/api/v1` prefix and match the
[OpenAPI specification](../generated/spec/openapi.json) and the
[tested TypeScript examples](../examples/rfq.ts).

## What a maker does

An RFQ maker bridges an RGB asset on a direct RGB Lightning channel with plain
BTC on the ordinary Lightning network, using a single payment hash and one
atomic HTLC chain:

- **Buy (`btc_to_rgb`)**: an external BTC payer routes `Q` BTC to the maker; the
  maker delivers `R` RGB plus BTC carrier `C` to the requester on their RGB
  channel. The maker's net position change is **−R RGB** and **+(Q − C) BTC**.
- **Sell (`rgb_to_btc`)**: the requester sends `R` RGB plus BTC carrier `C` to
  the maker; the maker forwards `B + F` BTC across the BTC Lightning network so
  an external merchant receives `B` BTC. The maker pays the BTC tail routing fee
  `F` (`fee_bearer: "maker_btc"`). The maker's net position change is **+R RGB**
  and **−(B + F − C) BTC**.

For full symbol definitions, rounding rules, and worked examples, see
[Economics](rfq-frontend-guide.md#economics).

## Tasks

<a id="task-1-node"></a>

### Task 1: Prepare the maker node

#### Prerequisites

- A host running `rgbldkd` with an Esplora-compatible chain indexer
  (`--esplora-url`; Electrum is not supported for RGB).
- A reachable Lightning P2P listening address (`--ldk-listen`) and an
  authenticated HTTP control-plane endpoint (`--listen` with
  `--control-http-token` / `RGBLDK_CONTROL_HTTP_TOKEN` or
  `--control-http-token-file` / `RGBLDK_CONTROL_HTTP_TOKEN_FILE`).
- On-chain BTC to fund channels and cover on-chain fees, plus the RGB asset(s)
  the maker intends to quote.

#### Steps

1. **Start and unlock `rgbldkd` with RGB enabled.** Include `--rgb-enabled`,
   `--network`, `--esplora-url`, `--ldk-listen`, and your HTTP token flag.
   Optionally supply `--rfq-maker-policy-config <path>` (or
   `RGBLDKD_RFQ_MAKER_POLICY_CONFIG`) to enable quoting at boot.

   > **HTLC interception is automatic:** every node enables intercept-HTLC
   > acceptance at startup. You do not need to restart the daemon to turn maker
   > quoting on later via `PUT /api/v1/rfq/maker/policy`. Unowned intercepted
   > HTLCs fail closed when no active RFQ, LSPS2, or swap authorization matches.

2. **Confirm the node is running and record its identity.**
   - `GET /api/v1/healthz` and `GET /api/v1/readyz`
   - `GET /api/v1/status` (confirm the node is running and synced)
   - `GET /api/v1/node_id` (record the 66-hex compressed public key; requesters
     pass this as `maker`)
3. **Fund the on-chain BTC wallet.**
   - Generate an address with `POST /api/v1/wallet/address/new` (or read
     `GET /api/v1/wallet/address/current`).
   - Send on-chain BTC to that address, wait for confirmation, sync with
     `POST /api/v1/wallet/sync`, and verify spendable funds via
     `GET /api/v1/balances`.
4. **Provision the RGB asset(s) on the maker.**
   - To **issue** a new asset on the maker, call `POST /api/v1/rgb/contracts/issue`.
   - To **receive** an existing asset, import the issuer/contract if needed
     (`POST /api/v1/rgb/issuers/import`, `POST /api/v1/rgb/contracts/import`),
     create an on-chain RGB invoice (`POST /api/v1/rgb/onchain/invoice/create`),
     and accept the consignment (`POST /api/v1/rgb/onchain/receive`).
   - Run `POST /api/v1/rgb/sync`, then verify the contract ID and balance with
     `GET /api/v1/rgb/contracts` and
     `GET /api/v1/rgb/contract/{contract_id}/balance`.
5. **Check RGB-domain UTXO capacity for channel funding.**
   - Inspect `GET /api/v1/rgb/utxos` and `GET /api/v1/rgb/utxos/summary`.
   - If the RGB wallet needs additional plain BTC UTXOs to anchor or fund
     colored channels, create them with `POST /api/v1/rgb/utxos/top_up` or
     `POST /api/v1/rgb/utxos/fund` and wait for confirmation.

#### Verification

- `GET /api/v1/readyz` succeeds and `GET /api/v1/status` shows the expected
  chain height.
- `GET /api/v1/balances` shows confirmed on-chain BTC sufficient for your
  planned BTC and RGB channels.
- `GET /api/v1/rgb/contract/{contract_id}/balance` shows the expected RGB
  inventory on-chain.

#### Failure Handling

- If `GET /api/v1/readyz` reports the node is locked or not ready, unlock the
  daemon and re-check `GET /api/v1/status`.
- If RGB endpoints are unavailable, verify `rgbldkd` was started with
  `--rgb-enabled` and an Esplora chain source (`--esplora-url`).

<a id="task-2-topology"></a>

### Task 2: Channel and liquidity topology

#### Prerequisites

Complete [Task 1](#task-1-node). Obtain each requester's 66-hex node ID and P2P
address, and identify the public BTC routing peer(s) the maker will connect to.

```mermaid
flowchart LR
    Payer["External BTC payer"] -- "Q BTC (ordinary LN)" --> Relay["BTC routing peer(s)"]
    Relay -- "Inbound BTC >= Q (Buy)<br/>Outbound BTC >= B + F (Sell)" --> Maker["RFQ Maker node"]
    Maker -- "Private RGB channel<br/>Buy: R RGB + C BTC<br/>Sell: receives R RGB + C BTC" --> Req["Requester node"]
    Maker -- "B + F BTC (Sell tail)" --> Relay
    Relay -- "B BTC" --> Merchant["External BTC merchant"]
```

#### Steps

1. **Open the BTC channel(s) between the maker and the Lightning network.**
   - Connect to your BTC routing peer(s) with `POST /api/v1/peers/connect`, then
     open a plain BTC channel via `POST /api/v1/channel/open` (`OpenChannelRequest`
     with `rgb: null`).
   - **Announcement:** set `"announce": true` on BTC channels to routing peers
     so external BTC payers can discover a route to the maker for Buy, and so
     the maker can route Sell tails across the public graph.
   - **Buy BTC side (`btc_to_rgb`):** external payers must route `Q` BTC to the
     maker. Ensure the maker has **inbound BTC liquidity `>= Q`** on its BTC
     channel(s) (for example, by having a peer open a channel to the maker,
     pushing initial BTC with `push_to_counterparty_msat`, or rebalancing).
     During Buy, the requester's published BOLT11 invoice embeds an intercept
     route hint pointing at the maker's node ID so payers route through the
     maker.
   - **Sell BTC side (`rgb_to_btc`):** the maker forwards `B + F` BTC to the
     merchant. Ensure the maker has **outbound BTC liquidity `>= B + F`** on a
     path that can reach target merchants.
   - If supporting both Buy and Sell on the same BTC channel, size the channel
     with balanced inbound and outbound BTC capacity.

2. **Open the RGB channel between the maker and each requester.**
   - Connect to the requester (`POST /api/v1/peers/connect`) and call
     `POST /api/v1/channel/open` with `OpenChannelRequest` and its `rgb`
     (`RgbOpenChannelRequest`) block:
     - `contract_id`: the baid64 RGB contract ID (`contract:...`).
     - `asset_amount`: decimal-string RGB quantity to commit into the channel.
     - `color_context_data`: consignment endpoint URL (`http(s)://...`) the
       counterparty fetches the funding consignment from.
     - `announce`: omit or set `false` (private). **RGB edge channels do not
       need to be announced.** Buy uses the invoice's intercept route hint, and
       Sell sends the first hop directly from the requester to the maker.
   - **Which side holds RGB:**
     - **For Buy (`btc_to_rgb`):** the **maker** must hold outbound RGB `>= R`
       on the channel. Have the maker open the channel with `asset_amount` on
       the maker's side (`push_asset_amount: "0"` or omitted).
     - **For Sell (`rgb_to_btc`):** the **requester** must hold outbound RGB
       `>= R` on the channel. The requester acquires this either from previous
       Buy executions, by opening an RGB channel to the maker itself, or by
       having the maker push initial RGB via `push_asset_amount` (which also
       requires `push_to_counterparty_msat` to cover the counterparty's channel
       reserve plus spendable BTC).
   - **BTC carrier and channel reserve:** even when opening a maker-funded
     Buy-only channel, pushing a small BTC buffer via
     `push_to_counterparty_msat` ensures the requester's side covers its
     `unspendable_punishment_reserve` and can later attach carrier `C` for Sell
     without hitting reserve limits.

3. **Wait for confirmations and verify channel usability.**
   - Poll `GET /api/v1/channels` until both the BTC channel(s) and the RGB
     channel report `is_channel_ready: true` and `is_usable: true`.
   - Record the RGB channel's 64-hex `channel_id` (not `user_channel_id`).
     Requesters pass `channel_id` in `RfqPrepareBuyRequest` and
     `RfqSellPrepareRequest`.

> **Quote-time admission vs execution-time forward:** RFQ liquidity admission is
> `quote_budget` only — the maker checks current channel balances and carrier
> constraints at quote time without hard-reserving capacity. Insufficient
> liquidity at quote time rejects the quote (`code: "quote_rejected"`). If
> concurrent payments drain capacity after confirmation, the later HTLC forward
> fails at execution time rather than silently overcommitting.

> **Multi-path recipients in Buy:** if a requester also has an unrelated public
> BTC channel, ordinary BTC wallets may try to route directly to the requester
> and bypass the maker. Direct plain-BTC delivery on another channel is refused
> by the RFQ receive guard; payers in that topology must constrain the final hop
> to the quoted maker (for example, LND `last_hop_pubkey`).

#### Verification

- `GET /api/v1/channels` on the maker shows:
  - Public BTC channel(s) usable with inbound BTC `>= Q` (Buy) and/or outbound
    BTC `>= B + F` (Sell).
  - RGB channel to the requester usable, showing the expected `contract_id`,
    `channel_id`, and local/remote RGB balances.
- For public BTC reachability, verify the maker's announced channel appears in
  `GET /api/v1/network_graph/channels`.

#### Failure Handling

- If `POST /api/v1/channel/open` fails due to RGB UTXO selection, inspect
  `GET /api/v1/rgb/utxos` and top up or specify `funding_utxos` /
  `funding_utxo_policy`.
- If a channel stays `is_usable: false`, check peer connectivity via
  `GET /api/v1/peers` and confirm the funding transaction has reached the
  required block depth.

<a id="task-3-policy"></a>

### Task 3: Pricing policy

#### Prerequisites

Complete [Task 2](#task-2-topology). Review
[Task 4: Configure and hot-update maker policy](rfq-frontend-guide.md#task-4-policy)
and [Policy DTOs](rfq-frontend-guide.md#policy-dtos) for the complete request
and response schemas.

#### Steps

1. **Choose startup file vs runtime HTTP configuration (one shared schema):**
   - Both the startup file and HTTP `PUT /api/v1/rfq/maker/policy` use the
     **same policy schema (`RfqMakerPolicyDto`)**. The **only** difference is
     the outer wrapper:
     - **Startup file** (`rgbldkd run --rfq-maker-policy-config policy.json` or
       `RGBLDKD_RFQ_MAKER_POLICY_CONFIG=policy.json`): contains the **bare**
       policy object (no `{ "policy": ... }` wrapper).
     - **Runtime HTTP** (`PUT /api/v1/rfq/maker/policy` with
       `RfqSetMakerPolicyRequest`): wraps the same policy object in
       `{ "policy": { ... } }`.
   - **Encoding rules (both file and HTTP):**
     - High-precision `u64` fields (`base_rgb_units`, `buy_msat`, `sell_msat`,
       `carrier_msat`, `quote_ttl_ms`, `execution_window_ms`) **must be decimal
       strings**; JSON integers are rejected. Decimal strings avoid silent
       precision loss on values above 2^53−1 in common JSON and JavaScript
       tooling.
     - Small block-count fields (`height_margin`, `final_cltv_delta`,
       `maker_cltv_delta`) remain JSON integers.
     - `asset_rates` keys accept either standard baid64 `contract:...` or
       64-hex (HTTP responses always emit baid64).
     - Strict schema validation (`deny_unknown_fields`): unknown or legacy
       field names are rejected.
   - **Persistence rule:** HTTP updates replace the live **in-memory** policy
     only and do not rewrite the startup file. A daemon restart re-reads the
     startup file, so keep your managed startup file in sync with any permanent
     HTTP policy changes.

2. **Set explicit per-asset rational rates and one-sided quoting rules:**
   - Pricing is configured strictly per asset in `asset_rates` (there is no
     global fallback rate; any asset absent from `asset_rates` is rejected with
     `reason: "policy_missing"`).
   - Each asset entry uses `RfqAssetQuoteRateDto`:
     `{ "base_rgb_units": "...", "buy_msat": "..." | null, "sell_msat": "..." | null }`.
     - `base_rgb_units`: shared positive denominator in **raw atomic RGB units**
       (typically `10^precision` for one display unit).
     - `buy_msat`: millisatoshis per `base_rgb_units` for requester Buy
       (`btc_to_rgb`, maker sells RGB).
     - `sell_msat`: millisatoshis per `base_rgb_units` for requester Sell
       (`rgb_to_btc`, maker buys RGB).
   - **One-sided quoting:** omit a direction or set it to `null` to disable
     quoting in that direction while keeping the other active. Zero (`"0"`) is
     **invalid** and rejected; `base_rgb_units` and every enabled numerator
     must be positive, and at least one side must be enabled.
   - **Spread and rounding:** inverted spreads (`buy_msat < sell_msat`) are
     allowed. Quote math uses checked `u128` ceiling division (`ceil_div`)
     without GCD normalization.

3. **Size the operational parameters safely:**
   - `maker_cltv_delta`: **must be `>= 48` blocks** (LDK forwarding minimum,
     enforced by OpenAPI; smaller values return HTTP 400 and leave the active
     policy unchanged). A recommended starting value is `144` blocks, paired
     with `final_cltv_delta: 40`.
   - `carrier_msat`: baseline BTC carrier attached to the RGB HTLC (must be
     `> 0`; e.g., `"5000000"` msat = 5,000 sat). Ensure it is large enough to
     clear channel HTLC minimums while leaving room under requester ceilings.
   - `quote_ttl_ms`: how long a requester has to confirm a quote (must be `> 0`;
     e.g., `"60000"`–`"180000"` ms).
   - `execution_window_ms`: window from quote issuance for HTLC execution to
     start (must be `>= quote_ttl_ms`; e.g., `"120000"`–`"300000"` ms).
   - `height_margin`: exclusive block-height safety margin above the current tip
     (must be `> 0`; e.g., `10`–`40` blocks).

Example startup file (`policy.json`, bare policy object):

```json
{
  "asset_rates": {
    "contract:<baid64-contract-id>": {
      "base_rgb_units": "100000000",
      "buy_msat": "833333",
      "sell_msat": "830000"
    }
  },
  "carrier_msat": "5000000",
  "quote_ttl_ms": "180000",
  "execution_window_ms": "300000",
  "height_margin": 40,
  "final_cltv_delta": 40,
  "maker_cltv_delta": 144
}
```

Example live update via `PUT /api/v1/rfq/maker/policy` (same schema inside the
`{ "policy": ... }` wrapper; omit or set a side to `null` for one-sided
quoting):

```json
{
  "policy": {
    "asset_rates": {
      "contract:<baid64-contract-id>": {
        "base_rgb_units": "100000000",
        "buy_msat": "833333",
        "sell_msat": "830000"
      }
    },
    "carrier_msat": "5000000",
    "quote_ttl_ms": "180000",
    "execution_window_ms": "300000",
    "height_margin": 40,
    "final_cltv_delta": 40,
    "maker_cltv_delta": 144
  }
}
```

#### Verification

Call `GET /api/v1/rfq/maker/policy` and verify `enabled: true`, baid64 keys in
`policy.asset_rates`, expected bid/ask rates, and `maker_cltv_delta >= 48`.

#### Failure Handling

- HTTP `400` with `code: "invalid_argument"` indicates malformed JSON or a
  numeric JSON value where a `u64` decimal string was expected.
- HTTP `400` with `code: "quote_rejected"` (or an omitted `code` on asset key
  parsing) preserves the previously active policy; fix the offending field and
  retry `PUT /api/v1/rfq/maker/policy`.

<a id="task-4-smoke-test"></a>

### Task 4: Smoke test

#### Prerequisites

Complete [Task 1](#task-1-node)–[Task 3](#task-3-policy) with at least one
requester node sharing a usable RGB channel with the maker, plus an external BTC
wallet/merchant reachable over the maker's BTC channel(s).

#### Steps

1. **Verify a small Buy (`btc_to_rgb`) end to end:**
   - On the requester node, follow [Task 2: Buy](rfq-frontend-guide.md#task-2-buy)
     (`POST /api/v1/rfq/buy/prepare` → `quote` → `confirm` → `invoice`) with a
     small `rgb_amount` (in raw atomic RGB units) and `max_invoice_msat`
     covering `carrier_msat + ceil(rgb_amount * buy_msat / base_rgb_units)`.
   - Pay the published ordinary BOLT11 invoice from an external BTC wallet.
   - On the **maker** node, query:
     `GET /api/v1/rfq/executions?local_role=maker&direction=btc_to_rgb&limit=10`
     and inspect the matching `execution_id` via
     `GET /api/v1/rfq/executions/{execution_id}`.

2. **Verify a small Sell (`rgb_to_btc`) end to end:**
   - Obtain a small ordinary amount-bearing BTC BOLT11 invoice from an external
     merchant (ensuring the requester holds outbound RGB `>= R` and spendable
     BTC `>= C` on the RGB channel).
   - On the requester node, follow
     [Task 3: Sell](rfq-frontend-guide.md#task-3-sell)
     (`POST /api/v1/rfq/sell/prepare` → `quote` → `confirm` → `context` →
     `execute`).
   - On the **maker** node, query:
     `GET /api/v1/rfq/executions?local_role=maker&direction=rgb_to_btc&limit=10`
     and inspect the matching `execution_id` via
     `GET /api/v1/rfq/executions/{execution_id}`.

#### Verification

- Both executions reach `phase: "settled"` and `reconciliation: "resolved"` on
  the maker (and on the requester).
- `GET /api/v1/channels` on the maker confirms:
  - After Buy: maker local RGB decreased by `R`, and maker BTC balance increased
    by `Q − C`.
  - After Sell: maker local RGB increased by `R`, and maker BTC balance
    decreased by `B + F − C`.

#### Failure Handling

If either smoke test fails or stalls in `preparing` / `armed` / `executing`,
inspect `last_failure` (`code`, `reason`, `detail`, `details`), `phase`,
`readiness`, and `reconciliation` on both nodes and consult
[Troubleshooting](#troubleshooting).

<a id="task-5-day2"></a>

### Task 5: Day-2 operations

#### Prerequisites

Active maker node with monitoring and authenticated access to `/api/v1/...`.

#### Steps

1. **Monitor executions and lifecycle events:**
   - Poll `GET /api/v1/rfq/executions?local_role=maker&limit=50` using
     `X-Next-Cursor` pagination (see
     [Task 5: Query, filter and page through executions](rfq-frontend-guide.md#task-5-listing)).
     Filter by `phase=executing`, `phase=failed`, or `payment_hash` for focused
     views.
   - Subscribe to the persistent ordered event queue via
     `POST /api/v1/events/wait_next` and acknowledge each event with
     `POST /api/v1/events/handled` (`RfqQuoted`, `RfqArmed`, `RfqSettled`,
     `RfqFailed`, `RfqExpired`; see
     [Event reference](rfq-frontend-guide.md#event-reference)). Treat event
     consumption as idempotent and refresh execution state via `GET`.

2. **Replan a Sell BTC tail before execution:**
   - If the BTC network topology or fee environment changes after a Sell quote
     is issued but before the requester submits execution, call
     `POST /api/v1/rfq/sell/{execution_id}/replan-tail` on the maker node (see
     [Task 6](rfq-frontend-guide.md#task-6-recovery)). Once execution is
     in-flight or unknown, replanning is refused and the stored route is
     retained.

3. **Handle uncertain or stuck executions:**
   - Follow [Task 6: Recover, reconcile, cancel or replan](rfq-frontend-guide.md#task-6-recovery):
     call `POST /api/v1/rfq/executions/{execution_id}/reconcile` to inspect
     authoritative engine evidence, or
     `POST /api/v1/rfq/executions/{execution_id}/cancel` to cancel an unbound
     `preparing` or `armed` execution.

4. **Rebalance RGB and BTC liquidity:**
   - Track per-channel RGB balances and BTC inbound/outbound capacity via
     `GET /api/v1/channels` and `GET /api/v1/balances`.
   - Use spread adjustments or **one-sided quoting** (omitting the depleted
     direction or setting it to `null` via `PUT /api/v1/rfq/maker/policy`) to
     steer flow back toward target inventory without taking the maker offline.
   - For structural imbalance, open additional BTC or RGB channels or rebalance
     BTC channels on the ordinary Lightning network.

5. **Pause or disable quoting cleanly:**
   - Call `PUT /api/v1/rfq/maker/policy` with `{ "policy": null }`.
   - New quote requests immediately return `quote_rejected`, while already
     armed or executing exchanges continue their normal settlement and monitor
     lifecycle.

#### Verification

- `GET /api/v1/rfq/maker/policy` reports `enabled: false, policy: null` after
  pausing.
- Event consumers acknowledge events promptly so the persistent event queue does
  not accumulate backlogs.

#### Failure Handling

- Never delete or reset node storage while executions are `armed`, `executing`,
  or `outcome_unknown`. Always reconcile first using
  [Task 6](rfq-frontend-guide.md#task-6-recovery).

## Troubleshooting

Use `RfqExecutionDto.last_failure` (`RfqFailureDto`: `code`, `detail`,
`reason?`, `details?`) and HTTP `RfqErrorDto` (`error`, `code?`, `reason?`,
`details?`) together with maker node logs to diagnose rejections.

> **Wire redaction:** The **maker** node's HTTP responses and `last_failure`
> records include the full structured `details` diagnostic snapshot
> (`RfqFailureDetails`). When a rejection is relayed over the wire to a
> **requester**, it is redacted to coarse `detail` text with `details` omitted
> so maker channel balances and routing topology are never exposed externally.
> Always inspect the **maker's** `GET /api/v1/rfq/executions/{execution_id}`
> when troubleshooting maker-side rejections.

For the full HTTP error status matrix and `RfqFailureDetails` schema, see
[Error recovery](rfq-frontend-guide.md#error-recovery).

| Symptom / error | Likely cause | Fix |
| --- | --- | --- |
| Daemon exits at startup with `--rfq-maker-policy-config <path>: ...` | Malformed startup policy file: JSON integer in a `u64` string field, unknown/legacy field (`deny_unknown_fields`), `"0"` in a rate field, invalid asset key, empty `asset_rates`, or `maker_cltv_delta < 48`. | Fix the startup policy file using the exact schema from [Task 3](#task-3-policy); the startup error message names the failing field or constraint. |
| `quote_rejected` (`reason: "policy_missing"`, HTTP 400) | Maker quoting is disabled (`enabled: false`), `asset_id` is absent from `asset_rates`, or the requested direction (`buy_msat` / `sell_msat`) is omitted/`null`. | Check `GET /api/v1/rfq/maker/policy` and configure a positive rational rate for the asset and direction via `PUT /api/v1/rfq/maker/policy`. |
| `quote_rejected` (`reason: "no_route"`, HTTP 400) | Maker could not find a BTC tail route to the merchant for Sell. Maker `details.kind: "tail_route_unavailable"` includes `payee`, `required_msat`, `router_error`, and `channels` (`TailChannelSnapshot[]`). | Inspect `details.channels` and `details.router_error` on the maker; ensure outbound BTC capacity `>= B + F` and a routable public path to the merchant (or call `replan-tail` after topology recovers). |
| `quote_rejected` (`reason: "channel_unknown"`, HTTP 400) | Requester passed `user_channel_id` instead of 64-hex `channel_id`, or the RGB channel is not yet `is_usable: true` (peer offline / unconfirmed). | Check `GET /api/v1/channels` on both nodes, reconnect peer if needed, and supply the 64-hex `channel_id`. |
| `quote_rejected` (`reason: "identity"`, HTTP 400) | The RGB channel is funded with a different `contract_id` than the requested `asset_id`. | Use the `channel_id` that holds the requested RGB contract. |
| `quote_rejected` (`reason: "capacity"`, HTTP 400) | Edge channel RGB outbound `< R` or carrier admission failed (inbound BTC capacity / HTLC min-max / reserve). Maker `details.kind: "channel_capacity"` shows `rgb_outbound`, `required_rgb?`, `inbound_capacity_msat`, `carrier_msat?`, and HTLC bounds. | Inspect `details` on the maker and `GET /api/v1/channels`; rebalance RGB/BTC capacity or adjust `carrier_msat`. |
| `quote_rejected` (`reason: "ceiling"`, HTTP 400) | Maker's quoted `Q` (Buy) or required `R` / `C` (Sell) exceeds the requester's `max_invoice_msat`, `max_rgb_amount`, or `max_carrier_msat`. Maker `details.kind: "ceiling_exceeded"` shows `field`, `quoted`, and `ceiling`. | Review maker rational rates and `carrier_msat`, or have the requester raise its ceiling if the quoted price is acceptable. |
| HTTP 400 on `PUT /api/v1/rfq/maker/policy`, or payment fails with `IncorrectCLTVExpiry` | `maker_cltv_delta` is below the 48-block LDK forwarding minimum (older nodes may accept the policy at `PUT` time and fail at forward time). | Set `maker_cltv_delta >= 48` (recommended `144`, `final_cltv_delta: 40`) and update both live policy and startup config file. |
| `invalid_argument` (HTTP 400) | Malformed JSON body, unknown/legacy field name, missing required field, or numeric JSON value passed for a `u64` decimal-string field. | Encode all HTTP RFQ `u64` fields as decimal strings matching `^[0-9]+$` and remove legacy field names. |
| Buy payment fails / never hits maker | Recipient also has an unrelated public BTC channel and the payer routed directly around the maker; the RFQ receive guard refuses plain-BTC delivery. | Have the external BTC payer constrain its final routing peer to the quoted maker (e.g., LND `last_hop_pubkey`). |
| `phase_rejected` (HTTP 409) on cancel or `replan-tail` | Execution is already `executing` or terminal (or already bound on the engine). Local `details.kind: "phase_transition"` reports `operation`, `expected`, `actual_phase`, `handshake`, and any `prior_failure_*`. | Refresh via `GET /api/v1/rfq/executions/{execution_id}`; let bound HTLCs settle or fail naturally rather than retrying cancel/replan. |
| `engine_rejected` / `settlement_failed` (HTTP 502) or `outcome_unknown` (HTTP 503) | Post-quote channel capacity changed, forward rejected, or engine snapshot temporarily unavailable. | Call `POST /api/v1/rfq/executions/{execution_id}/reconcile` and follow [Task 6](rfq-frontend-guide.md#task-6-recovery) before taking further action. |
| `expired` (HTTP 410) | `accept_before_unix_ms`, `start_before_unix_ms`, or `expires_at_height` elapsed before confirmation/execution. | Increase `quote_ttl_ms`, `execution_window_ms`, or `height_margin` if expiries happen under normal latency, and start a fresh execution only after confirming the original is terminal. |
