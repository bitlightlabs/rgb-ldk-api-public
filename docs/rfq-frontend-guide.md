# RFQ frontend integration guide

## Reader navigation

| Reader | Reading path |
| --- | --- |
| Frontend integrator: Requester Buy/Sell UI | [Concept](#concept) → [Task 1: Client setup](#task-1-client) → [Task 2: Buy](#task-2-buy) or [Task 3: Sell](#task-3-sell) → [Task 5: Listing](#task-5-listing). Use [Reference](#reference) while implementing forms and responses. |
| Maker operator | [RFQ maker setup guide](rfq-maker-guide.md) (end-to-end node, channels, liquidity, smoke test, and day-2 ops) → [Economics](#economics) → [Task 4: Maker policy](#task-4-policy) → [Task 5: Listing](#task-5-listing) → [Task 6: Recovery](#task-6-recovery). |
| Troubleshooting and recovery | [Lifecycle and readiness](#lifecycle-and-readiness) → [Identity checkpoint](#persisting-execution-id) → [Task 6: Recovery](#task-6-recovery) → [Error recovery table](#error-recovery). |

Wire definitions are pinned by [source.json](../generated/spec/source.json) to
node revision `44c3ac729`. The [OpenAPI document](../generated/spec/openapi.json)
and [mirrored DTOs](../crates/rgbldk_http_dto/src/dto/rfq.rs) define the HTTP
shapes. Operational behavior follows the
[tested TypeScript examples](../examples/rfq.ts) and
[diagnostic decoder](../examples/rfq-diagnostics.ts). The OpenAPI schema
enforces the 48-block LDK forwarding minimum on `maker_cltv_delta`.

## Concept

### Actors and terminology

An RFQ exchange uses one payment hash and one HTLC chain. The requester buys RGB
on its recipient node, or sells RGB on its sending node. The maker prices and
performs the conversion. External BTC payers and merchants use ordinary Lightning
invoice/payment interfaces. Relays may participate without RFQ-specific APIs.

| Term | Meaning |
| --- | --- |
| Requester | RGB recipient for Buy; RGB sender for Sell. Run its UI commands against its own node. |
| Maker | Quotes the exchange, supplies RGB for Buy and BTC for Sell, and controls its local policy. |
| Quote / `terms` | Maker-owned economics, identities and deadlines presented for requester approval. |
| `execution_id` | RFQ ledger identity: 16 bytes, encoded as 32 hex characters. Used for RFQ commands and queries. |
| `payment_hash` | Lightning identity: 32 bytes, encoded as 64 hex characters. It binds the invoice, quote and HTLC chain. |
| `phase` | Business lifecycle of the execution. |
| `readiness` | Projected preparation/handshake information, interpreted together with the phase and terms. |
| `reconciliation` | Separate record of engine-evidence inspection: required, pending, unknown or resolved. |

### Economics

All BTC variables below use millisatoshis; R uses raw atomic RGB units
(`10^precision` atoms per display unit).

| Symbol | Meaning | Wire field |
| --- | --- | --- |
| R | RGB quantity exchanged (raw atomic units) | `rgb_amount` |
| Q | Ordinary BTC invoice amount paid by the external payer in Buy | Buy `invoice_amount_msat`; published Buy invoice `amount_msat` |
| C | BTC carrier attached to the RGB HTLC | `carrier_msat` |
| B | Original merchant invoice amount in Sell | Sell `invoice_amount_msat`; context `merchant_amount_msat` |
| F | Actual/planned BTC tail routing fee in Sell, funded by the maker | Context `tail_fee_msat` |

**Buy (`btc_to_rgb`):** the payer delivers Q BTC through the maker; the requester
receives R RGB plus C BTC. The maker's exchange proceeds are **Q − C**, where
the RGB component is priced with rational ceiling division:
`ceil(R * buy_msat / base_rgb_units)` using checked `u128` arithmetic (no GCD
normalization). Ordinary BTC relay fees paid along the payer's route are
separate.

**Sell (`rgb_to_btc`):** the requester sends R RGB plus C BTC; the maker forwards
**B + F** BTC so the merchant receives B. The BTC conversion principal is
**B + F − C**, exposed as `conversion_principal_msat`. Required RGB rounds up
via checked `u128` ceiling division: `ceil(principal * base_rgb_units / sell_msat)`.
For B=20,000,000, C=5,000,000 and F=5,000 msat, the principal is 15,005,000 msat.
At `{ base_rgb_units: "1", sell_msat: "1000000" }`, the required quantity rounds
up to R=16.

In Sell, principal is the BTC value funded by RGB conversion after crediting the carrier.
The carrier is actual BTC accompanying the RGB HTLC. `max_routing_fee_msat` is a
confirmed routing-fee ceiling, rather than the principal or the actual fee F.
The initial Sell fee bearer is `maker_btc`; show principal, carrier and tail fee
separately in the receipt. `invoice_amount_msat` means Q in Buy and B in Sell.

### Persisting execution ID

This is the application's identity checkpoint. Immediately after either prepare
response, before requesting a quote, durably save its `execution_id` together
with the owning node identity, local role and `payment_hash`. Implement the
examples' `saveId` callback here. Restore this record after page reload, network
loss or node restart and query the same owning node and execution. Keep terminal
records for receipts and recovery history; the node retains hash ownership,
including cancelled executions. A timeout or an unknown result resumes this
record instead of allocating a replacement execution for the same invoice.

### Lifecycle and readiness

`phase` answers whether the exchange is preparing, armed, executing or terminal.
`readiness` describes preparation facts; it is not an authorization to execute
on its own. Both Buy and Sell progress through `awaiting_quote`, `quoted`, and
`confirming` while `phase="preparing"`, and reach `readiness="ready"` only once
the execution is `phase="armed"` (Sell is **not** marked `ready` merely because
the merchant invoice is present at prepare time).

Always check terminal phases (`failed`, `cancelled`, `expired`) and
`last_failure` **before** approving `terms` or treating a readiness check as
satisfied. `waitForExecution` in `examples/rfq.ts` enforces this order and
throws `RfqExecutionError` with the preserved `last_failure` diagnostic on
terminal failure. Wait for `terms != null` to review a quote, confirm it, then
wait for `phase="armed"` and `readiness="ready"` before obtaining a Buy invoice
or executing a Sell.

The phase transitions below follow the domain state machine. Readiness notes are
observations, not additional phases. Cancel/expire require an unbound execution;
engine inspection decides eligibility. Executing attempts retain their HTLC and
monitor lifecycle beyond quote expiry. Same-outcome terminal replays are
idempotent; terminal ledger records remain queryable.

```mermaid
stateDiagram-v2
    state "preparing" as Preparing
    state "armed" as Armed
    state "executing" as Executing
    state "settled" as Settled
    state "failed" as Failed
    state "expired" as Expired
    state "cancelled" as Cancelled
    [*] --> Preparing: prepare
    Preparing --> Armed: durable confirmation handshake
    Armed --> Executing: bound HTLC or send intent
    Executing --> Settled: authoritative settlement evidence
    Executing --> Failed: authoritative failure evidence
    Preparing --> Cancelled: cancel while unbound
    Armed --> Cancelled: cancel while unbound
    Preparing --> Expired: expire while unbound
    Armed --> Expired: expire while unbound
    note right of Preparing
        Readiness: awaiting_quote / quoted / confirming
        Check terminal phases + last_failure first
        Review terms before confirmation
    end note
    note right of Armed
        Wait for readiness ready
        Buy: obtain invoice
        Sell: execute sealed route
    end note
    Settled --> [*]
    Failed --> [*]
    Expired --> [*]
    Cancelled --> [*]
```

In the next two diagrams, actors represent nodes and their operator/UI. Self
messages are local HTTP calls; relays are omitted from the payment chain.

```mermaid
sequenceDiagram
    participant Requester as "Requester (RGB recipient)"
    participant Maker as "Maker"
    participant Payer as "External BTC payer"
    Requester->>Requester: POST /api/v1/rfq/buy/prepare
    Requester-->>Requester: execution_id and payment_hash
    Requester->>Requester: POST /api/v1/rfq/buy/{execution_id}/quote
    Requester->>Maker: Request maker-owned quote
    Maker-->>Requester: Quote terms
    Requester->>Requester: GET execution and review populated terms
    Requester->>Requester: POST /api/v1/rfq/buy/{execution_id}/confirm
    Requester->>Maker: Confirm terms
    Maker-->>Requester: Durable authorization and readiness handshake
    Requester->>Requester: GET execution until armed and ready
    Requester->>Requester: GET /api/v1/rfq/buy/{execution_id}/invoice
    Requester-->>Payer: Ordinary Q-value BTC invoice
    Payer->>Maker: Pay Q BTC using the quoted maker route
    Maker->>Requester: Deliver R RGB with C BTC
    Requester-->>Maker: Claim the same HTLC chain
    Maker-->>Payer: Fulfillment
    Requester->>Requester: GET execution until settled
```

```mermaid
sequenceDiagram
    participant Requester as "Requester (RGB sender)"
    participant Maker as "Maker"
    participant Merchant as "External BTC merchant"
    Merchant-->>Requester: Original amount-bearing BOLT11 for B BTC
    Requester->>Requester: POST /api/v1/rfq/sell/prepare
    Requester-->>Requester: execution_id and merchant payment_hash
    Requester->>Requester: POST /api/v1/rfq/sell/{execution_id}/quote
    Requester->>Maker: Request quote for original invoice and ceilings
    Maker-->>Requester: Terms including maker-funded tail fee limit
    Requester->>Requester: GET execution until terms are populated and review
    opt Maker replaces an eligible unsubmitted tail
        Maker->>Maker: POST /api/v1/rfq/sell/{execution_id}/replan-tail
        Requester->>Requester: Refresh execution and review updated facts
    end
    Requester->>Requester: POST /api/v1/rfq/sell/{execution_id}/confirm
    Requester->>Maker: Confirm terms and sealed tail
    Maker-->>Requester: Durable readiness handshake
    Requester->>Requester: GET execution until armed and ready
    Requester->>Requester: GET /api/v1/rfq/sell/{execution_id}/context
    Requester->>Requester: POST /api/v1/rfq/sell/{execution_id}/execute
    Requester->>Maker: Send R RGB with C BTC
    Maker->>Merchant: Forward B + F BTC along the BTC tail
    Merchant-->>Maker: Fulfill original merchant HTLC
    Maker-->>Requester: Fulfill the RGB HTLC in the same chain
    Requester->>Requester: GET execution until settled
```

## Tasks

<a id="task-1-client"></a>

### Task 1: Initialize clients and wire values

#### Prerequisites

Build the local workspace packages with `pnpm install && pnpm build`. Obtain
each node's origin, bearer-token source, connected peers, known RGB contract and
appropriate funded channels. Browser access uses configured CORS or your server
proxy.

#### Steps

1. Create separate clients for requester and maker. The base URL is the server
   origin; include `/api/v1` in request paths.
2. Implement the [identity checkpoint](#persisting-execution-id) callback used by
   the examples, and an application callback that presents terms for approval.
3. Use `u64` for request amounts and `BigInt` for arithmetic. Obtain the contract's
   precision before formatting RGB amounts. Use node-returned baid64 contract IDs.
   See [wire values](#wire-values) for the complete ID and unit conventions.

```ts
import { RgbLdkNodeClient } from "@bitlightlabs/rgbldk-node-client";
import { u64 } from "@bitlightlabs/rgbldk-node-api-types";

const requester = new RgbLdkNodeClient({
  baseUrl: "https://requester-node.example",
  token: { kind: "provider", getToken: () => getCurrentNodeToken() },
});
const exactQuantity = u64("9007199254740993");
```

`getCurrentNodeToken` is supplied by your application. Generic client methods
and type arguments are described in [transport reference](#transport-reference).

#### Verification

Run `pnpm typecheck:examples`. Check that each action targets the intended node
and outgoing RFQ `u64` values are decimal strings, including values above 2^53−1.

#### Failure Handling

For authentication or cross-origin failures, verify the selected origin, token
and proxy configuration. Correct malformed wire values using [wire values](#wire-values)
and the [error recovery table](#error-recovery).

<a id="task-2-buy"></a>

### Task 2: Buy RGB with BTC (`btc_to_rgb`)

#### Prerequisites

Complete [Task 1](#task-1-client). The recipient has the maker's RGB channel;
the maker has an active policy and sufficient RGB liquidity. An external BTC
payer can route through the quoted maker. Build the prepare body using
[request DTOs](#request-dtos).

#### Steps

1. On the recipient node, `POST /api/v1/rfq/buy/prepare`, then complete the
   [identity checkpoint](#persisting-execution-id).
2. Request `/api/v1/rfq/buy/{execution_id}/quote` with POST. Read the execution
   until terms are populated and readiness is quoted.
3. Present the [economics](#economics), maker, channel and deadlines for explicit
   approval. POST `/api/v1/rfq/buy/{execution_id}/confirm` after approval.
4. Wait for armed/ready, then GET `/api/v1/rfq/buy/{execution_id}/invoice`.
5. Give the returned invoice to the ordinary BTC payer. When the recipient has
   another public BTC route, select the quoted maker as the payer's final routing
   peer (for example, LND `last_hop_pubkey`).

The `buyRgb` example implements steps 1–4 through `saveId`, `approve`, and an abort
signal. Its return value is an invoice awaiting external payment.

#### Verification

Check that the invoice amount is Q from the accepted terms and its remaining
validity is displayed. Read the execution until `phase="settled"` before showing
a completed exchange; use [events](#event-reference) to refresh the view.

#### Failure Handling

Handle `invoice_not_published` by checking armed/ready and querying again while
the execution remains eligible. If approval is declined, the example returns
`undefined`; use [Task 6](#task-6-recovery) for explicit cancellation. Resolve
transport errors or uncertain payment results using [error recovery](#error-recovery).

<a id="task-3-sell"></a>

### Task 3: Sell RGB for BTC (`rgb_to_btc`)

#### Prerequisites

Complete [Task 1](#task-1-client). The requester has outbound RGB and carrier
capacity; the maker has a priced asset and BTC-tail liquidity. Obtain the
merchant's original ordinary, amount-bearing BTC BOLT11 invoice. Build the
prepare body using [request DTOs](#request-dtos).

#### Steps

1. On the RGB sender node, POST `/api/v1/rfq/sell/prepare`, then complete the
   [identity checkpoint](#persisting-execution-id).
2. POST `/api/v1/rfq/sell/{execution_id}/quote`. Poll the execution, checking
   terminal phases (`failed`, `cancelled`, `expired`) and `last_failure` first,
   until `terms != null` (Sell reaches `readiness="ready"` only after entering
   `phase="armed"`; see [Lifecycle and readiness](#lifecycle-and-readiness)).
3. Present accepted economics, merchant invoice, maker and deadlines for approval.
   POST `/api/v1/rfq/sell/{execution_id}/confirm` after approval.
4. Wait for armed/ready. GET `/api/v1/rfq/sell/{execution_id}/context` and present
   the separate principal, carrier and tail fee.
5. POST `/api/v1/rfq/sell/{execution_id}/execute` and read the execution afterward.
   The `sellRgb` example returns this submission response and context.

#### Verification

Check the original merchant hash, B and the [B + F − C accounting](#economics).
Completion requires `phase="settled"`; an executing response is still in flight.

#### Failure Handling

Use [Task 6](#task-6-recovery) for explicit reconciliation or an eligible maker-side
tail replan. Retrying execute inspects the original attempt's stored outcome.
Apply the [error recovery table](#error-recovery) before deciding the next action.

<a id="task-4-policy"></a>

### Task 4: Configure and hot-update maker policy

#### Prerequisites

Use the maker's client and credentials. Obtain the supported asset IDs and
operational fee/deadline limits. Read [policy fields](#policy-dtos) and
[economics](#economics) before choosing rates.

#### Steps

1. Optionally supply the startup policy with `rgbldkd run --rfq-maker-policy-config
   policy.json` or `RGBLDKD_RFQ_MAKER_POLICY_CONFIG`. The file holds the bare
   `RfqMakerPolicyDto` object (no `{ policy: ... }` wrapper) using the same
   schema as HTTP: baid64 or 64-hex asset keys, decimal strings for `u64`
   fields, and JSON integers for `height_margin` and CLTV deltas.
2. GET `/api/v1/rfq/maker/policy` to inspect the active policy.
3. PUT that endpoint with `RfqSetMakerPolicyRequest`. HTTP uses the `{ policy: ... }`
   wrapper, baid64 or hex input asset keys, and decimal strings for `u64` values.
4. Configure explicit per-asset rational rates in `asset_rates` (there is no
   default fallback rate). Each entry specifies `{ base_rgb_units, buy_msat?,
   sell_msat? }`, where `base_rgb_units` is the shared raw atomic RGB
   denominator (typically `10^precision`) and `buy_msat` / `sell_msat` are
   millisatoshis per `base_rgb_units`. Omit a side or set it to `null` for
   one-sided quoting (zero is invalid); at least one side must be positive, and
   inverted spreads (`buy_msat < sell_msat`) are permitted. Pricing uses
   checked `u128` ceiling division (`ceil_div`) without GCD normalization.
   Unknown or legacy field names are rejected (`deny_unknown_fields`).
5. Use `maker_cltv_delta >= 48` blocks. The tested configuration uses final CLTV
   40 and maker CLTV 144. PUT `{ policy: null }` to disable new quotes.

HTTP updates replace runtime **in-memory** policy and leave the startup file
unchanged. A restart reads startup configuration again. Keep the managed startup
file aligned with the desired restart policy. Existing confirmed execution terms
remain the values to review for those executions.

The `makerPolicy` example selects GET or PUT through the same generic client.

#### Verification

GET the policy after an update and compare `enabled`, asset rates and deadlines
with the intended configuration. Check that a disabled direction rejects its
quotes and that restart behavior matches the managed startup file.

#### Failure Handling

Correct invalid policy fields before retrying; inspect the active policy after
a rejected update. An older node may accept an undersized CLTV yet fail payment
with `IncorrectCLTVExpiry`: use a valid policy and inspect the affected execution
via [Task 6](#task-6-recovery). The [error table](#error-recovery) covers HTTP failures.

<a id="task-5-listing"></a>

### Task 5: Query, filter and page through executions

#### Prerequisites

Select the owning node using the [identity checkpoint](#persisting-execution-id).
Read [query fields](#query-and-pagination) and enable access to `X-Next-Cursor`
through CORS or your proxy for browser requests across origins.

#### Steps

1. Encode filters and a positive page `limit` with `URLSearchParams`, then GET
   `/api/v1/rfq/executions`.
2. Read the response array and the `X-Next-Cursor` header using
   `getJsonWithHeaders<RfqExecutionDto[]>`.
3. When the header is present, request the next page with that value as `cursor`,
   retaining the same filters and page size. Stop when the header is absent.
4. GET `/api/v1/rfq/executions/{execution_id}` to refresh one record. Use
   [events](#event-reference) as refresh triggers.

The `executionPage` example returns `{ executions, nextCursor }` for application
use; the HTTP response itself remains an array.

#### Verification

Check ascending execution ID order, exclusive cursor behavior, and matching
filters on every page. Confirm the owning node and role for each displayed record.

#### Failure Handling

For invalid filters or cursors, correct the request using the [reference table](#query-and-pagination).
If the body is available but the header is hidden, fix browser/proxy header exposure.
Use [error recovery](#error-recovery) for other HTTP failures.

<a id="task-6-recovery"></a>

### Task 6: Recover, reconcile, cancel or replan

#### Prerequisites

Load the [identity checkpoint](#persisting-execution-id), reconnect to the owning
node and read its execution. Consult [lifecycle rules](#lifecycle-and-readiness)
and the [error recovery table](#error-recovery) before selecting an action.

#### Steps

1. **After a page/network/node restart:** GET the execution and resume read-only
   polling if its recorded phase/readiness is progressing normally.
2. **Missing or uncertain engine outcome:** explicitly POST
   `/api/v1/rfq/executions/{execution_id}/reconcile`, then GET the execution.
   Treat reconciliation and phase as separate facts. Pending/unknown outcomes
   continue with the original attempt and engine/monitor evidence.
3. **User abandons an unstarted exchange:** POST
   `/api/v1/rfq/executions/{execution_id}/cancel`. Eligibility is preparing/armed
   plus authoritative unbound evidence: available receive or not-started conversion.
   Unknown/missing evidence returns `outcome_unknown`; executing/terminal phases
   reject cancellation. Repeating cancellation on an already cancelled row is idempotent.
4. **Maker needs a new Sell BTC tail before submission:** POST
   `/api/v1/rfq/sell/{execution_id}/replan-tail` on the maker's node. The server
   checks route hold and conversion state. Refresh execution/context and review
   the resulting facts before continuing the normal confirmation/execution flow.
5. **Terminal outcome:** render the corresponding receipt or diagnostic. Polling
   uses GET; recovery/cancel/replan POSTs are explicit actions outside a poll loop.

The examples expose `reconcileExecution`, `cancelExecution` and `replanSellTail`
for these explicit actions.

#### Verification

Read back the result: cancellation reports cancelled; reconciliation supplies
its evidence status and current phase; replanning returns the updated execution.
Show exchange success only for settled, including after recovery.

#### Failure Handling

Follow the [error recovery table](#error-recovery). If cancellation or replanning
is refused, inspect the current lifecycle and engine evidence before further
mutation. For storage/corruption/internal failures, involve the node operator.

## Reference

### Transport reference

TypeScript generic methods are `getJson<T>`, `getJsonWithHeaders<T>`,
`postJson<B,T>`, `putJson<B,T>` and `deleteJson<T>`. They take explicit paths and
DTO type arguments rather than selecting schemas or validating every response
at runtime. POST actions with no request schema can use `null` as the JSON body.
Rust methods are `get_json`, `get_json_with_headers`, `post_json` and `put_json`;
the header-preserving method returns `(T, HeaderMap)`.

`HttpError` exposes `status`, `rawBody` and decoded `body`; the `rfqError` example
extracts `RfqErrorDto`. Rust returns `ClientError::NonSuccess { status, body }`;
deserialize that body as `RfqErrorDto`.

### Routes

All 16 method/path operations are listed individually. Role identifies the workflow's calling node; local execution queries apply to either role.

| Method | Path | Role | Request DTO | Response DTO | Key header |
| --- | --- | --- | --- | --- | --- |
| GET | `/api/v1/rfq/maker/policy` | Maker | — | `RfqMakerPolicyResponse` | — |
| PUT | `/api/v1/rfq/maker/policy` | Maker | `RfqSetMakerPolicyRequest` | `RfqMakerPolicyResponse` | — |
| POST | `/api/v1/rfq/buy/prepare` | Requester: recipient | `RfqPrepareBuyRequest` | `RfqBuyPreparationDto` | — |
| POST | `/api/v1/rfq/buy/{execution_id}/quote` | Requester: recipient | — | `RfqExecutionDto` | — |
| POST | `/api/v1/rfq/buy/{execution_id}/confirm` | Requester: recipient | — | `RfqExecutionDto` | — |
| GET | `/api/v1/rfq/buy/{execution_id}/invoice` | Requester: recipient | — | `RfqBuyInvoiceDto` | — |
| POST | `/api/v1/rfq/sell/prepare` | Requester: sender | `RfqSellPrepareRequest` | `RfqSellPreparationDto` | — |
| POST | `/api/v1/rfq/sell/{execution_id}/quote` | Requester: sender | — | `RfqExecutionDto` | — |
| POST | `/api/v1/rfq/sell/{execution_id}/confirm` | Requester: sender | — | `RfqExecutionDto` | — |
| GET | `/api/v1/rfq/sell/{execution_id}/context` | Local Maker/Requester: Sell | — | `RfqSellPaymentContextDto` | — |
| POST | `/api/v1/rfq/sell/{execution_id}/execute` | Requester: sender | — | `RfqExecutionDto` | — |
| POST | `/api/v1/rfq/sell/{execution_id}/replan-tail` | Maker | — | `RfqExecutionDto` | — |
| GET | `/api/v1/rfq/executions` | Local Maker/Requester | Query: `RfqExecutionsQuery` | `RfqExecutionDto[]` | `X-Next-Cursor` when more pages exist |
| GET | `/api/v1/rfq/executions/{execution_id}` | Local Maker/Requester | — | `RfqExecutionDto` | — |
| POST | `/api/v1/rfq/executions/{execution_id}/cancel` | Local Maker/Requester | — | `RfqExecutionDto` | — |
| POST | `/api/v1/rfq/executions/{execution_id}/reconcile` | Local Maker/Requester | — | `RfqReconciliationDto` | — |

### Wire values

| Value | Format / units |
| --- | --- |
| `execution_id` | 32 hex characters; application handling is defined only at the [identity checkpoint](#persisting-execution-id). |
| `payment_hash`, `channel_id` | 64 hex characters |
| `quote_id`, `terms_hash` | 32-hex quote identity and 64-hex hash of confirmed terms |
| `maker`, `requester` | 66 hex characters: compressed public keys |
| `asset_id` | baid64 `contract:...` on output; accepts baid64 or 64-hex on input. Prepare requests also accept the input alias `contract_id`. |
| RFQ `u64` fields | `U64String`: decimal strings matching `^[0-9]+$`. Numeric JSON request values are rejected. Use `u64` / `BigInt`; `Number` loses precision above 2^53−1. |
| `_msat` amounts | Millisatoshis |
| RGB quantities | Raw atomic RGB units (`10^precision` atoms per display unit), formatted using the contract precision |
| `quote_ttl_ms`, `execution_window_ms` | Relative milliseconds |
| `accept_before_unix_ms`, `start_before_unix_ms` | Absolute Unix epoch milliseconds |
| `desired_validity_secs`, `expires_in_secs` | Seconds |
| `expires_at_height`, `height_margin`, CLTV deltas | Block heights / block deltas, JSON numbers |

### Request DTOs

| DTO | Fields | Meaning |
| --- | --- | --- |
| `RfqPrepareBuyRequest` | `maker`, `asset_id`, `channel_id` | Selected maker, contract and maker-to-recipient RGB channel |
| `RfqPrepareBuyRequest` | `rgb_amount`, `max_invoice_msat`, `desired_validity_secs` | Requested R, maximum Q and requested validity; the requester supplies ceilings, not a price |
| `RfqSellPrepareRequest` | `maker`, `asset_id`, `channel_id` | Selected maker, contract and requester's RGB channel |
| `RfqSellPrepareRequest` | `max_rgb_amount`, `max_carrier_msat`, `invoice` | Spending ceilings and original ordinary amount-bearing merchant BOLT11; amountless/RGB invoices are refused |

### Response DTOs

| DTO | Fields | Meaning |
| --- | --- | --- |
| `RfqBuyPreparationDto` | `execution_id`, `payment_hash` | Prepared Buy identity; apply the [identity checkpoint](#persisting-execution-id) |
| `RfqSellPreparationDto` | `execution_id`, `payment_hash`, `merchant_amount_msat` | Prepared Sell identity and original B; apply the [identity checkpoint](#persisting-execution-id) |
| `RfqExecutionDto` | `execution_id`, `payment_hash`, `direction`, `local_role`, `maker`, `requester` | Local ledger identity and actors |
| `RfqExecutionDto` | `phase`, `readiness`, `reconciliation`, `liquidity_admission` | Separate lifecycle, preparation, evidence and admission projections |
| `RfqExecutionDto` | `terms`, `invoice`, `last_failure` | Optional/nullable confirmed terms, direction-dependent invoice and structured last failure (`RfqFailureDto`, omitted when absent) |
| `RfqTermsDto` | `quote_id`, `terms_hash`, `direction`, `maker`, `requester`, `asset_id`, `payment_hash` | Bound quote identity, direction and counterparties |
| `RfqTermsDto` | `rgb_amount`, `invoice_amount_msat`, `carrier_msat`, `max_routing_fee_msat` | R (raw atomic RGB units, `10^precision` atoms per display unit); Q for Buy or B for Sell; C; routing-fee ceiling |
| `RfqTermsDto` | `accept_before_unix_ms`, `start_before_unix_ms`, `expires_at_height`, `final_cltv_delta`, `maker_cltv_delta` | Confirmation/start deadlines and block/CLTV constraints |
| `RfqBuyInvoiceDto` | `execution_id`, `invoice`, `amount_msat`, `expires_in_secs` | Published ordinary Q-value BOLT11 and remaining validity |
| `RfqSellPaymentContextDto` | `execution_id`, `payment_hash`, `rgb_amount`, `carrier_msat`, `merchant_amount_msat`, `tail_fee_msat`, `conversion_principal_msat`, `fee_bearer` | Identity, R/C/B/F, B+F−C and maker fee bearer |
| `RfqReconciliationDto` | `execution_id`, `reconciliation`, `phase` | Evidence-inspection result and current business phase |
| `RfqFailureDto` | `code`, `detail`, `reason`, `details` | Structured execution failure: machine code, diagnostic text, optional `FailureReason`, and optional local `RfqFailureDetails` (redacted/omitted on peer requester) |
| `RfqErrorDto` | `error`, `code`, `reason`, `details` | HTTP error envelope: human diagnostic, optional machine code, optional `FailureReason`, and optional local `RfqFailureDetails` |

`RfqExecutionDto.invoice` is the published ordinary BTC invoice in Buy and the
original merchant invoice in Sell. `terms` becomes available after quoting;
an invoice in Sell can exist earlier.

### Policy DTOs

| DTO | Fields | Meaning |
| --- | --- | --- |
| `RfqSetMakerPolicyRequest` | `policy` | Optional new policy; `null` (or omission) disables quoting |
| `RfqMakerPolicyResponse` | `enabled`, `policy` | Current enablement and active policy, nullable when disabled |
| `RfqMakerPolicyDto` | `asset_rates` | Explicit per-asset map (no fallback rate; `deny_unknown_fields` rejects legacy/unknown keys); input keys accept baid64 or 64-hex, output uses baid64 |
| `RfqAssetQuoteRateDto` | `base_rgb_units`, `buy_msat`, `sell_msat` | Shared raw atomic RGB denominator (`> 0`, typically `10^precision`) and optional positive msat numerators per `base_rgb_units`. Omit or pass `null` to disable a direction (at least one side enabled; zero is invalid). Inverted spread is allowed; pricing uses checked `u128` `ceil_div` without GCD normalization |
| `RfqMakerPolicyDto` | `carrier_msat`, `quote_ttl_ms`, `execution_window_ms` | Carrier and quote/start windows; carrier and quote TTL are positive, execution window covers quote TTL |
| `RfqMakerPolicyDto` | `height_margin`, `final_cltv_delta`, `maker_cltv_delta` | Block constraints; OpenAPI enforces `maker_cltv_delta >= 48` (LDK minimum); tested example uses final 40 / maker 144 |

### Query and pagination

| `RfqExecutionsQuery` field | Values / semantics |
| --- | --- |
| `direction` | Optional direction from [wire enums](#wire-enums) |
| `local_role` | Optional local role from [wire enums](#wire-enums) |
| `phase` | Optional phase from [wire enums](#wire-enums) |
| `payment_hash` | Optional 64-hex hash filter |
| `limit` | Optional non-negative integer; use a positive value for pages. `0` returns an empty array without a cursor; omission returns all matches. |
| `cursor` | Optional exclusive 32-hex execution ID from the preceding page |

Results are sorted ascending by execution ID. The body is an array, and the
optional `X-Next-Cursor` response header carries the next-page cursor. The pinned
OpenAPI describes this header in the operation text, rather than a structured
response-header schema.

Validate typed query values before sending them. In this node revision, the
shared `ApiQuery` extractor defaults the entire query if URL decoding into the
DTO fails (for example, `limit=abc`), so those requests can return unfiltered
results. Decoded string filters and hex IDs are validated separately by RFQ
handlers and can return 400.

### Wire enums

The DTOs expose these as strings. The table lists the known snake_case values.
Output adapters use `unknown` for an unrecognized future variant; treat that as
an unsupported state and involve the operator. Query filters accept only the
known direction, role and phase values below.

| Field | Values |
| --- | --- |
| `direction` | `btc_to_rgb`, `rgb_to_btc` |
| `local_role` | `requester`, `maker` |
| `phase` | `preparing`, `armed`, `executing`, `settled`, `failed`, `cancelled`, `expired` |
| `readiness` | `awaiting_quote`, `quoted`, `confirming`, `ready` |
| `reconciliation` | `required`, `pending`, `outcome_unknown`, `resolved` |
| `liquidity_admission` | `quote_budget` |
| `fee_bearer` | `maker_btc` |
| `reason` (`FailureReason`) | `policy_missing`, `ceiling`, `capacity`, `channel_unknown`, `identity`, `amount`, `window`, `no_route` |

### Error recovery

RFQ handler errors use `RfqErrorDto`. Apply the actions below
through [Task 6](#task-6-recovery), using the [identity checkpoint](#persisting-execution-id)
when locating an execution. Transport failures may have no HTTP response body.

| HTTP | `RfqErrorDto.code` | Trigger / meaning | Frontend or operator action |
| --- | --- | --- | --- |
| 400 | `invalid_argument` | Malformed JSON, missing required body fields or invalid RFQ decimal-string types | Correct encoding/form fields from [wire values](#wire-values), then resubmit the intended request. |
| 400 | — (omitted) | Explicit path/ID/filter parsing or policy DTO conversion rejected by `bad_request` | Correct the ID, filter or asset encoding using `error` and [wire values](#wire-values). |
| 400 | `quote_rejected` | Quote or policy violates pricing, capacity, routing (`reason: "no_route"`), identity, ceiling or window constraints | Inspect `reason` (`FailureReason`) and local `details`; correct ceilings/policy/liquidity/route and request eligible terms again. |
| 404 | `not_found` | Execution absent on the addressed node | Check selected node and identifier via the [identity checkpoint](#persisting-execution-id). |
| 409 | `conflict` | Authorization or durable ownership conflicts | Inspect the recorded execution; use [reconciliation](#task-6-recovery) before choosing a new action. |
| 409 | `phase_rejected` | Command refused by lifecycle or engine-state rules | Refresh state; cancel/replan only when eligible under [Task 6](#task-6-recovery). |
| 409 | `invoice_not_published` | Buy invoice publication has not completed | Check armed/ready and query invoice again while eligible. |
| 410 | `expired` | Quote/invoice/start deadline has passed for the requested action | Inspect the execution and outstanding engine evidence; begin a new exchange only after resolving the original outcome. |
| 502 | `engine_rejected` | Engine rejected the requested operation | Inspect node diagnostics and execution; reconcile where evidence is uncertain. |
| 502 | `settlement_failed` | HTLC settlement operation failed | Inspect payment/execution evidence and [reconcile](#task-6-recovery); present the confirmed terminal outcome. |
| 503 | `engine_unavailable` | Required engine dependency is unavailable | Operator restores the dependency; reconnect/query and retry an eligible action. |
| 503 | `outcome_unknown` | Authoritative result is missing/unknown | [Reconcile](#task-6-recovery) and inspect the same attempt; continue polling pending/unknown evidence. |
| 500 | `corrupt_record` | Stored execution is invalid | Escalate with node diagnostics and execution identity; preserve records for investigation. |
| 500 | `unsupported_version` | Stored format is unsupported | Operator checks node/software and storage compatibility before recovery. |
| 500 | `persistence` | Durable write failed | Operator restores storage health; then inspect/reconcile the execution before further mutation. |
| 500 | `unknown` | Adapter fallback for an unrecognized future error-code variant | Display the diagnostic and involve the operator before another mutation. |

If `code` is absent, display `error` and inspect the HTTP status and node logs.
The error text is diagnostic; use `code`, `reason` (`FailureReason`), and
`details` (`RfqFailureDetails`) for structured handling when available.

#### Structured failure details and wire redaction

Both HTTP errors (`RfqErrorDto.details`) and execution records
(`RfqExecutionDto.last_failure.details`) can carry an `RfqFailureDetails`
discriminated union keyed by `kind` (all diagnostic `u64` fields are decimal
strings; see `rfqError` in `examples/rfq-diagnostics.ts`):

| `details.kind` | Fields | When emitted |
| --- | --- | --- |
| `tail_route_unavailable` | `payee`, `required_msat`, `max_path_count`, `hint_count`, `router_error`, `channels` (`TailChannelSnapshot[]`), `channels_truncated` | Maker could not find a BTC tail route for Sell (`reason: "no_route"`) |
| `channel_capacity` | `channel_id`, `peer`, `usable`, `rgb_outbound`, `required_rgb?`, `inbound_capacity_msat`, `carrier_msat?`, `inbound_htlc_minimum_msat`, `inbound_htlc_maximum_msat?` | Edge channel capacity or carrier admission failed (`reason: "capacity"`) |
| `ceiling_exceeded` | `field`, `quoted`, `ceiling` | Quoted amount exceeded a requester ceiling (`reason: "ceiling"`) |
| `phase_transition` | `operation`, `expected`, `actual_phase`, `handshake`, `role`, `direction`, `has_terms`, `has_plan`, `prior_failure_code?`, `prior_failure_reason?`, `prior_failure_detail?` | Command refused by lifecycle or handshake state (`code: "phase_rejected"`) |

> **Wire redaction:** Maker-side HTTP responses and `last_failure` records
> include the full local `details` snapshot. When a failure is relayed over the
> Lightning wire to a requester, the peer message is redacted to coarse `detail`
> text with `details` omitted — maker channel balances and routing topology are
> never leaked to external requesters.

### Event reference

HTTP uses the `EventDto` envelope `{ "type": "RfqQuoted", "data": { ... } }`.
For all five events, `data` contains `execution_id`, `direction`, `local_role`
and baid64 `asset_id`. **Preimages and payment secrets are excluded from these
RFQ event structures.**

| `type` | Trigger / meaning | Additional `data` fields |
| --- | --- | --- |
| `RfqQuoted` | Local quote terms have been recorded | — |
| `RfqArmed` | Durable readiness handshake reaches armed | — |
| `RfqSettled` | Authoritative engine/receive evidence establishes settlement | — |
| `RfqFailed` | Execution reports failure | Optional `error_code`; omitted when absent |
| `RfqExpired` | Unstarted execution expires | — |

Read `POST /api/v1/events/wait_next`, update application state, then acknowledge
with `POST /api/v1/events/handled`. These events use the persistent ordered event
queue; delivery can replay after reconnect, so make UI processing idempotent by
execution and event identity. Refresh the execution using [Task 5](#task-5-listing)
for its current phase, readiness and reconciliation.
