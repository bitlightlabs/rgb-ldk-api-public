# Endpoint List (Prefix: `/api/v1`)

*This file is exported by `scripts/rgbldk_api_sync.py`.*

### GET `/api/v1/balances`

* **Summary:** List balances
* **Description:** Returns the aggregated BTC and RGB balances currently tracked by the node. For the freshest wallet/runtime view, callers typically run `POST /wallet/sync` and `POST /rgb/sync` first.
* **Response (200):** `BalancesDto`

### POST `/api/v1/bolt11/claim_for_hash`

* **Summary:** Claim held payment
* **Description:** Claims a held BOLT11 payment using the original payment hash and preimage.
* **Request Body:** `Bolt11ClaimForHashRequest`
* **Response (200):** `OkResponse`

### POST `/api/v1/bolt11/decode`

* **Summary:** Decode BOLT11 invoice
* **Description:** Parses a BOLT11 invoice string and returns a normalized summary.
* **Request Body:** `Bolt11DecodeRequest`
* **Response (200):** `Bolt11DecodeResponse`

### POST `/api/v1/bolt11/fail_for_hash`

* **Summary:** Fail held payment
* **Description:** Fails a held BOLT11 payment identified by payment hash.
* **Request Body:** `Bolt11FailForHashRequest`
* **Response (200):** `OkResponse`

### POST `/api/v1/bolt11/pay`

* **Summary:** Pay BOLT11 invoice
* **Description:** Pays a BOLT11 invoice and waits for terminal completion, returning the preimage on success.
* **Request Body:** `Bolt11PayRequest`
* **Response (200):** `Bolt11PayResponse`
* **Response (408):** Timed out while waiting for payment completion

### POST `/api/v1/bolt11/receive`

* **Summary:** Create BOLT11 invoice
* **Description:** Creates a fixed-amount BOLT11 invoice.
* **Request Body:** `Bolt11ReceiveRequest`
* **Response (200):** `Bolt11ReceiveResponse`

### POST `/api/v1/bolt11/receive_for_hash`

* **Summary:** Create hold invoice
* **Description:** Creates a fixed-amount BOLT11 invoice bound to an explicit payment hash.
* **Request Body:** `Bolt11ReceiveForHashRequest`
* **Response (200):** `Bolt11ReceiveResponse`

### POST `/api/v1/bolt11/receive_var`

* **Summary:** Create variable-amount invoice
* **Description:** Creates a BOLT11 invoice whose amount is chosen by the payer.
* **Request Body:** `Bolt11ReceiveVarRequest`
* **Response (200):** `Bolt11ReceiveResponse`

### POST `/api/v1/bolt11/send`

* **Summary:** Send BOLT11 payment
* **Description:** Initiates payment for a fixed-amount BOLT11 invoice.
* **Request Body:** `Bolt11SendRequest`
* **Response (200):** `SendResponse`

### POST `/api/v1/bolt11/send_using_amount`

* **Summary:** Send variable-amount BOLT11 payment
* **Description:** Initiates payment for a BOLT11 invoice using an explicit amount.
* **Request Body:** `Bolt11SendUsingAmountRequest`
* **Response (200):** `SendResponse`

### POST `/api/v1/bolt12/offer/decode`

* **Summary:** Decode BOLT12 offer
* **Description:** Parses a BOLT12 offer and returns a normalized summary.
* **Request Body:** `Bolt12OfferDecodeRequest`
* **Response (200):** `Bolt12OfferDecodeResponse`

### POST `/api/v1/bolt12/offer/receive`

* **Summary:** Create BOLT12 offer
* **Description:** Creates a fixed-amount BOLT12 offer.
* **Request Body:** `Bolt12OfferReceiveRequest`
* **Response (200):** `Bolt12OfferResponse`

### POST `/api/v1/bolt12/offer/receive_var`

* **Summary:** Create variable-amount BOLT12 offer
* **Description:** Creates a BOLT12 offer whose amount is chosen by the payer.
* **Request Body:** `Bolt12OfferReceiveVarRequest`
* **Response (200):** `Bolt12OfferResponse`

### POST `/api/v1/bolt12/offer/send`

* **Summary:** Send to BOLT12 offer
* **Description:** Initiates payment to a BOLT12 offer.
* **Request Body:** `Bolt12OfferSendRequest`
* **Response (200):** `SendResponse`

### POST `/api/v1/bolt12/refund/decode`

* **Summary:** Decode BOLT12 refund
* **Description:** Parses a BOLT12 refund and returns a normalized summary.
* **Request Body:** `Bolt12RefundDecodeRequest`
* **Response (200):** `Bolt12RefundDecodeResponse`

### POST `/api/v1/bolt12/refund/initiate`

* **Summary:** Initiate BOLT12 refund
* **Description:** Creates a BOLT12 refund object and returns the associated payment id.
* **Request Body:** `Bolt12RefundInitiateRequest`
* **Response (200):** `Bolt12RefundInitiateResponse`

### POST `/api/v1/bolt12/refund/request_payment`

* **Summary:** Request payment for refund
* **Description:** Builds a BOLT12 invoice from a refund and returns both bech32 and hex forms.
* **Request Body:** `Bolt12RefundRequestPaymentRequest`
* **Response (200):** `Bolt12RefundRequestPaymentResponse`

### POST `/api/v1/channel/close`

* **Summary:** Close channel
* **Description:** Requests a cooperative close for a channel.
* **Request Body:** `CloseChannelRequest`
* **Response (200):** `OkResponse`

### POST `/api/v1/channel/force_close`

* **Summary:** Force-close channel
* **Description:** Force-closes a channel when a cooperative close is not desired or possible.
* **Request Body:** `CloseChannelRequest`
* **Response (200):** `OkResponse`

### POST `/api/v1/channel/open`

* **Summary:** Open channel
* **Description:** Opens a new Lightning channel, optionally with an RGB allocation.
* **Request Body:** `OpenChannelRequest`
* **Response (200):** `OpenChannelResponse`

### POST `/api/v1/channel/splice_in`

* **Summary:** Splice in funds (experimental)
* **Description:** Adds additional funds from the on-chain wallet into an existing channel without closing it. Pure BTC channels only — RGB asset channels are not yet supported.
* **Request Body:** `SpliceInRequest`
* **Response (200):** `OkResponse`

### POST `/api/v1/channel/splice_out`

* **Summary:** Splice out funds (experimental)
* **Description:** Withdraws funds from an existing channel to an on-chain address without closing it. Pure BTC channels only — RGB asset channels are not yet supported.
* **Request Body:** `SpliceOutRequest`
* **Response (200):** `OkResponse`

### GET `/api/v1/channels`

* **Summary:** List channels
* **Description:** Returns the current Lightning channels with extended BTC and RGB balance details.
* **Response (200):** `ChannelDetailsExtendedDto[]`

### GET `/api/v1/channels/closing`

* **Summary:** List closing channels
* **Description:** Returns channels between close initiation and funds landing back in the wallet, covering negotiating, broadcasting, confirming, contested and sweeping stages for both BTC-only and RGB channels. A channel absent from both /channels and /channels/closing has settled entirely.
* **Response (200):** `ClosingChannelDto[]`

### POST `/api/v1/events/handled`

* **Summary:** Mark event handled
* **Description:** Marks the most recently delivered event as handled so processing can continue.
* **Response (200):** `OkResponse`

### POST `/api/v1/events/wait_next`

* **Summary:** Wait for next event
* **Description:** Blocks until the next node event becomes available and returns it as a DTO.
* **Response (200):** `EventDto`

### GET `/api/v1/healthz`

* **Summary:** Health check
* **Description:** Returns a basic liveness probe for the HTTP server itself.
* **Response (200):** `OkResponse`

### GET `/api/v1/listening_addresses`

* **Summary:** Listening addresses
* **Description:** Returns the list of socket addresses currently advertised by the node.
* **Response (200):** `ListeningAddressesResponse`

### GET `/api/v1/lsps`

* **Summary:** List LSPs
* **Description:** Lists the LSPs this node buys liquidity from (shared by LSPS1 and LSPS2), with their trust settings and the protocols they reported via LSPS0.
* **Response (200):** `LspListResponse`

### POST `/api/v1/lsps`

* **Summary:** Add or update an LSP
* **Description:** Connects to the LSP and asks which protocols it supports (LSPS0). Only on success is the LSP saved; it survives restarts. Adding an existing pubkey updates its address, token and trust settings. 502 when the LSP cannot be reached or probed.
* **Request Body:** `LspAddRequest`
* **Response (200):** `LspDto`
* **Response (502):** LSP unreachable or LSPS0 probe failed

### DELETE `/api/v1/lsps/{node_id}`

* **Summary:** Remove an LSP
* **Description:** Removes an LSP from the list. Refused with 409 while it has paid orders whose channel is not open yet.
* **Response (200):** LSP removed
* **Response (404):** Not in the LSP list
* **Response (409):** LSP has paid orders still pending

### GET `/api/v1/lsps1/info`

* **Summary:** Get LSP offerings
* **Description:** Queries LSPS1 LSPs in parallel for their standard options and, when offered, their RGB asset roster with pricing. Without `lsp_node_id` every LSP supporting LSPS1 is asked; an LSP that fails or times out gets an `error` in its own entry and the response is still 200.
* **Response (200):** `Lsps1InfoListResponse`
* **Response (404):** `lsp_node_id` is not in the LSP list
* **Response (503):** No LSPS1 LSP configured

### GET `/api/v1/lsps1/options`

* **Summary:** Get service options
* **Description:** Returns the runtime config of this node's own LSPS1 service: the advertised order limits (`supported_options`) and the service behavior knobs (`service`).
* **Response (200):** `Lsps1OptionsDto`

### PUT `/api/v1/lsps1/options`

* **Summary:** Update service options
* **Description:** Validates, persists, and applies a new runtime config (full replace). Takes effect for new orders immediately; orders already accepted keep the parameters they were created with.
* **Request Body:** `Lsps1OptionsDto`
* **Response (200):** `Lsps1OptionsDto`

### POST `/api/v1/lsps1/order`

* **Summary:** Order a BTC channel
* **Description:** Places a plain BTC channel order with the LSP given by `lsp_node_id` and returns the order with its payment options (bolt11 HOLD invoice, and an onchain deposit address when the LSP offers it). Pay one of them; the LSP opens the channel once the payment is in. Pass a `client_request_id` to make retries safe: the same id with the same parameters returns the order placed first instead of a second one. Fails with 409 `idempotency_key_reused` when the id was used with other parameters, and with 409 `outcome_unknown` when an earlier request with the id went out and no answer came back. Without an id every call places a new order.
* **Request Body:** `Lsps1OrderCreateRequest`
* **Response (200):** `Lsps1OrderResponse`

### GET `/api/v1/lsps1/order/{order_id}`

* **Summary:** Check order status
* **Description:** Queries the LSP the order was placed with for its current state (BTC or RGB; RGB orders come back with their `rgb` section filled).
* **Response (200):** `Lsps1OrderResponse`

### GET `/api/v1/lsps1/orders`

* **Summary:** List served orders
* **Description:** Returns every order in this node's LSPS1 fulfillment ledger (operator view), including payment, funding, and refund state.
* **Response (200):** `Lsps1ServiceOrdersResponse`

### POST `/api/v1/lsps1/orders/cancel`

* **Summary:** Cancel a client's unpaid orders
* **Description:** Operator side: cancels every order of one client that is still awaiting payment, with the same effect as cancelling each one. Orders that cannot be cancelled (a deposit was already seen) are listed under `skipped`.
* **Request Body:** `Lsps1OrdersCancelRequest`
* **Response (200):** `Lsps1OrdersCancelResponse`

### GET `/api/v1/lsps1/orders/{order_id}`

* **Summary:** Get a served order
* **Description:** Returns one order from this node's LSPS1 fulfillment ledger (operator view).
* **Response (200):** `Lsps1ServiceOrderDto`

### POST `/api/v1/lsps1/orders/{order_id}/cancel`

* **Summary:** Cancel an unpaid order
* **Description:** Operator side: cancels an order of this node's LSPS1 service that is still awaiting payment. The order becomes `failed` with `failure_reason` `cancelled`, and the client sees it as failed the next time it checks. A lightning payment of the order's invoice that still arrives is failed back right away; an onchain deposit that arrives later is refunded like one to an expired order. The body is optional. Fails with 409 when the order is no longer awaiting payment or a deposit to its onchain address has been seen (confirmed or not), and with 404 for an unknown order.
* **Response (200):** `Lsps1ServiceOrderDto`

### GET `/api/v1/lsps1/pricing`

* **Summary:** Get service pricing
* **Description:** Returns the current pricing config of this node's own LSPS1 service: the global BTC capacity rate, onchain cost, fee floor, and the offered RGB asset roster.
* **Response (200):** `Lsps1PricingDto`

### PUT `/api/v1/lsps1/pricing`

* **Summary:** Update service pricing
* **Description:** Validates, persists, and applies a new pricing config; new orders are priced with it immediately. Every asset entry needs a `color_context` (consignment endpoint). `max_client_asset_balance` is the most a client may buy onto its side; `0` sells nothing.
* **Request Body:** `Lsps1PricingDto`
* **Response (200):** `Lsps1PricingDto`

### POST `/api/v1/lsps1/rgb_order`

* **Summary:** Order an RGB channel
* **Description:** Places an RGB channel order with the LSP given by `lsp_node_id`. The response includes the itemized RGB fee breakdown (onchain cost, BTC rent, asset rent, asset sale) on top of the standard payment options.
* **Request Body:** `Lsps1RgbOrderCreateRequest`
* **Response (200):** `Lsps1OrderResponse`

### POST `/api/v1/lsps2/invoice`

* **Summary:** Create a JIT channel invoice
* **Description:** Buys a JIT channel from the LSP given by `lsp_node_id` and returns a BOLT11 invoice paying through it. The LSP opens the channel when the payment arrives and keeps its fee out of it. Errors match `/lsps2/rgb_invoice`: 400 `lsp_rejected` with the LSP's `code` and `message` (404 for code 101, 401 for 102; 202/203 when the amount is outside the LSP's range), 409 `fee_above_limit` when the fee is above `max_fee`, 409 `precondition_failed`, 503 `jit_service_disabled` when the LSP has paused JIT channels, 503 `lsp_unsupported`, 504 `lsp_timeout`.
* **Request Body:** `Lsps2InvoiceRequest`
* **Response (200):** `Lsps2InvoiceResponse`

### GET `/api/v1/lsps2/jit_channels`

* **Summary:** List JIT channels
* **Description:** Operator side: the JIT channels of this node's own LSPS2 service. Lists every channel it opened, also after it was closed, plus the offers that were bought but not paid yet. Shows when a channel is due to be closed and how closing it is going. Fails with 503 when the node runs no LSPS2 service.
* **Response (200):** `Lsps2JitChannelsResponse`

### GET `/api/v1/lsps2/options`

* **Summary:** Get service options
* **Description:** Returns the options in effect on this node's own LSPS2 service. Options set with `PUT` are persisted and win over the startup config file on every start; a warning is logged at startup for each file value they override. Fails with 503 when the node runs no LSPS2 service.
* **Response (200):** `Lsps2OptionsResponse`

### PUT `/api/v1/lsps2/options`

* **Summary:** Update service options
* **Description:** Validates, persists, and applies new runtime options (full replace); they replace the startup config from then on, also after a restart. Fee offers made afterwards use them; offers already given out keep their terms until they expire. Set `accept_new_channels` to `false` to pause the service: clients then get 503 `jit_service_disabled`. `advertise_service` is read from the startup config only and is not part of this body; sending it, or any other unknown field, fails with 400.
* **Request Body:** `Lsps2OptionsDto`
* **Response (200):** `Lsps2OptionsResponse`

### POST `/api/v1/lsps2/quote`

* **Summary:** Quote a JIT channel
* **Description:** Returns the JIT channel fee offers of the LSP given by `lsp_node_id`, and with `amount_msat` the fee for that payment.
* **Request Body:** `Lsps2QuoteRequest`
* **Response (200):** `Lsps2QuoteResponse`

### POST `/api/v1/lsps2/rgb_invoice`

* **Summary:** Create an RGB JIT channel invoice
* **Description:** Buys an RGB JIT channel from the LSP and returns an RGB LN invoice paying through it, in one step. The payer pays the carrier plus the LSP's fee; the LSP opens the channel with the asset when the payment arrives and keeps the fee. Fails with 409 `fee_above_limit` when the LSP's fee is above `max_fee_sat`, and with 409 `precondition_failed` when the LSP is not trusted for 0conf, or the wallet cannot cover the anchor reserve and the LSP is not trusted to waive it. Fails with 503 `lsp_unsupported` when the LSP does not sell RGB JIT channels.
* **Request Body:** `Lsps2RgbInvoiceRequest`
* **Response (200):** `Lsps2RgbInvoiceResponse`

### POST `/api/v1/lsps2/rgb_quote`

* **Summary:** Quote an RGB JIT channel
* **Description:** Returns the RGB JIT offering of the LSP and the fee it would charge for this request, estimated locally with the LSP's formula. Leaves no state at the LSP; show the estimate, then pass it (or a bit more) as `max_fee_sat` to `/lsps2/rgb_invoice`. Fails with 400 when the request is outside the LSP's offered ranges, and with 503 `lsp_unsupported` when the LSP does not sell RGB JIT channels.
* **Request Body:** `Lsps2RgbQuoteRequest`
* **Response (200):** `Lsps2RgbQuoteResponse`

### GET `/api/v1/network_graph/channel/{scid}`

* **Summary:** Get info for a channel by short channel ID
* **Response (200):** `NetworkGraphChannelInfoResponse`
* **Response (400):** Invalid scid
* **Response (404):** Channel not found in graph

### GET `/api/v1/network_graph/channels`

* **Summary:** List all short channel IDs in the network graph
* **Response (200):** `NetworkGraphChannelsResponse`

### GET `/api/v1/network_graph/node/{node_id_hex}`

* **Summary:** Get info for a node by hex node_id
* **Response (200):** `NetworkGraphNodeInfoResponse`
* **Response (400):** Invalid node_id_hex
* **Response (404):** Node not found in graph

### GET `/api/v1/network_graph/nodes`

* **Summary:** List all node IDs in the network graph
* **Response (200):** `NetworkGraphNodesResponse`

### GET `/api/v1/node_id`

* **Summary:** Node public key
* **Description:** Returns the node's public key in hex format.
* **Response (200):** `NodeIdResponse`

### POST `/api/v1/payment/bolt12/async/blinded_paths_for_recipient`

* **Summary:** Compute blinded paths for an async recipient (experimental)
* **Description:** Returns BlindedMessagePaths for an async recipient identified by `recipient_id_hex`. Requires the node to be running in async-payments Server role.
* **Request Body:** `AsyncBlindedPathsRequest`
* **Response (200):** `AsyncBlindedPathsResponse`
* **Response (400):** Invalid recipient_id_hex or other failure
* **Response (503):** Node is not in async-payments Server role

### POST `/api/v1/payment/bolt12/async/receive_offer`

* **Summary:** Get an async-payment offer (experimental)
* **Description:** Returns a BOLT-12 offer that a static invoice server can serve invoices for on this node's behalf when offline. Available on any node; the offer is only produced after `set_static_invoice_server_paths` has been called and the static-invoice handshake completes.
* **Response (200):** `AsyncReceiveOfferResponse`
* **Response (400):** Offer not yet available (handshake incomplete)

### POST `/api/v1/payment/bolt12/async/set_static_invoice_server_paths`

* **Summary:** Configure paths to a static-invoice server (experimental)
* **Description:** Sets the BlindedMessagePaths used to interactively build offers with a static-invoice server. `paths_hex` is the Writeable serialization of `Vec<BlindedMessagePath>`, hex-encoded. Available on any node.
* **Request Body:** `AsyncSetStaticInvoiceServerPathsRequest`
* **Response (200):** `OkResponse`
* **Response (400):** Invalid hex or path encoding

### GET `/api/v1/payment/{payment_id}`

* **Summary:** Get payment
* **Description:** Returns the current state and details of a single payment by id.
* **Response (200):** `PaymentDetailsDto`

### POST `/api/v1/payment/{payment_id}/abandon`

* **Summary:** Abandon payment
* **Description:** Stops tracking a payment locally.
* **Response (200):** `OkResponse`

### POST `/api/v1/payment/{payment_id}/wait`

* **Summary:** Wait for payment completion
* **Description:** Waits until the payment reaches a terminal state or the timeout elapses.
* **Request Body:** `PaymentWaitRequest`
* **Response (200):** `PaymentWaitResponse`
* **Response (408):** Timed out while waiting for the payment

### GET `/api/v1/payments`

* **Summary:** List payments
* **Description:** Returns all known payments tracked by the node.
* **Response (200):** `PaymentDetailsDto[]`

### GET `/api/v1/peers`

* **Summary:** List peers
* **Description:** Returns the known peers together with connection and persistence state.
* **Response (200):** `PeerDetailsDto[]`

### POST `/api/v1/peers/connect`

* **Summary:** Connect peer
* **Description:** Connects to a peer and optionally persists it in the peer store.
* **Request Body:** `PeerConnectRequest`
* **Response (200):** `OkResponse`

### POST `/api/v1/peers/disconnect`

* **Summary:** Disconnect peer
* **Description:** Disconnects a currently known peer.
* **Request Body:** `PeerDisconnectRequest`
* **Response (200):** `OkResponse`

### GET `/api/v1/readyz`

* **Summary:** Readiness check
* **Description:** Returns readiness details for the node runtime and P2P listener.
* **Response (200):** `OkResponse`
* **Response (503):** `OkResponse`

### POST `/api/v1/rfq/buy/prepare`

* **Summary:** Prepare an RFQ buy
* **Description:** Creates local invoice material for an RGB receive. The client supplies a ceiling, not the maker price. No invoice is published.
* **Request Body:** `RfqPrepareBuyRequest`
* **Response (200):** `RfqBuyPreparationDto`
* **Response (400):** `RfqErrorDto`
* **Response (409):** `RfqErrorDto`

### POST `/api/v1/rfq/buy/{execution_id}/confirm`

* **Summary:** Confirm a buy quote
* **Description:** Arms the quoted maker before invoice publication. The ordinary payer must route the final hop through that maker. If the recipient also has a public BTC channel, the payer may need a last-hop constraint to keep the quoted maker on the route.
* **Response (200):** `RfqExecutionDto`
* **Response (400):** `RfqErrorDto`
* **Response (404):** `RfqErrorDto`
* **Response (409):** `RfqErrorDto`
* **Response (410):** `RfqErrorDto`
* **Response (502):** `RfqErrorDto`
* **Response (503):** `RfqErrorDto`

### GET `/api/v1/rfq/buy/{execution_id}/invoice`

* **Summary:** Read the published buy invoice
* **Description:** Returns the original ordinary BOLT11 with the quoted maker route hint. A recipient with a separate public BTC path can also be reached directly by ordinary routers. In that topology the payer must select the quoted maker as its last hop, for example using LND last_hop_pubkey, so payment reaches the authorized RGB conversion path.
* **Response (200):** `RfqBuyInvoiceDto`
* **Response (400):** `RfqErrorDto`
* **Response (404):** `RfqErrorDto`
* **Response (409):** `RfqErrorDto`
* **Response (410):** `RfqErrorDto`

### POST `/api/v1/rfq/buy/{execution_id}/quote`

* **Summary:** Request a maker quote
* **Response (200):** `RfqExecutionDto`
* **Response (400):** `RfqErrorDto`
* **Response (404):** `RfqErrorDto`
* **Response (409):** `RfqErrorDto`
* **Response (410):** `RfqErrorDto`
* **Response (503):** `RfqErrorDto`

### GET `/api/v1/rfq/executions`

* **Summary:** List RFQ executions
* **Description:** Returns stored RFQ executions in deterministic ascending execution_id order. Supports optional filtering and keyset cursor pagination; when more results exist, the `X-Next-Cursor` response header carries the next cursor.
* **Response (200):** `RfqExecutionDto[]`
* **Response (400):** `RfqErrorDto`

### GET `/api/v1/rfq/executions/{execution_id}`

* **Summary:** Read one RFQ execution
* **Response (200):** `RfqExecutionDto`
* **Response (400):** `RfqErrorDto`
* **Response (404):** `RfqErrorDto`

### POST `/api/v1/rfq/executions/{execution_id}/cancel`

* **Summary:** Cancel an unstarted RFQ execution
* **Response (200):** `RfqExecutionDto`
* **Response (400):** `RfqErrorDto`
* **Response (404):** `RfqErrorDto`
* **Response (409):** `RfqErrorDto`
* **Response (503):** `RfqErrorDto`

### POST `/api/v1/rfq/executions/{execution_id}/reconcile`

* **Summary:** Reconcile an RFQ execution
* **Response (200):** `RfqReconciliationDto`
* **Response (400):** `RfqErrorDto`
* **Response (404):** `RfqErrorDto`
* **Response (502):** `RfqErrorDto`
* **Response (503):** `RfqErrorDto`

### GET `/api/v1/rfq/maker/policy`

* **Summary:** Read the active RFQ maker pricing policy
* **Description:** Returns the current per-asset and fallback bid/ask RFQ maker pricing policy, or enabled=false with policy=null when maker quoting is disabled.
* **Response (200):** `RfqMakerPolicyResponse`
* **Response (500):** `RfqErrorDto`

### PUT `/api/v1/rfq/maker/policy`

* **Summary:** Update or clear the active RFQ maker pricing policy
* **Description:** Atomically replaces the live RFQ maker pricing policy, or clears it when policy is null. maker_cltv_delta must be at least 48 blocks (LDK forwarding minimum); smaller values return 400 and preserve the active policy.
* **Request Body:** `RfqSetMakerPolicyRequest`
* **Response (200):** `RfqMakerPolicyResponse`
* **Response (400):** `RfqErrorDto`

### POST `/api/v1/rfq/sell/prepare`

* **Summary:** Prepare an RGB-to-BTC sell from the original merchant invoice
* **Request Body:** `RfqSellPrepareRequest`
* **Response (200):** `RfqSellPreparationDto`
* **Response (400):** `RfqErrorDto`
* **Response (409):** `RfqErrorDto`

### POST `/api/v1/rfq/sell/{execution_id}/confirm`

* **Summary:** Confirm the sell quote and arm the maker tail
* **Response (200):** `RfqExecutionDto`
* **Response (400):** `RfqErrorDto`
* **Response (404):** `RfqErrorDto`
* **Response (409):** `RfqErrorDto`
* **Response (410):** `RfqErrorDto`
* **Response (502):** `RfqErrorDto`
* **Response (503):** `RfqErrorDto`

### GET `/api/v1/rfq/sell/{execution_id}/context`

* **Summary:** Show R, C, B, F, the conversion principal, and the fee bearer
* **Response (200):** `RfqSellPaymentContextDto`
* **Response (400):** `RfqErrorDto`
* **Response (404):** `RfqErrorDto`
* **Response (409):** `RfqErrorDto`

### POST `/api/v1/rfq/sell/{execution_id}/execute`

* **Summary:** Submit the sealed RGB-to-BTC route once
* **Response (200):** `RfqExecutionDto`
* **Response (400):** `RfqErrorDto`
* **Response (404):** `RfqErrorDto`
* **Response (409):** `RfqErrorDto`
* **Response (410):** `RfqErrorDto`
* **Response (502):** `RfqErrorDto`
* **Response (503):** `RfqErrorDto`

### POST `/api/v1/rfq/sell/{execution_id}/quote`

* **Summary:** Ask the maker to price R, C, B, and the BTC-tail fee
* **Response (200):** `RfqExecutionDto`
* **Response (400):** `RfqErrorDto`
* **Response (404):** `RfqErrorDto`
* **Response (409):** `RfqErrorDto`
* **Response (410):** `RfqErrorDto`
* **Response (503):** `RfqErrorDto`

### POST `/api/v1/rfq/sell/{execution_id}/replan-tail`

* **Summary:** Replan the maker's BTC tail route for an RFQ sell execution
* **Description:** Asks the maker router for a replacement BTC tail route before execution begins. Pending and unknown rows keep the stored route.
* **Response (200):** `RfqExecutionDto`
* **Response (400):** `RfqErrorDto`
* **Response (404):** `RfqErrorDto`
* **Response (409):** `RfqErrorDto`
* **Response (502):** `RfqErrorDto`
* **Response (503):** `RfqErrorDto`

### GET `/api/v1/rgb/address/current`

* **Summary:** Current RGB address
* **Description:** Returns the most recently generated RGB wallet address without advancing the RGB wallet derivation index. Returns `404 address_not_initialized` until an address has been generated with `POST /rgb/address/new` or the deprecated `POST /rgb/new_address` alias.
* **Response (200):** `RgbNewAddressResponse`
* **Response (404):** No RGB address has been generated yet

### POST `/api/v1/rgb/address/new`

* **Summary:** New RGB address
* **Description:** Generates and persists a new address owned by the dedicated RGB wallet descriptor. This advances the RGB wallet outer address index. Use `GET /rgb/address/current` when refreshing an existing receive screen.
* **Response (200):** `RgbNewAddressResponse`

### GET `/api/v1/rgb/consignments/{consignment_key}`

* **Summary:** Download consignment
* **Description:** Returns a stored consignment by key. The response body is binary and can be encoded as raw, gzip, or zip.
* **Response (200):** `binary`

### GET `/api/v1/rgb/contract/{contract_id}/balance`

* **Summary:** Get RGB contract balance
* **Description:** Returns the aggregated L1 balance view for a single RGB contract. For the freshest view after transfers or confirmations, call `POST /rgb/sync` first.
* **Response (200):** `RgbContractBalanceResponse`

### GET `/api/v1/rgb/contract/{contract_id}/known`

* **Summary:** Check RGB contract known
* **Description:** Returns whether the node currently knows a given RGB contract id. This is a lightweight public probe endpoint useful before attempting imports, transfers, or UI contract lookups.
* **Response (200):** `RgbContractKnownResponse`

### GET `/api/v1/rgb/contracts`

* **Summary:** List RGB contracts
* **Description:** Returns RGB contracts currently known to the local RGB runtime/stockpile together with best-effort metadata. This is the catalog view to inspect after imports, issuance, or runtime sync.
* **Response (200):** `RgbContractsResponse`

### POST `/api/v1/rgb/contracts/export`

* **Summary:** Export RGB contract
* **Description:** Exports a contract consignment. By default it returns JSON with a consignment key; when `download=true` it returns the encoded consignment bytes directly.
* **Request Body:** `RgbContractsExportRequest`
* **Response (200):** `RgbContractsExportResponse`

### POST `/api/v1/rgb/contracts/import`

* **Summary:** Import RGB contract
* **Description:** Imports a contract consignment from the raw request body. Use this with bytes produced by `/rgb/contracts/export?download=true` or `/rgb/consignments/{consignment_key}`. The body may be raw, gzip, or zip depending on the `format` query parameter.
* **Request Body:** `binary`
* **Response (200):** `RgbContractsImportResponse`

### POST `/api/v1/rgb/contracts/issue`

* **Summary:** Issue RGB contract
* **Description:** Issues a new RGB contract using an imported issuer plus an RGB-wallet UTXO. Typical flow: `POST /rgb/issuers/import` -> fund the RGB wallet -> `POST /rgb/sync` -> `POST /rgb/contracts/issue`. If `utxo` is omitted, the node auto-selects an unreserved RGB-wallet outpoint that carries no RGB allocations and returns 409 when none exists. An explicit `utxo` that already carries RGB allocations or is reserved is rejected with 409: each contract needs its own UTXO.
* **Request Body:** `RgbContractsIssueRequest`
* **Response (200):** `RgbContractsIssueResponse`

### GET `/api/v1/rgb/descriptor`

* **Summary:** Get RGB wallet descriptor
* **Description:** Returns the public RGB wallet root descriptor plus derived public descriptors used by address/signing workflows. This is primarily for audits, interoperability, or descriptor inspection; it does not spend funds or change wallet state.
* **Response (200):** `RgbDescriptorResponse`

### GET `/api/v1/rgb/issuers`

* **Summary:** List RGB issuers
* **Description:** Lists issuer files currently present in the local issuer registry. These names are used by `POST /rgb/contracts/issue`. Corrupt or unloadable issuer files are returned separately in `invalid_issuers` so callers can surface cleanup actions.
* **Response (200):** `RgbIssuersResponse`

### POST `/api/v1/rgb/issuers/import`

* **Summary:** Import RGB issuer
* **Description:** Imports an issuer archive into the local issuer registry. Typical flow before contract issuance: `POST /rgb/issuers/import` -> `POST /rgb/contracts/issue`. The raw request body may be a raw `.issuer` file or a gzip/zip archive carrying one issuer entry, selected via the `format` query parameter.
* **Request Body:** `binary`
* **Response (200):** `RgbIssuersImportResponse`

### POST `/api/v1/rgb/ln/invoice/create`

* **Summary:** Create RGB Lightning invoice
* **Description:** Creates an RGB-aware Lightning invoice using a contract id, asset amount, and optional BTC carrier amount. Explicit `btc_carrier_amount_msat` values are allowed down to 1 sat. If the field is omitted, the server starts from the active RGB carrier default floor and may auto-raise the invoice carrier to satisfy inbound HTLC limits or the 355-sat holder reserve threshold. A true 1-sat trimmed carrier still requires the selected receiving channel to already hold the non-dust holder reserve locally, otherwise the request is auto-raised or rejected with `HolderReserveTooLow`. The response returns the actual carrier embedded in the invoice.
* **Request Body:** `RgbLnInvoiceCreateRequest`
* **Response (200):** `RgbLnInvoiceResponse`

### POST `/api/v1/rgb/ln/invoice/create_for_hash`

* **Summary:** Create RGB hold invoice
* **Description:** Creates an RGB-aware hold invoice bound to an explicit payment hash. Explicit `btc_carrier_amount_msat` values are allowed down to 1 sat. If the field is omitted, the server starts from the active RGB carrier default floor and may auto-raise the invoice carrier to satisfy inbound HTLC limits or the 355-sat holder reserve threshold. A true 1-sat trimmed carrier still requires the selected receiving channel to already hold the non-dust holder reserve locally, otherwise the request is auto-raised or rejected with `HolderReserveTooLow`. The response returns the actual carrier embedded in the invoice.
* **Request Body:** `RgbLnInvoiceCreateForHashRequest`
* **Response (200):** `RgbLnInvoiceResponse`

### POST `/api/v1/rgb/ln/invoice/decode`

* **Summary:** Decode RGB Lightning invoice
* **Description:** Decodes an RGB-aware Lightning invoice and returns both BTC carrier fields and embedded RGB asset fields. Use this before `POST /rgb/ln/pay` when the caller needs to know whether the invoice already carries RGB metadata or whether explicit contract/asset fields must be supplied.
* **Request Body:** `RgbLnInvoiceDecodeRequest`
* **Response (200):** `RgbLnInvoiceDecodeResponse`

### POST `/api/v1/rgb/ln/invoice/estimate_carrier`

* **Summary:** Estimate RGB Lightning carrier
* **Description:** Returns a current-state, non-binding estimate for RGB Lightning invoice carrier amounts. The top-level amounts are conservative for invoices that do not bind a specific receiving channel. `channels[]` exposes per-channel estimates because different channels can require different carriers due to inbound HTLC limits, inbound capacity, or the RGB holder-reserve invariant. Explicit `btc_carrier_amount_msat` values are allowed down to 1 sat; `carrier_admission_threshold_msat` is only the default used when invoice creation omits the field. The final claim path still revalidates the actual receiving channels when payment arrives, so this endpoint is for UI disclosure and confirmation, not a settlement guarantee.
* **Response (200):** `RgbLnCarrierEstimateResponse`

### POST `/api/v1/rgb/ln/pay`

* **Summary:** Pay RGB Lightning invoice
* **Description:** Pays an RGB Lightning invoice. When the invoice already embeds RGB fields, the request can contain just the invoice. When it does not, callers must also supply `contract_id` and `asset_amount`. The BTC carrier amount inside an RGB invoice must be a fixed non-zero amount of at least 1 sat.
* **Request Body:** `RgbLnPayRequest`
* **Response (200):** `SendResponse`

### POST `/api/v1/rgb/new_address`

* **Summary:** New RGB address
* **Description:** Deprecated compatibility alias for `POST /rgb/address/new`. Generates a new address owned by the dedicated RGB wallet descriptor. Use this for `/rgb/utxos/fund`, `/rgb/utxos/top_up`, RGB invoice beneficiaries, and other outputs that should later appear in `/rgb/utxos` after `POST /rgb/sync`. Do not use it for ordinary BTC change; use `POST /wallet/address/new` for that.
* **Response (200):** `RgbNewAddressResponse`

### POST `/api/v1/rgb/onchain/invoice/create`

* **Summary:** Create RGB on-chain invoice
* **Description:** Creates an RGB on-chain invoice using either witness-out or blinded beneficiary mode. Set `use_witness_utxo=true` when you want an explicit witness-output beneficiary in the invoice. Set `use_witness_utxo=false` for blinded invoices; if `blinding_utxo` is omitted in that mode, the node auto-selects an unreserved RGB-wallet outpoint that carries no RGB allocations and returns 409 when none exists (create one with `POST /rgb/utxos/fund`). An explicit `blinding_utxo` is rejected when it already carries a different contract.
* **Request Body:** `RgbOnchainInvoiceCreateRequest`
* **Response (200):** `RgbOnchainInvoiceResponse`

### POST `/api/v1/rgb/onchain/invoice/decode`

* **Summary:** Decode RGB on-chain invoice
* **Description:** Parses an RGB on-chain invoice and returns beneficiary, amount, and expiry details. Use this before send/receive flows when a caller needs to inspect whether the invoice uses witness-out or blinded beneficiary mode.
* **Request Body:** `RgbOnchainInvoiceDecodeRequest`
* **Response (200):** `RgbOnchainInvoiceDecodeResponse`

### GET `/api/v1/rgb/onchain/payments`

* **Summary:** List RGB on-chain payments
* **Description:** Returns RGB on-chain payment history, optionally filtered by contract id. This is the lifecycle log for invoices, sends, receives, and associated consignment keys/download paths.
* **Response (200):** `RgbOnchainPaymentsResponse`

### POST `/api/v1/rgb/onchain/receive`

* **Summary:** Receive RGB on-chain payment
* **Description:** Accepts an RGB on-chain consignment into the local wallet. JSON mode is best when the caller already has a `consignment_key` plus either `invoice` or `payment_id`. Binary mode is for raw/gzip/zip consignment uploads and requires `payment_id` in the query string so the node can map the upload to an existing payment record. When the invoice was created elsewhere, prefer JSON mode and pass the full invoice string.
* **Request Body:** `RgbOnchainReceiveRequest`
* **Response (200):** `RgbOnchainReceiveResponse`

### POST `/api/v1/rgb/onchain/send`

* **Summary:** Send RGB on-chain payment
* **Description:** Builds and broadcasts an RGB on-chain payment transaction for an invoice. Use this for contract-bearing RGB transfers, not for empty RGB-UTXO lifecycle management (`/rgb/utxos/fund`, `/rgb/utxos/top_up`, `/rgb/utxos/sweep`). The response returns a `consignment_key`; receivers or follow-up tooling typically need that consignment to complete the transfer.
* **Request Body:** `RgbOnchainSendRequest`
* **Response (200):** `RgbOnchainSendResponse`

### POST `/api/v1/rgb/sign_message`

* **Summary:** Sign message with RGB wallet key
* **Description:** Signs an arbitrary message using the RGB wallet descriptor key. `bitcoin_signed_message` uses the request `message` string directly. `ecdsa` interprets the request `message` as bytes encoded with the requested `encoding`, then signs the SHA-256 digest of those bytes. The response `signature` uses the same `encoding`.
* **Request Body:** `RgbSignMessageRequest`
* **Response (200):** `RgbSignMessageResponse`

### POST `/api/v1/rgb/sync`

* **Summary:** Sync RGB runtime
* **Description:** Synchronizes the RGB runtime/stockpile with the configured chain data and then refreshes the node's ordinary wallet view without triggering a second RGB refresh. Call this after funding the RGB wallet, importing or issuing contracts, broadcasting RGB on-chain operations, or when confirmations change and you want `/rgb/utxos`, `/rgb/contracts`, and RGB balances to reflect the latest state.
* **Response (200):** `OkResponse`

### GET `/api/v1/rgb/utxos`

* **Summary:** List RGB UTXOs
* **Description:** Returns the canonical RGB spend-domain outpoint view, including RGB allocations, semantic spend roles, and txoscope-backed lock metadata. Newly created or newly confirmed RGB outputs usually require `POST /rgb/sync` before they appear here. By default this uses a fast cached view; pass `refresh=true` to reconcile txoscope state and refresh confirmation heights for already-known RGB outpoints.
* **Response (200):** `RgbUtxosResponse`

### POST `/api/v1/rgb/utxos/fund`

* **Summary:** Fund RGB UTXOs
* **Description:** Low-level, stateless primitive that converts exact ordinary BTC-wallet inputs into one or more empty RGB-wallet outputs. Typical flow: `POST /wallet/sync` -> `GET /wallet/utxos` (pick exact inputs) -> `POST /rgb/address/new` (one per RGB output) -> `POST /wallet/address/new` (change) -> `POST /rgb/utxos/fund` -> `POST /rgb/sync`. The handler does not auto-select inputs or change outputs.
* **Request Body:** `RgbUtxosFundRequest`
* **Response (200):** `RgbUtxosFundResponse`

### POST `/api/v1/rgb/utxos/merge`

* **Summary:** Merge RGB UTXOs onto one destination
* **Description:** Consolidates every spendable RGB UTXO of one contract onto an existing RGB-wallet destination outpoint via a blinded self-transfer. Inputs are auto-selected (deeply confirmed, unlocked, single-asset carriers); a single call consumes at most 256 inputs and reports the remainder via `remaining_count`. UTXOs bound to pending receive invoices are skipped unless `include_invoice_bound_utxos=true`, which also marks the affected invoices expired. Poll `GET /rgb/utxos/merge/status` until `done`.
* **Request Body:** `RgbUtxosMergeRequest`
* **Response (200):** `RgbUtxosMergeResponse`

### GET `/api/v1/rgb/utxos/merge/status`

* **Summary:** RGB UTXO merge status
* **Description:** Lists every merge whose destination reservation is still held, newest first, and auto-releases the reservation of each merge that is deeply confirmed (reported as `done`). Takes no parameters, so callers can recover in-flight merges after losing local state; released merges disappear from subsequent responses. Poll until the merge you care about reports `done` (or the list is empty).
* **Response (200):** `RgbUtxosMergeStatusResponse`

### POST `/api/v1/rgb/utxos/release`

* **Summary:** Release RGB UTXO reservation
* **Description:** Clears a manual reservation previously created by `POST /rgb/utxos/reserve`. Prefer releasing by `reservation_id`; `outpoint` is a convenience fallback when the id is unavailable.
* **Request Body:** `RgbUtxosReleaseRequest`
* **Response (200):** `RgbUtxosReleaseResponse`

### POST `/api/v1/rgb/utxos/reserve`

* **Summary:** Reserve RGB UTXO
* **Description:** Temporarily marks an RGB-wallet outpoint unavailable for other flows. Use this around multi-step caller-driven sequences when you first select an outpoint from `GET /rgb/utxos` and need it to stay stable until a later operation. If `outpoint` is omitted, the node auto-selects one available RGB-wallet UTXO.
* **Request Body:** `RgbUtxosReserveRequest`
* **Response (200):** `RgbUtxosReserveResponse`

### POST `/api/v1/rgb/utxos/split`

* **Summary:** Split a mixed-asset RGB UTXO
* **Description:** Spends one confirmed, unlocked RGB UTXO that carries more than one contract and moves each contract, with its full amount, to its own new RGB-wallet output in a single transaction. The node generates the new addresses; the caller does not pick contracts and cannot split only some of them. At most 16 contracts per call. No invoice or consignment is produced. `l1_inputs` may be empty when the input's own BTC covers the new outputs and the fee; when `change_address` is omitted the node derives one. Typical flow: `POST /rgb/sync` -> `GET /rgb/utxos` (pick the input with `has_mixed_asset_allocations`) -> optionally `POST /wallet/sync` + `GET /wallet/utxos` (pick BTC inputs) -> `POST /rgb/utxos/split`.
* **Request Body:** `RgbUtxosSplitRequest`
* **Response (200):** `RgbUtxosSplitResponse`

### GET `/api/v1/rgb/utxos/summary`

* **Summary:** Summarize RGB UTXOs
* **Description:** Deprecated compatibility projection. Use `GET /rgb/utxos` for the canonical RGB UTXO view with allocations, spend roles, and lock metadata. By default this uses a fast cached view; pass `refresh=true` to reconcile txoscope state and refresh confirmation heights for already-known RGB outpoints.
* **Response (200):** `RgbUtxosSummaryResponse`

### POST `/api/v1/rgb/utxos/sweep`

* **Summary:** Sweep empty RGB UTXO
* **Description:** Low-level primitive that spends one empty, confirmed, unlocked RGB-wallet output back to an ordinary BTC-wallet address. Use this only for RGB outpoints with no allocations; otherwise use normal RGB payment flows or `/rgb/utxos/top_up`. Typical flow: `POST /rgb/sync` -> `GET /rgb/utxos` -> `POST /wallet/address/new` -> `POST /rgb/utxos/sweep`.
* **Request Body:** `RgbUtxosSweepRequest`
* **Response (200):** `RgbUtxosSweepResponse`

### POST `/api/v1/rgb/utxos/top_up`

* **Summary:** Increase RGB UTXO capacity
* **Description:** Low-level primitive that replaces one confirmed, unlocked RGB UTXO with a larger RGB-wallet output while preserving its anchored single-contract RGB state. Typical flow: `POST /rgb/sync` -> `GET /rgb/utxos` (pick the RGB input) -> `POST /wallet/sync` + `GET /wallet/utxos` (pick extra BTC inputs) -> `POST /rgb/address/new` (replacement output) -> `POST /wallet/address/new` (change) -> `POST /rgb/utxos/top_up`. The response includes a `consignment_key` for the replacement transfer.
* **Request Body:** `RgbUtxosTopUpRequest`
* **Response (200):** `RgbUtxosTopUpResponse`

### POST `/api/v1/spontaneous/send`

* **Summary:** Send spontaneous payment
* **Description:** Sends a keysend payment, optionally with custom TLV records.
* **Request Body:** `SpontaneousSendRequest`
* **Response (200):** `SendResponse`

### GET `/api/v1/status`

* **Summary:** Node status
* **Description:** Returns the current runtime, listener, and best-block status of the node.
* **Response (200):** `StatusDto`

### POST `/api/v1/swap/accept`

* **Summary:** Accept swap offer
* **Description:** Taker accepts an out-of-band offer string, registering the intercept whitelist so the maker's circular payment can be forwarded once executed.

Acceptance persists the bound quote and full route, then sends a best-effort acceptance notification to the maker. The maker must observe Accepted or coordinate acceptance out of band before using force.
* **Request Body:** `SwapStringRequest`
* **Response (200):** `SwapInfoDto`

### POST `/api/v1/swap/decode`

* **Summary:** Preview swap offer
* **Description:** Decodes an out-of-band offer string without persisting it, so a prospective taker can preview its terms before calling /swap/accept.
* **Request Body:** `SwapStringRequest`
* **Response (200):** `SwapInfoDto`

### POST `/api/v1/swap/execute`

* **Summary:** Execute swap
* **Description:** Maker *initiates* the circular payment for a previously created offer. Accepts the stable `execution_id` (or `payment_hash`) for both direct and multi-hop swaps; full paths, versioned plans and send attempts are persisted. `swap_string` remains supported. Optional `maker_to_taker` and `taker_to_maker` replacements must satisfy the accepted quote constraints. Re-executing after restart reconciles any prepared attempt with the payment engine before allowing another send.

**A 200 response means the payment was initiated, NOT that the swap settled.** Settlement is asynchronous. The returned `status` is normally `InFlight`; poll `GET /swap/{payment_hash}` until it reaches `Settled` (success — channel balances have moved) or `Failed` (see `last_error` there).

Execute is gated on acceptance: it refuses with `SwapNotAcceptedYet` until the taker's `/swap/accept` has reached this node over the network (the swap shows `Accepted`). Poll `GET /swap/{payment_hash}` for `Accepted` first, or pass `force: true` to bypass the gate (acceptance coordinated out-of-band, or an older taker that doesn't signal). Execute is also rejected up front if the taker lacks the channel BTC capacity to forward the BTC leg (`SwapInsufficientCounterpartyCapacity`) or the peer is offline.
* **Request Body:** `SwapExecuteRequest`
* **Response (200):** `SwapExecuteResponse`

### GET `/api/v1/swap/list`

* **Summary:** List swaps
* **Description:** Returns all swaps this node is participating in, as either maker or taker.
* **Response (200):** `SwapInfoDto[]`

### POST `/api/v1/swap/offers`

* **Summary:** Create swap offer
* **Description:** Maker creates a single-hop BTC<->RGB swap offer and returns the out-of-band offer string to hand to the counterparty (e.g. via QR code or chat).
* **Request Body:** `SwapCreateOfferRequest`
* **Response (200):** `SwapOfferResponse`

### POST `/api/v1/swap/offers/multihop`

* **Summary:** Create multi-hop swap offer
* **Description:** Create a quote with maker_to_taker and taker_to_maker routes (legacy rgb_path/btc_path aliases accepted). Bind the economic terms, circular HTLC settlement and routing constraints. The maker pays both leg fees; the return fee is deducted from the amount received by the maker. Supply constraints to authorize nonzero fees or route changes; omission binds the exact route with max_fee_msat = 0 on both legs. Fees are derived from directional channel base and proportional forwarding fees; 1000 msat is not a universal protocol minimum. Execution returns SwapFeeBudgetTooLow with the leg, provided_max_fee_msat and required_min_fee_msat when a budget is exceeded.
* **Request Body:** `SwapCreateMultihopOfferRequest`
* **Response (200):** `SwapOfferResponse`

### DELETE `/api/v1/swap/{payment_hash}`

* **Summary:** Cancel swap
* **Description:** Cancels a swap locally by removing it from the store. This is a local-only operation — the counterparty is not notified. Only the maker may cancel, and only before the swap enters the in-flight state.
* **Response (200):** `OkResponse`

### GET `/api/v1/swap/{payment_hash}`

* **Summary:** Get swap
* **Description:** Returns the full details of a single swap by payment hash. **This is the source of truth for whether a swap actually completed** — poll it after `/swap/execute`: the swap succeeded only once `status` is `Settled` (channel balances have moved). If `status` is `Failed`, `last_error` carries the reason (e.g. `RetriesExhausted`). A swap stuck at `InFlight`/`Accepted` has not completed.
* **Response (200):** `SwapInfoDto`
* **Response (404):** Unknown swap
* **Response (500):** Corrupt or unsupported stored swap

### POST `/api/v1/swap/{payment_hash}/reconcile`

* **Summary:** Reconcile swap payment outcome without sending
* **Response (200):** NotRequired, OutcomeUnknown, Pending, Settled or Failed
* **Response (500):** Unreadable swap or persistence failure

### GET `/api/v1/version`

* **Summary:** API version
* **Description:** Returns HTTP API versioning metadata for compatibility checks.
* **Response (200):** `VersionResponse`

### GET `/api/v1/wallet/address/current`

* **Summary:** Current on-chain address
* **Description:** Returns the most recently generated ordinary BTC wallet address without advancing the derivation index. Returns `404 address_not_initialized` until an address has been generated with `POST /wallet/address/new` or the deprecated `POST /wallet/new_address` alias.
* **Response (200):** `WalletNewAddressResponse`
* **Response (404):** No wallet address has been generated yet

### POST `/api/v1/wallet/address/new`

* **Summary:** New on-chain address
* **Description:** Generates and persists a new receive/change address from the ordinary BTC wallet account. This advances the external address index. Use `GET /wallet/address/current` when refreshing an existing receive screen.
* **Response (200):** `WalletNewAddressResponse`

### POST `/api/v1/wallet/new_address`

* **Summary:** New on-chain address
* **Description:** Deprecated compatibility alias for `POST /wallet/address/new`. Generates a new receive/change address from the ordinary BTC wallet account. Use this for plain BTC funding, explicit change on RGB UTXO-management calls, and outputs that should later appear in `/wallet/utxos`. Do not use it for RGB-owned outputs; use `POST /rgb/address/new` for those.
* **Response (200):** `WalletNewAddressResponse`

### POST `/api/v1/wallet/send`

* **Summary:** Send ordinary on-chain BTC
* **Description:** Broadcasts an ordinary BTC payment from the BDK wallet account. This is not RGB (`POST /rgb/onchain/send`). RGB-colored outpoints are excluded by the wallet. Typical flow: `POST /wallet/sync` → `GET /balances` / `GET /wallet/utxos` → `POST /wallet/send`. Omit `fee_rate_sats_per_vb` to let the node estimate.
* **Request Body:** `WalletSendRequest`
* **Response (200):** `WalletSendResponse`
* **Response (400):** Invalid request, address, amount, fee rate, or insufficient funds

### POST `/api/v1/wallet/send_all`

* **Summary:** Send all ordinary on-chain BTC
* **Description:** Drains ordinary BTC from the BDK wallet to the given address. This is not RGB. RGB-colored outpoints are excluded by the wallet. `retain_reserves` is required: `true` keeps the Anchor-channel reserve; `false` also spends reserves (dangerous with open Anchor channels). Typical flow: `POST /wallet/sync` → `GET /balances` / `GET /wallet/utxos` → `POST /wallet/send_all`. Omit `fee_rate_sats_per_vb` to let the node estimate.
* **Request Body:** `WalletSendAllRequest`
* **Response (200):** `WalletSendResponse`
* **Response (400):** Invalid request, address, fee rate, or insufficient funds

### POST `/api/v1/wallet/sync`

* **Summary:** Sync wallet
* **Description:** Synchronizes the ordinary BTC wallet with the configured chain source and persists newly observed wallet outputs. Call this before selecting inputs from `GET /wallet/utxos`, or before expecting fresh receive/change outputs to appear in the ordinary wallet view.
* **Response (200):** `OkResponse`

### GET `/api/v1/wallet/utxo/status`

* **Summary:** Get UTXO status
* **Description:** Returns the recorded txoscope state, ownership, operation, lock and primary unavailability reason for one known UTXO. This is read-only and does not clean up expired reservations or reserve the input.
* **Response (200):** `WalletUtxoStatusDto`
* **Response (400):** Invalid outpoint or wallet state
* **Response (404):** The outpoint is not known to txoscope

### GET `/api/v1/wallet/utxos`

* **Summary:** List ordinary L1 wallet UTXOs
* **Description:** Returns only ordinary BTC-account outpoints according to txoscope classification, together with txoscope-backed lock metadata. Newly discovered wallet outputs appear here only after `POST /wallet/sync`. Pass `refresh=true` to reconcile txoscope state and refresh confirmation heights for already-known outputs; it does not discover new wallet outputs on its own.
* **Response (200):** `WalletUtxosResponse`
