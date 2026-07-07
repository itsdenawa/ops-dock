import { describe, expect, it } from "vitest";
import { formatDate } from "./date";

describe("formatDate", () => {
  it("formats ISO dates", () => {
    expect(formatDate("2026-06-06T18:20:00Z")).toContain("Jun");
  });

  it("accepts unix timestamps from SFTP metadata", () => {
    expect(formatDate("1780770000")).toContain("Jun");
  });

  it("does not throw on malformed dates", () => {
    expect(formatDate("not-a-date")).toBe("not-a-date");
  });
});
