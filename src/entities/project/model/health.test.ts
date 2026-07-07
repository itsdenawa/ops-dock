import { describe, expect, it } from "vitest";
import { aggregateProjectStatus, summaryForProjectStatus } from "./health";
import type { HealthProbeResult } from "./types";

function probe(
  name: string,
  status: string,
  checked = true,
  message = `${name} ${status}`,
): HealthProbeResult {
  return {
    checked,
    message,
    name,
    status,
  };
}

describe("aggregateProjectStatus", () => {
  it("prioritizes SSH and HTTP failures over warning probes", () => {
    expect(
      aggregateProjectStatus(
        probe("http", "ok"),
        probe("ssh", "down"),
        probe("ssl", "warning"),
        probe("payment", "warning"),
      ),
    ).toBe("ssh_unreachable");

    expect(
      aggregateProjectStatus(
        probe("http", "down"),
        probe("ssh", "ok"),
        probe("ssl", "warning"),
        probe("payment", "warning"),
      ),
    ).toBe("down");
  });

  it("prefers payment warnings before SSL warnings", () => {
    const status = aggregateProjectStatus(
      probe("http", "ok"),
      probe("ssh", "ok"),
      probe("ssl", "warning", true, "SSL expires soon"),
      probe("payment", "warning", true, "Hosting payment is due"),
    );

    expect(status).toBe("payment_due");
    expect(
      summaryForProjectStatus(
        status,
        probe("http", "ok"),
        probe("ssh", "ok"),
        probe("ssl", "warning", true, "SSL expires soon"),
        probe("payment", "warning", true, "Hosting payment is due"),
      ),
    ).toBe("Hosting payment is due");
  });

  it("returns ok only when at least one actionable probe passed", () => {
    expect(
      aggregateProjectStatus(
        probe("http", "skipped", false),
        probe("ssh", "skipped", false),
        probe("ssl", "skipped", false),
        probe("payment", "skipped", false),
      ),
    ).toBe("unknown");

    expect(
      aggregateProjectStatus(
        probe("http", "ok"),
        probe("ssh", "skipped", false),
        probe("ssl", "skipped", false),
        probe("payment", "skipped", false),
      ),
    ).toBe("ok");
  });
});
