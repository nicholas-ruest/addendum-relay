import type { Analysis, Workspace } from "./types";

export function percent(value: number): string { return `${(value * 100).toFixed(1)}%`; }
export function selectedCount(analysis: Analysis): number { return analysis.actions.filter((item) => item.selected).length; }
export function nextAction(analysis: Analysis): string | null { return analysis.actions.find((item) => item.selected)?.requirement_id ?? null; }
export function answerFor(workspace: Workspace, requirementId: string): string { return workspace.answers.find((item) => item.requirement_id === requirementId)?.text ?? ""; }
export function escapeHtml(value: string): string { return value.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;").replaceAll("'", "&#039;"); }
