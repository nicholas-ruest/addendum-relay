import { describe, expect, it } from "vitest";
import { escapeHtml, nextAction, percent, selectedCount } from "./view";
import type { Analysis } from "./types";

const analysis: Analysis = { impacts: [], actions: [{ requirement_id: "R1", minutes: 5, marginal_risk: 0.4, selected: true }, { requirement_id: "R2", minutes: 9, marginal_risk: 0.1, selected: false }], independent_risk: 0.5, calibrated_risk: 0.08, selected_minutes: 5, receipt: "abc", notices: [] };

describe("presentation-only helpers", () => {
  it("formats Rust-owned values", () => { expect(percent(0.125)).toBe("12.5%"); expect(selectedCount(analysis)).toBe(1); expect(nextAction(analysis)).toBe("R1"); });
  it("escapes imported labels", () => { expect(escapeHtml('<img src=x onerror="bad">')).not.toContain("<img"); });
});
