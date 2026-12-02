import assert from "node:assert/strict";

import { readFile } from "node:fs/promises";

import test from "node:test";

import {
  HttpError,
  RgbLdkNodeClient,
} from "../packages/rgbldk-node-client/dist/index.js";

const spec = JSON.parse(
  await readFile(new URL("../generated/spec/openapi.json", import.meta.url)),
);

const id = "ab".repeat(16);

const hash = "cd".repeat(32);

test("all 16 RFQ operations retain their HTTP method, authentication, path and pagination header", async () => {
  const calls = [];

  const client = new RgbLdkNodeClient({
    baseUrl: "https://node.example/",
    token: {
      kind: "fixed",
      token: "test-token",
    },
    fetchImpl: async (url, init) => {
      calls.push({
        url: new URL(url),
        ...init,
      });

      return Response.json([], { headers: { "X-Next-Cursor": id } });
    },
  });

  const query = new URLSearchParams({
    direction: "rgb_to_btc",
    local_role: "requester",
    phase: "armed",
    payment_hash: hash,
    limit: "20",
    cursor: id,
  });

  const operations = Object.entries(spec.paths)
    .filter(([path]) => path.startsWith("/rfq/"))
    .flatMap(([path, methods]) =>
      Object.keys(methods).map((method) => ({
        path,
        method,
      })),
    );

  assert.equal(operations.length, 16);

  for (const { path, method } of operations) {
    const route = "/api/v1" + path.replace("{execution_id}", id);

    if (method === "get") {
      const response = await client.getJsonWithHeaders(
        path === "/rfq/executions" ? `${route}?${query}` : route,
      );

      assert.equal(response.headers.get("x-next-cursor"), id);
      assert.deepEqual(response.data, []);
    } else if (method === "put") {
      await client.putJson(route, { policy: null });
    } else {
      await client.postJson(route, null);
    }

    const call = calls.at(-1);

    assert.equal(call.url.pathname, route);
    assert.equal(call.method, method.toUpperCase());
    assert.equal(call.headers.Authorization, "Bearer test-token");
  }

  const listing = calls.find(
    (call) => call.url.pathname === "/api/v1/rfq/executions",
  );

  assert.equal(listing.url.searchParams.toString(), query.toString());

  const update = calls.find((call) => call.method === "PUT");

  assert.deepEqual(JSON.parse(update.body), { policy: null });
});

test("PUT preserves exact bid/ask amounts and exposes RFQ recovery errors", async () => {
  const policy = {
    asset_rates: {
      "contract:from-node": {
        base_rgb_units: "100000000",
        buy_msat: "9007199254740993",
        sell_msat: null,
      },
    },
  };

  const client = new RgbLdkNodeClient({
    baseUrl: "https://node.example",
    fetchImpl: async (_url, init) => {
      assert.deepEqual(JSON.parse(init.body), { policy });

      return Response.json(
        {
          error: "query the original execution",
          code: "outcome_unknown",
          reason: "no_route",
          details: {
            kind: "ceiling_exceeded",
            field: "max_rgb_amount",
            quoted: "9007199254740993",
            ceiling: "9007199254740992",
          },
        },
        { status: 503 },
      );
    },
  });

  await assert.rejects(
    client.putJson("/api/v1/rfq/maker/policy", { policy }),
    (error) => {
      assert.ok(error instanceof HttpError);
      assert.equal(error.status, 503);
      assert.equal(error.body.code, "outcome_unknown");
      assert.equal(error.body.reason, "no_route");
      assert.equal(error.body.details.quoted, "9007199254740993");

      return true;
    },
  );
});

test("header-preserving GET retains the RFQ error envelope", async () => {
  const client = new RgbLdkNodeClient({
    baseUrl: "https://node.example",
    fetchImpl: async () =>
      Response.json(
        {
          error: "invoice awaits readiness",
          code: "invoice_not_published",
        },
        { status: 409 },
      ),
  });

  await assert.rejects(
    client.getJsonWithHeaders(`/api/v1/rfq/buy/${id}/invoice`),
    (error) => {
      assert.ok(error instanceof HttpError);
      assert.equal(error.status, 409);
      assert.equal(error.body.code, "invoice_not_published");

      return true;
    },
  );
});
