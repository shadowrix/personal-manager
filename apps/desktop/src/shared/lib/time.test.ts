import { describe, expect, it } from "vitest";
import { durationFromParts, formatHm, formatHms, shiftIsoDate } from "./time";

describe("time helpers", () => {
  it("formats elapsed time with tabular HMS", () => {
    expect(formatHms(0)).toBe("00:00:00");
    expect(formatHms(3_661_000)).toBe("01:01:01");
  });

  it("formats compact planned durations", () => {
    expect(formatHm(15 * 60_000)).toBe("15m");
    expect(formatHm(90 * 60_000)).toBe("1h 30m");
  });

  it("converts hour and minute parts", () => {
    expect(durationFromParts(1, 30)).toBe(90 * 60_000);
  });

  it("shifts local ISO dates", () => {
    expect(shiftIsoDate("2026-12-28", 1)).toBe("2026-12-29");
    expect(shiftIsoDate("2026-12-28", -1)).toBe("2026-12-27");
  });
});
