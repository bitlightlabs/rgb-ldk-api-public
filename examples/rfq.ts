import { RgbLdkNodeClient } from "@bitlightlabs/rgbldk-node-client";

import type {
  RfqBuyInvoiceDto,
  RfqBuyPreparationDto,
  RfqExecutionDto,
  RfqExecutionsQuery,
  RfqMakerPolicyResponse,
  RfqPrepareBuyRequest,
  RfqReconciliationDto,
  RfqSellPaymentContextDto,
  RfqSellPreparationDto,
  RfqSellPrepareRequest,
  RfqSetMakerPolicyRequest,
  RfqTermsDto,
} from "@bitlightlabs/rgbldk-node-api-types";

/** Preserve the complete execution diagnostic for recovery and UI decisions. */
export class RfqExecutionError extends Error {
  readonly failure: RfqExecutionDto["last_failure"];

  constructor(readonly execution: RfqExecutionDto) {
    super(
      `RFQ ${execution.execution_id}: ${execution.phase}; ${execution.last_failure?.detail ?? "query reconciliation"}`,
    );
    this.name = "RfqExecutionError";
    this.failure = execution.last_failure;
  }
}

const executionPath = (id: string) =>
  `/api/v1/rfq/executions/${encodeURIComponent(id)}`;

const tradePath = (direction: "buy" | "sell", id: string) =>
  `/api/v1/rfq/${direction}/${encodeURIComponent(id)}`;

/** Keep the ID even when polling or an HTTP request fails. Query this same node again. */
export async function waitForExecution(
  client: RgbLdkNodeClient,
  id: string,
  ready: (execution: RfqExecutionDto) => boolean,
  signal: AbortSignal,
  maxPolls = 60,
): Promise<RfqExecutionDto> {
  for (let attempt = 0; attempt < maxPolls; attempt += 1) {
    signal.throwIfAborted();

    const current = await client.getJson<RfqExecutionDto>(executionPath(id));

    if (["failed", "cancelled", "expired"].includes(current.phase)) {
      throw new RfqExecutionError(current);
    }

    if (ready(current)) {
      return current;
    }

    await new Promise<void>((resolve) => setTimeout(resolve, 1000));
  }

  throw new Error(`RFQ ${id} still pending; retain its ID and query again`);
}

/** Recipient node. The ordinary BTC payer pays the resulting invoice through its own wallet. */
export async function buyRgb(
  recipient: RgbLdkNodeClient,
  request: RfqPrepareBuyRequest,
  saveId: (id: string) => void,
  approve: (terms: RfqTermsDto) => Promise<boolean>,
  signal: AbortSignal,
): Promise<RfqBuyInvoiceDto | undefined> {
  const prepared = await recipient.postJson<
    RfqPrepareBuyRequest,
    RfqBuyPreparationDto
  >("/api/v1/rfq/buy/prepare", request);

  saveId(prepared.execution_id);

  const path = tradePath("buy", prepared.execution_id);

  await recipient.postJson<null, RfqExecutionDto>(`${path}/quote`, null);

  const quoted = await waitForExecution(
    recipient,
    prepared.execution_id,
    (record) => record.readiness === "quoted" && record.terms != null,
    signal,
  );

  if (!quoted.terms || !(await approve(quoted.terms))) {
    return undefined;
  }

  await recipient.postJson<null, RfqExecutionDto>(`${path}/confirm`, null);

  await waitForExecution(
    recipient,
    prepared.execution_id,
    (record) => record.phase === "armed" && record.readiness === "ready",
    signal,
  );

  return recipient.getJson<RfqBuyInvoiceDto>(`${path}/invoice`);
}

/** RGB sender node. The merchant supplies its original amount-bearing BTC BOLT11 invoice. */
export async function sellRgb(
  sender: RgbLdkNodeClient,
  request: RfqSellPrepareRequest,
  saveId: (id: string) => void,
  approve: (terms: RfqTermsDto) => Promise<boolean>,
  signal: AbortSignal,
): Promise<
  { execution: RfqExecutionDto; context: RfqSellPaymentContextDto } | undefined
> {
  const prepared = await sender.postJson<
    RfqSellPrepareRequest,
    RfqSellPreparationDto
  >("/api/v1/rfq/sell/prepare", request);

  saveId(prepared.execution_id);

  const path = tradePath("sell", prepared.execution_id);

  await sender.postJson<null, RfqExecutionDto>(`${path}/quote`, null);

  const quoted = await waitForExecution(
    sender,
    prepared.execution_id,
    (record) => record.terms != null,
    signal,
  );

  if (!quoted.terms || !(await approve(quoted.terms))) {
    return undefined;
  }

  await sender.postJson<null, RfqExecutionDto>(`${path}/confirm`, null);

  await waitForExecution(
    sender,
    prepared.execution_id,
    (record) => record.phase === "armed" && record.readiness === "ready",
    signal,
  );

  const context = await sender.getJson<RfqSellPaymentContextDto>(
    `${path}/context`,
  );

  const execution = await sender.postJson<null, RfqExecutionDto>(
    `${path}/execute`,
    null,
  );

  return {
    execution,
    context,
  }; // Read phase === "settled" before displaying completion.
}

export async function makerPolicy(
  maker: RgbLdkNodeClient,
  update?: RfqSetMakerPolicyRequest,
) {
  return update === undefined
    ? maker.getJson<RfqMakerPolicyResponse>("/api/v1/rfq/maker/policy")
    : maker.putJson<RfqSetMakerPolicyRequest, RfqMakerPolicyResponse>(
        "/api/v1/rfq/maker/policy",
        update,
      );
}

export async function executionPage(
  client: RgbLdkNodeClient,
  query: RfqExecutionsQuery,
) {
  const params = new URLSearchParams();

  for (const [key, value] of Object.entries(query)) {
    if (value != null) {
      params.set(key, String(value));
    }
  }

  const response = await client.getJsonWithHeaders<RfqExecutionDto[]>(
    `/api/v1/rfq/executions?${params}`,
  );

  return {
    executions: response.data,
    nextCursor: response.headers.get("X-Next-Cursor"),
  };
}

/** Explicit recovery/cancellation actions; polling uses GET only. */
export async function cancelExecution(client: RgbLdkNodeClient, id: string) {
  return client.postJson<null, RfqExecutionDto>(
    `${executionPath(id)}/cancel`,
    null,
  );
}

export async function reconcileExecution(client: RgbLdkNodeClient, id: string) {
  return client.postJson<null, RfqReconciliationDto>(
    `${executionPath(id)}/reconcile`,
    null,
  );
}

/** Call on the maker's node before submission, then inspect the updated execution and terms. */
export async function replanSellTail(maker: RgbLdkNodeClient, id: string) {
  return maker.postJson<null, RfqExecutionDto>(
    `${tradePath("sell", id)}/replan-tail`,
    null,
  );
}

export { rfqError } from "./rfq-diagnostics.js";
