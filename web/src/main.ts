import "./style.css";
import { Readability } from "@mozilla/readability";
import * as echarts from "echarts/core";
import { GraphChart } from "echarts/charts";
import { LegendComponent, TooltipComponent } from "echarts/components";
import { CanvasRenderer } from "echarts/renderers";
import { $createParagraphNode, $createTextNode, $getRoot, createEditor, type LexicalEditor } from "lexical";
import init, { accept_import, analyze_workspace, export_snapshot, graph_for, import_snapshot, revise_answer, seed_workspace } from "../pkg/wasm_api";
import type { Analysis, Graph, Workspace } from "./types";
import { answerFor, escapeHtml, nextAction, percent, selectedCount } from "./view";

echarts.use([GraphChart, LegendComponent, TooltipComponent, CanvasRenderer]);

const storageKey = "addendum-relay.workspace.v2";
let workspace: Workspace;
let analysis: Analysis;
let graph: Graph;
let chart: echarts.ECharts | null = null;
let editor: LexicalEditor | null = null;
let editingRequirement: string | null = null;

function persist(): void { localStorage.setItem(storageKey, export_snapshot(workspace)); }
function analyze(): void { analysis = analyze_workspace(workspace) as Analysis; graph = graph_for(workspace) as Graph; }

function shell(): string {
  const next = nextAction(analysis);
  const selected = analysis.actions.filter((action) => action.selected);
  return `<header class="topbar"><div><span class="eyebrow">LOCAL-FIRST BID REVIEW</span><h1>Addendum Relay <span aria-hidden="true">↝</span></h1></div><div class="top-actions"><button id="import-btn" class="quiet">Import addendum</button><input id="import-file" type="file" accept="text/html,.html,.htm" hidden><button id="snapshot-btn" class="quiet">Import snapshot</button><input id="snapshot-file" type="file" accept="application/json,.json" hidden><button id="reset-btn" class="quiet">Reset demo</button></div></header>
  <main id="workspace"><section class="hero"><div><p class="kicker">${escapeHtml(workspace.title)}</p><h2>${selectedCount(analysis)} answers need another look.</h2><p>Follow the calibrated detector-guided review route after a solicitation changes. Frozen requirements stay separate from live clarifications.</p></div><div class="receipt"><span>Route receipt</span><strong>${analysis.receipt}</strong><small>Closes ${escapeHtml(workspace.closes_at.slice(0, 10))}</small></div></section>
  <section class="metrics" aria-label="Review route summary"><article><span>Next review</span><strong>${next ?? "Abstain"}</strong><small>highest impact per minute</small></article><article><span>Route time</span><strong>${analysis.selected_minutes} min</strong><small>for ${selected.length} answer${selected.length === 1 ? "" : "s"}</small></article><article><span>Independent estimate</span><strong>${percent(analysis.independent_risk)}</strong><small>baseline before routing</small></article><article><span>Residual estimate</span><strong>${percent(analysis.calibrated_risk)}</strong><small>authored-population only</small></article></section>
  <section class="canvas-card"><div class="section-head"><div><span class="eyebrow">IMPACT CONSTELLATION</span><h3>What the addendum touched</h3></div><div class="legend"><span><i class="change-dot"></i> observed change</span><span><i class="requirement-dot"></i> requirement</span></div></div><div id="impact-chart" role="img" aria-label="Interactive graph connecting addendum changes to affected requirements"></div></section>
  <div class="work-grid"><section class="route-panel"><div class="section-head"><div><span class="eyebrow">REVIEW ROUTE</span><h3>Work the changed answers</h3></div></div><ol class="route-list">${analysis.actions.map((action) => { const requirement = workspace.requirements.find((item) => item.id === action.requirement_id)!; return `<li class="${action.selected ? "selected" : "held"}"><button class="route-item" data-requirement="${escapeHtml(action.requirement_id)}"><span class="route-index">${action.selected ? "→" : "·"}</span><span><strong>${escapeHtml(requirement.id)}</strong><em>${escapeHtml(requirement.text)}</em></span><span class="risk">${percent(action.marginal_risk)}<small>${action.minutes}m</small></span></button></li>`; }).join("")}</ol></section>
  <section class="editor-panel"><div class="section-head"><div><span class="eyebrow">ANSWER BLOCK</span><h3 id="editor-title">${next ? `Edit ${escapeHtml(next)}` : "No supported action"}</h3></div><span class="integration-pill">Meta Lexical</span></div><div id="editor" class="editor" contenteditable="true" role="textbox" aria-multiline="true" aria-labelledby="editor-title"></div><div class="editor-actions"><span id="save-status" role="status">Changes stay on this device.</span><button id="save-answer" class="primary" ${next ? "" : "disabled"}>Accept revision</button></div></section></div>
  <section class="source-strip"><div><span class="eyebrow">ACCEPTED CHANGES</span><h3>${workspace.changes.length} observed statements</h3></div>${workspace.changes.map((change) => `<article><span>${escapeHtml(change.source)}</span><p>${escapeHtml(change.text)}</p></article>`).join("")}</section>
  <aside class="limits">${analysis.notices.map((notice) => `<p>${escapeHtml(notice)}</p>`).join("")}</aside></main><footer>MIT · Rust owns routing, state, evidence, and receipts · no data leaves this browser</footer>`;
}

function mountEditor(requirementId: string | null): void {
  const root = document.querySelector<HTMLElement>("#editor");
  if (!root) return;
  editingRequirement = requirementId;
  editor = createEditor({ namespace: `answer-${requirementId ?? "none"}`, onError: (error) => { throw error; } });
  editor.setRootElement(root);
  editor.update(() => { const lexicalRoot = $getRoot(); lexicalRoot.clear(); const paragraph = $createParagraphNode(); paragraph.append($createTextNode(requirementId ? answerFor(workspace, requirementId) : "")); lexicalRoot.append(paragraph); });
}

function renderChart(): void {
  const root = document.querySelector<HTMLElement>("#impact-chart"); if (!root) return;
  chart?.dispose(); chart = echarts.init(root, undefined, { renderer: "canvas" });
  chart.setOption({ tooltip: { formatter: (params: unknown) => { const value = params as { data?: { name?: string; value?: number } }; return value.data?.name ?? (typeof value.data?.value === "number" ? `Link strength ${percent(value.data.value)}` : "Impact link"); } }, legend: [{ data: ["Changes", "Requirements"], textStyle: { color: "#a8b5a9" } }], series: [{ type: "graph", layout: "force", roam: true, draggable: true, categories: [{ name: "Changes", itemStyle: { color: "#f4b860" } }, { name: "Requirements", itemStyle: { color: "#80d6b2" } }], data: graph.nodes.map((node) => ({ ...node, symbolSize: node.category === 0 ? 48 : 60, label: { show: true, color: "#f6f2e8", fontWeight: 700 } })), links: graph.links.map((link) => ({ ...link, lineStyle: { width: 1 + link.value * 8, color: "#8fb4a1", opacity: 0.72, curveness: 0.12 } })), force: { repulsion: 240, edgeLength: [90, 180], gravity: 0.08 }, emphasis: { focus: "adjacency" } }] });
}

function render(): void {
  document.querySelector<HTMLElement>("#app")!.innerHTML = shell(); renderChart(); mountEditor(nextAction(analysis));
  document.querySelectorAll<HTMLButtonElement>(".route-item").forEach((button) => { button.addEventListener("click", () => { const id = button.dataset.requirement ?? null; document.querySelector("#editor-title")!.textContent = id ? `Edit ${id}` : "Answer block"; mountEditor(id); document.querySelector("#editor")?.scrollIntoView({ behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth", block: "center" }); }); });
  document.querySelector("#save-answer")?.addEventListener("click", saveAnswer);
  document.querySelector("#reset-btn")?.addEventListener("click", () => { workspace = seed_workspace() as Workspace; analyze(); persist(); render(); });
  document.querySelector("#import-btn")?.addEventListener("click", () => document.querySelector<HTMLInputElement>("#import-file")?.click());
  document.querySelector("#snapshot-btn")?.addEventListener("click", () => document.querySelector<HTMLInputElement>("#snapshot-file")?.click());
  document.querySelector<HTMLInputElement>("#import-file")?.addEventListener("change", (event) => { void importHtml(event); });
  document.querySelector<HTMLInputElement>("#snapshot-file")?.addEventListener("change", (event) => { void importJson(event); });
  addEventListener("resize", () => { chart?.resize(); }, { once: true });
}

function editorText(): string { return document.querySelector<HTMLElement>("#editor")?.textContent ?? ""; }
function saveAnswer(): void { if (!editingRequirement) return; const answer = workspace.answers.find((item) => item.requirement_id === editingRequirement); if (!answer) return; try { workspace = revise_answer(workspace, answer.id, editorText()) as Workspace; analyze(); persist(); render(); } catch (error) { document.querySelector("#save-status")!.textContent = `Revision rejected: ${String(error)}`; } }

async function importHtml(event: Event): Promise<void> { const file = (event.currentTarget as HTMLInputElement).files?.[0]; if (!file) return; try { if (file.size > 1_000_000) throw new Error("File exceeds 1 MB boundary"); const html = await file.text(); const documentCopy = new DOMParser().parseFromString(html, "text/html"); const article = new Readability(documentCopy).parse(); if (!article?.textContent) throw new Error("Readability found no substantive article text"); const next = accept_import(workspace, article.textContent, file.name, new Date().toISOString()) as Workspace; workspace = next; analyze(); persist(); render(); } catch (error) { alert(`Import rejected; accepted state was preserved. ${String(error)}`); } }
async function importJson(event: Event): Promise<void> { const file = (event.currentTarget as HTMLInputElement).files?.[0]; if (!file) return; try { if (file.size > 1_000_000) throw new Error("File exceeds 1 MB boundary"); const next = import_snapshot(await file.text()) as Workspace; workspace = next; analyze(); persist(); render(); } catch (error) { alert(`Snapshot rejected; accepted state was preserved. ${String(error)}`); } }

async function boot(): Promise<void> { try { await init(); const saved = localStorage.getItem(storageKey); workspace = saved ? import_snapshot(saved) as Workspace : seed_workspace() as Workspace; analyze(); persist(); render(); } catch (error) { document.querySelector<HTMLElement>("#app")!.innerHTML = `<main class="fatal"><h1>Rust engine unavailable</h1><p>No TypeScript semantic fallback was activated.</p><pre>${escapeHtml(String(error))}</pre></main>`; } }

void boot();
