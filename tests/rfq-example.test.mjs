import assert from "node:assert/strict";

import { readFile } from "node:fs/promises";

import test from "node:test";

import ts from "typescript";

// Run the actual example, resolving its workspace package import to the built client.
const source = await readFile(new URL("../examples/rfq.ts", import.meta.url), "utf8");

const clientUrl = new URL("../packages/rgbldk-node-client/dist/index.js", import.meta.url).href;

const javascript = ts
  .transpileModule(source, {
    compilerOptions: {
      target: ts.ScriptTarget.ES2022,
      module: ts.ModuleKind.ES2022,
    },
  })
  .outputText.replaceAll('"@bitlightlabs/rgbldk-node-client"', JSON.stringify(clientUrl));

const { sellRgb } = await import(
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
