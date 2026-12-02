import { HttpError } from "@bitlightlabs/rgbldk-node-client";
import type {
  RfqErrorDto,
  RfqFailureDetails,
  TailChannelSnapshot,
} from "@bitlightlabs/rgbldk-node-api-types";

const failureReasons = new Set([
  "policy_missing",
  "ceiling",
  "capacity",
  "channel_unknown",
  "identity",
  "amount",
  "window",
  "no_route",
]);
const maxU64 = 18446744073709551615n;

function object(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function strings(value: Record<string, unknown>, ...keys: string[]): boolean {
  return keys.every((key) => typeof value[key] === "string");
}

function booleans(value: Record<string, unknown>, ...keys: string[]): boolean {
  return keys.every((key) => typeof value[key] === "boolean");
}

function decimal(value: unknown): boolean {
  return (
    typeof value === "string" && /^\d+$/.test(value) && BigInt(value) <= maxU64
  );
}

function decimals(value: Record<string, unknown>, ...keys: string[]): boolean {
  return keys.every((key) => decimal(value[key]));
}

function optionalDecimals(
  value: Record<string, unknown>,
  ...keys: string[]
): boolean {
  return keys.every((key) => value[key] === undefined || decimal(value[key]));
}

function channel(value: unknown): value is TailChannelSnapshot {
  return (
    object(value) &&
    strings(value, "channel_id", "peer") &&
    booleans(value, "peer_is_payee", "usable", "is_rgb") &&
    decimals(
      value,
      "outbound_msat",
      "next_outbound_htlc_limit_msat",
      "next_outbound_htlc_minimum_msat",
    )
  );
}

function failureDetails(value: unknown): value is RfqFailureDetails {
  if (!object(value)) return false;

  switch (value.kind) {
    case "tail_route_unavailable":
      return (
        strings(value, "payee", "router_error") &&
        decimals(value, "required_msat") &&
        typeof value.max_path_count === "number" &&
        Number.isInteger(value.max_path_count) &&
        value.max_path_count >= 0 &&
        value.max_path_count <= 255 &&
        typeof value.hint_count === "number" &&
        Number.isSafeInteger(value.hint_count) &&
        value.hint_count >= 0 &&
        booleans(value, "channels_truncated") &&
        Array.isArray(value.channels) &&
        value.channels.every(channel)
      );
    case "channel_capacity":
      return (
        strings(value, "channel_id", "peer") &&
        booleans(value, "usable") &&
        decimals(
          value,
          "rgb_outbound",
          "inbound_capacity_msat",
          "inbound_htlc_minimum_msat",
        ) &&
        optionalDecimals(
          value,
          "required_rgb",
          "carrier_msat",
          "inbound_htlc_maximum_msat",
        )
      );
    case "ceiling_exceeded":
      return strings(value, "field") && decimals(value, "quoted", "ceiling");
    case "phase_transition":
      return (
        strings(
          value,
          "operation",
          "expected",
          "actual_phase",
          "handshake",
          "role",
          "direction",
        ) &&
        booleans(value, "has_terms", "has_plan") &&
        ["prior_failure_code", "prior_failure_detail"].every(
          (key) => value[key] === undefined || typeof value[key] === "string",
        ) &&
        (value.prior_failure_reason === undefined ||
          (typeof value.prior_failure_reason === "string" &&
            failureReasons.has(value.prior_failure_reason)))
      );
    default:
      return false;
  }
}

/** Decode the RFQ envelope; malformed optional metadata is omitted independently. */
export function rfqError(error: unknown): RfqErrorDto | undefined {
  if (
    !(error instanceof HttpError) ||
    !object(error.body) ||
    typeof error.body.error !== "string"
  )
    return;

  const body = error.body;
  if (typeof body.error !== "string") return;

  return {
    error: body.error,
    code: typeof body.code === "string" ? body.code : undefined,
    reason: typeof body.reason === "string" ? body.reason : undefined,
    details: failureDetails(body.details) ? body.details : undefined,
  };
}
