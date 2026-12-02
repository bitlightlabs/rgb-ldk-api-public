import assert from "node:assert/strict";

import { readFile } from "node:fs/promises";

import test from "node:test";

import ts from "typescript";

// Run the actual example, resolving its workspace package import to the built client.
const source = await readFile(
  new URL("../examples/rfq.ts", import.meta.url),
  "utf8",
);

const clientUrl = new URL(
  "../packages/rgbldk-node-client/dist/index.js",
  import.meta.url,
).href;

const diagnosticSource = await readFile(
  new URL("../examples/rfq-diagnostics.ts", import.meta.url),
  "utf8",
);
const diagnosticJavascript = ts
  .transpileModule(diagnosticSource, {
    compilerOptions: {
      target: ts.ScriptTarget.ES2022,
      module: ts.ModuleKind.ES2022,
    },
  })
  .outputText.replaceAll(
    '"@bitlightlabs/rgbldk-node-client"',
    JSON.stringify(clientUrl),
  );
const diagnosticUrl = `data:text/javascript;base64,${Buffer.from(diagnosticJavascript).toString("base64")}`;

const javascript = ts
  .transpileModule(source, {
    compilerOptions: {
      target: ts.ScriptTarget.ES2022,
      module: ts.ModuleKind.ES2022,
    },
  })
  .outputText.replaceAll(
    '"@bitlightlabs/rgbldk-node-client"',
    JSON.stringify(clientUrl),
  )
  .replaceAll('"./rfq-diagnostics.js"', JSON.stringify(diagnosticUrl));

const { sellRgb, rfqError, waitForExecution, RfqExecutionError } = await import(
  `data:text/javascript;base64,${Buffer.from(javascript).toString("base64")}`
);

test("Sell approves populated terms when the original invoice makes readiness ready before confirmation", async () => {
  const id = "ab".repeat(16);
  const calls = [];

  const terms = {
    rgb_amount: "1",
    invoice_amount_msat: "2000000",
    carrier_msat: "1000000",
  };

  let reads = 0;
  const client = {
    async postJson(path) {
      calls.push(path);

      if (path.endsWith("/prepare")) {
        return {
          execution_id: id,
          payment_hash: "cd".repeat(32),
        };
      }

      return {
        execution_id: id,
        phase: path.endsWith("/execute") ? "executing" : "preparing",
      };
    },
    async getJson(path) {
      if (path.endsWith("/context")) {
        return {
          execution_id: id,
          fee_bearer: "maker_btc",
        };
      }

      reads += 1;

      return {
        execution_id: id,
        phase: reads === 1 ? "preparing" : "armed",
        readiness: "ready",
        terms,
        invoice: "original-merchant-invoice",
      };
    },
  };

  let saved;

  const result = await sellRgb(
    client,
    { invoice: "original-merchant-invoice" },
    (value) => {
      saved = value;
    },
    async (quoted) => {
      assert.deepEqual(quoted, terms);

      return true;
    },
    AbortSignal.timeout(200),
  );

  assert.equal(saved, id);
  assert.equal(reads, 2);
  assert.deepEqual(calls, [
    "/api/v1/rfq/sell/prepare",
    `/api/v1/rfq/sell/${id}/quote`,
    `/api/v1/rfq/sell/${id}/confirm`,
    `/api/v1/rfq/sell/${id}/execute`,
  ]);
  assert.equal(result.execution.phase, "executing");
  assert.equal(result.context.fee_bearer, "maker_btc");
});

test("failed executions retain their structured failure even when quoted terms are present", async () => {
  const failure = {
    code: "quote_rejected",
    reason: "no_route",
    detail: "route unavailable",
    details: {
      kind: "ceiling_exceeded",
      field: "max_rgb_amount",
      quoted: "9007199254740993",
      ceiling: "1",
    },
  };
  const execution = {
    execution_id: "execution",
    phase: "failed",
    terms: {},
    last_failure: failure,
  };
  await assert.rejects(
    waitForExecution(
      { getJson: async () => execution },
      "execution",
      (value) => value.terms != null,
      new AbortController().signal,
    ),
    (error) => {
      assert.ok(error instanceof RfqExecutionError);
      assert.equal(error.execution, execution);
      assert.deepEqual(error.failure, failure);
      assert.match(error.message, /route unavailable/);
      return true;
    },
  );
});

test("RFQ error decoding retains structured variants and handles redacted or malformed metadata", async () => {
  const { HttpError } = await import(clientUrl);
  const variants = [
    {
      kind: "ceiling_exceeded",
      field: "max_rgb_amount",
      quoted: "9007199254740993",
      ceiling: "1",
    },
    {
      kind: "channel_capacity",
      channel_id: "channel",
      peer: "peer",
      usable: false,
      rgb_outbound: "0",
      inbound_capacity_msat: "18446744073709551615",
      inbound_htlc_minimum_msat: "1",
    },
    {
      kind: "tail_route_unavailable",
      payee: "payee",
      required_msat: "1000",
      max_path_count: 1,
      hint_count: 0,
      router_error: "route unavailable",
      channels_truncated: false,
      channels: [
        {
          channel_id: "channel",
          peer: "peer",
          peer_is_payee: true,
          usable: false,
          is_rgb: false,
          outbound_msat: "0",
          next_outbound_htlc_limit_msat: "0",
          next_outbound_htlc_minimum_msat: "1",
        },
      ],
    },
    {
      kind: "phase_transition",
      operation: "confirm",
      expected: "quoted",
      actual_phase: "preparing",
      handshake: "idle",
      role: "maker",
      direction: "rgb_to_btc",
      has_terms: false,
      has_plan: false,
      prior_failure_reason: "no_route",
    },
  ];
  const decode = (body) => rfqError(new HttpError(409, JSON.stringify(body)));
  for (const details of variants) {
    const body = {
      error: "quote rejected",
      code: "quote_rejected",
      reason: "no_route",
      details,
    };
    assert.deepEqual(decode(body), body);
  }
  assert.equal(
    decode({ error: "redacted", code: "quote_rejected", reason: "no_route" })
      .details,
    undefined,
  );
  for (const details of [
    { ...variants[0], quoted: 9007199254740993 },
    { ...variants[0], quoted: "18446744073709551616" },
    { kind: "future" },
    { ...variants[2], channels: [{}] },
  ]) {
    assert.equal(
      decode({ error: "quote rejected", reason: "no_route", details }).details,
      undefined,
    );
  }
  assert.equal(rfqError(new Error("unrelated")), undefined);
  assert.equal(decode({ error: 42 }), undefined);
});
