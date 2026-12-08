import React, { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  AlertTriangle,
  ArrowUpRight,
  Atom,
  BookOpen,
  Check,
  Copy,
  Download,
  FileText,
  FolderGit2,
  History,
  Info,
  Layers,
  Loader2,
  Plus,
  Settings,
  ShieldCheck,
  Sparkles,
  Star,
  Table2,
  Trash2,
  Wand2,
  X,
} from "lucide-react";
import { AiSettingsModal } from "./components/AiSettingsModal";
import type { FusionResult, ProductIdea, SavedFusion, SavedRepo } from "./types";

type DockView = "canvas" | "summary" | "matrix" | "licenses" | "prd" | "library" | "history" | "about";

const NODE_THEMES = [
  { border: "#38bdf8", text: "text-sky-400", bg: "bg-sky-500/15", port: "bg-sky-400" },
  { border: "#a78bfa", text: "text-violet-400", bg: "bg-violet-500/15", port: "bg-violet-400" },
  { border: "#34d399", text: "text-emerald-400", bg: "bg-emerald-500/15", port: "bg-emerald-400" },
  { border: "#fbbf24", text: "text-amber-400", bg: "bg-amber-500/15", port: "bg-amber-400" },
];

const PRESETS = [
  {
    label: "Yerel AI Masaustu",
    collection: "AI Masaustu",
    urls: [
      "https://github.com/tauri-apps/tauri",
      "https://github.com/ollama/ollama",
      "https://github.com/sqlite/sqlite",
    ],
  },
  {
    label: "Dev Otomasyon",
    collection: "DevTools",
    urls: [
      "https://github.com/n8n-io/n8n",
      "https://github.com/BurntSushi/ripgrep",
      "https://github.com/ratatui/ratatui",
    ],
  },
  {
    label: "Bilgi Motoru",
    collection: "Knowledge",
    urls: [
      "https://github.com/logseq/logseq",
      "https://github.com/meilisearch/meilisearch",
      "https://github.com/excalidraw/excalidraw",
    ],
  },
];

function extractShortName(raw: string): string | null {
  const t = raw.trim().replace(/\/+$/, "").replace(/\.git$/, "");
  if (!t) return null;
  const m = t.match(/github\.com\/([^/]+\/[^/]+)/i);
  if (m) return m[1];
  if (!t.includes("://") && t.split("/").length === 2) return t;
  return null;
}

export default function App() {
  const [view, setView] = useState<DockView>("canvas");
  const [showSettings, setShowSettings] = useState(false);
  const [toast, setToast] = useState<{ msg: string; kind: "ok" | "err" } | null>(null);

  // Canvas nodes state
  const [urls, setUrls] = useState<string[]>(["", "", ""]);
  const [collection, setCollection] = useState("Genel");
  const [loading, setLoading] = useState(false);
  const [fusion, setFusion] = useState<FusionResult | null>(null);

  // PRD state
  const [prdLoading, setPrdLoading] = useState(false);
  const [prdMarkdown, setPrdMarkdown] = useState("");
  const [prdIdeaName, setPrdIdeaName] = useState("");
  const [copied, setCopied] = useState(false);

  // Library & History
  const [savedRepos, setSavedRepos] = useState<SavedRepo[]>([]);
  const [savedFusions, setSavedFusions] = useState<SavedFusion[]>([]);

  const notify = (msg: string, kind: "ok" | "err" = "ok") => {
    setToast({ msg, kind });
    setTimeout(() => setToast(null), 4000);
  };

  const refreshLibrary = async () => {
    try {
      const repos = await invoke<SavedRepo[]>("list_saved_repos");
      setSavedRepos(repos);
      const fusions = await invoke<SavedFusion[]>("list_saved_fusions");
      setSavedFusions(fusions);
    } catch {}
  };

  useEffect(() => {
    refreshLibrary();
  }, []);

  const handleAnalyze = async () => {
    const valid = urls.map((u) => u.trim()).filter(Boolean);
    if (valid.length === 0) {
      notify("En az bir GitHub repo dugumu doldurun.", "err");
      return;
    }
    setLoading(true);
    setPrdMarkdown("");
    try {
      const res = await invoke<FusionResult>("analyze_and_fuse", {
        urls: valid,
        collection: collection.trim() || "Genel",
      });
      setFusion(res);
      setView("canvas");
      notify(`${res.repos.length} repo sentezlendi, ${res.ideas.length} urun fikri dugumu olusturuldu!`, "ok");
      refreshLibrary();
    } catch (e) {
      notify(String(e), "err");
    } finally {
      setLoading(false);
    }
  };

  const handleGeneratePrd = async (idea: ProductIdea) => {
    if (!fusion) return;
    setPrdLoading(true);
    setPrdIdeaName(idea.name);
    setView("prd");
    try {
      const md = await invoke<string>("generate_prd", {
        idea,
        repos: fusion.repos,
        licenseWarnings: fusion.license_warnings,
      });
      setPrdMarkdown(md);
      notify(`"${idea.name}" icin Markdown PRD hazir.`, "ok");
      refreshLibrary();
    } catch (e) {
      notify(String(e), "err");
    } finally {
      setPrdLoading(false);
    }
  };

  const handleCopyPrd = async () => {
    if (!prdMarkdown) return;
    await navigator.clipboard.writeText(prdMarkdown);
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  };

  const handleDownloadPrd = () => {
    if (!prdMarkdown) return;
    const blob = new Blob([prdMarkdown], { type: "text/markdown;charset=utf-8" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    const slug = (prdIdeaName || "repofusion-prd")
      .toLowerCase()
      .replace(/[^a-z0-9]+/g, "-")
      .replace(/^-|-$/g, "");
    a.download = `${slug || "prd"}.md`;
    a.click();
    URL.revokeObjectURL(url);
  };

  const addRepoToCanvas = (repoUrl: string) => {
    setUrls((prev) => {
      if (prev.includes(repoUrl)) return prev;
      const idx = prev.findIndex((x) => !x.trim());
      if (idx !== -1) {
        const copy = [...prev];
        copy[idx] = repoUrl;
        return copy;
      }
      return [...prev, repoUrl];
    });
    setView("canvas");
    notify("Repo dugumu tuvale eklendi.", "ok");
  };

  const filledCount = urls.filter((u) => Boolean(extractShortName(u))).length;
  const highLicWarn = fusion?.license_warnings.some((w) => w.severity === "high");

  return (
    <div className="spatial-canvas relative flex h-screen w-screen flex-col overflow-hidden text-slate-100">
      {/* Top Minimal HUD Header */}
      <header className="z-20 flex items-center justify-between border-b border-slate-800/70 bg-slate-950/70 px-5 py-3 backdrop-blur-md">
        <div className="flex items-center gap-3">
          <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-gradient-to-br from-sky-500 via-indigo-500 to-violet-600 shadow-lg shadow-sky-500/20">
            <Atom className="h-4 w-4 text-white" />
          </div>
          <div>
            <div className="flex items-center gap-2">
              <span className="text-sm font-extrabold tracking-tight text-white">RepoFusion</span>
              <span className="rounded bg-slate-800 px-1.5 py-0.5 font-mono text-[10px] text-sky-300">
                NODE CANVAS
              </span>
            </div>
          </div>
        </div>

        {/* Quick Presets in HUD */}
        <div className="hidden items-center gap-1.5 md:flex">
          <span className="mr-1 text-[11px] text-slate-500">Hazir Sablon:</span>
          {PRESETS.map((p) => (
            <button
              key={p.label}
              onClick={() => {
                setUrls(p.urls);
                setCollection(p.collection);
                setView("canvas");
              }}
              className="rounded-lg border border-slate-800 bg-slate-900/80 px-2.5 py-1 text-[11px] font-medium text-slate-300 transition hover:border-sky-500/50 hover:text-sky-200"
            >
              {p.label}
            </button>
          ))}
        </div>

        {/* Right HUD Actions */}
        <div className="flex items-center gap-2">
          <button
            onClick={() => setShowSettings(true)}
            className="flex items-center gap-1.5 rounded-lg border border-slate-700/80 bg-slate-900/90 px-3 py-1.5 text-xs font-semibold text-slate-200 hover:border-sky-500/50 hover:text-white"
          >
            <Settings className="h-3.5 w-3.5 text-sky-400" />
            AI Ayarlari
          </button>
          <button
            onClick={() => setView(view === "about" ? "canvas" : "about")}
            className="rounded-lg border border-slate-800 bg-slate-900/80 p-1.5 text-slate-400 hover:border-slate-700 hover:text-white"
            title="Hakkinda"
          >
            <Info className="h-4 w-4" />
          </button>
        </div>
      </header>

      {/* Main Spatial Canvas Area */}
      <main className="relative flex-1 overflow-auto pb-24">
        <div className="relative mx-auto flex min-h-full max-w-[1380px] items-center justify-between gap-4 px-6 py-8">
          {/* Background SVG Bezier Cables */}
          <svg
            viewBox="0 0 1200 540"
            preserveAspectRatio="none"
            className="pointer-events-none absolute inset-0 h-full w-full"
          >
            {/* Left -> Center Cables (3 slots) */}
            {[110, 270, 430].map((y, idx) => {
              const active = Boolean(extractShortName(urls[idx] ?? ""));
              const color = NODE_THEMES[idx % NODE_THEMES.length].border;
              return (
                <path
                  key={`in-${idx}`}
                  d={`M 330 ${y} C 425 ${y}, 425 270, 485 270`}
                  fill="none"
                  stroke={active ? color : "rgba(71, 85, 105, 0.32)"}
                  strokeWidth={active ? "2.5" : "1.5"}
                  className={loading && active ? "cable-fast" : active ? "cable-active" : ""}
                />
              );
            })}

            {/* Center -> Right Cables (3 output ideas) */}
            {[110, 270, 430].map((y, idx) => {
              const hasIdea = Boolean(fusion && fusion.ideas[idx]);
              return (
                <path
                  key={`out-${idx}`}
                  d={`M 715 270 C 775 270, 775 ${y}, 870 ${y}`}
                  fill="none"
                  stroke={hasIdea ? "#38bdf8" : "rgba(71, 85, 105, 0.28)"}
                  strokeWidth={hasIdea ? "2.5" : "1.5"}
                  className={loading ? "cable-fast" : hasIdea ? "cable-active" : ""}
                />
              );
            })}
          </svg>

          {/* LEFT COLUMN: REPO INPUT NODES */}
          <div className="z-10 flex w-[320px] shrink-0 flex-col gap-4">
            <div className="flex items-center justify-between px-1">
              <span className="text-[11px] font-bold uppercase tracking-wider text-slate-400">
                Kaynak Repo Dugumleri
              </span>
              <button
                onClick={() => setUrls([...urls, ""])}
                className="flex items-center gap-1 rounded-md border border-slate-700/80 bg-slate-900 px-2 py-0.5 text-[11px] text-slate-300 hover:border-sky-500/50 hover:text-white"
              >
                <Plus className="h-3 w-3" /> Dugum
              </button>
            </div>

            {urls.map((u, idx) => {
              const theme = NODE_THEMES[idx % NODE_THEMES.length];
              const short = extractShortName(u);
              const snap = fusion?.repos.find(
                (r) => short && r.full_name.toLowerCase() === short.toLowerCase()
              );
              return (
                <div
                  key={idx}
                  className="node-card relative rounded-2xl p-3.5"
                  style={{ borderLeftWidth: "3px", borderLeftColor: theme.border }}
                >
                  {/* Output Port Dot on Right Edge */}
                  <span
                    className={`absolute -right-2 top-1/2 h-3.5 w-3.5 -translate-y-1/2 rounded-full border-2 border-slate-950 ${
                      short ? theme.port : "bg-slate-700"
                    }`}
                  />

                  <div className="mb-2 flex items-center justify-between">
                    <span className={`font-mono text-[10px] font-bold uppercase ${theme.text}`}>
                      REPO NODE #{idx + 1}
                    </span>
                    <div className="flex items-center gap-1.5">
                      {snap && (
                        <span className="rounded bg-slate-800 px-1.5 py-0.5 text-[10px] text-slate-300">
                          {snap.license}
                        </span>
                      )}
                      {urls.length > 1 && (
                        <button
                          onClick={() => setUrls(urls.filter((_, i) => i !== idx))}
                          className="text-slate-500 hover:text-rose-400"
                        >
                          <Trash2 className="h-3.5 w-3.5" />
                        </button>
                      )}
                    </div>
                  </div>

                  <input
                    type="text"
                    value={u}
                    onChange={(e) => {
                      const copy = [...urls];
                      copy[idx] = e.target.value;
                      setUrls(copy);
                    }}
                    placeholder="github.com/owner/repo"
                    className="w-full rounded-lg border border-slate-800 bg-slate-950/90 px-2.5 py-2 text-xs text-slate-100 placeholder-slate-500 outline-none focus:border-sky-500"
                  />

                  <div className="mt-2 flex items-center justify-between text-[11px] text-slate-400">
                    <span className="truncate font-mono text-[10px]">
                      {short ?? "URL bekleniyor..."}
                    </span>
                    {snap && (
                      <span className="flex shrink-0 items-center gap-1 text-amber-300">
                        <Star className="h-3 w-3" /> {snap.stars.toLocaleString()}
                      </span>
                    )}
                  </div>
                </div>
              );
            })}
          </div>

          {/* CENTER COLUMN: FUSION ENGINE HUB */}
          <div className="z-10 flex w-[270px] shrink-0 flex-col items-center">
            <div className="hub-card relative w-full rounded-3xl p-5 text-center">
              {/* Left Input Port & Right Output Port */}
              <span className="absolute -left-2 top-1/2 h-4 w-4 -translate-y-1/2 rounded-full border-2 border-slate-950 bg-sky-400" />
              <span className="absolute -right-2 top-1/2 h-4 w-4 -translate-y-1/2 rounded-full border-2 border-slate-950 bg-violet-400" />

              <div className="mx-auto mb-3 flex h-12 w-12 items-center justify-center rounded-2xl bg-gradient-to-br from-sky-500 via-indigo-500 to-violet-600 shadow-lg shadow-sky-500/30">
                {loading ? (
                  <Loader2 className="h-6 w-6 animate-spin text-white" />
                ) : (
                  <Sparkles className="h-6 w-6 text-white" />
                )}
              </div>

              <div className="font-mono text-[10px] font-bold uppercase tracking-widest text-sky-400">
                FUSION ENGINE
              </div>
              <div className="mt-1 text-lg font-extrabold text-white">
                {loading ? "Sentezleniyor..." : `${filledCount} Repo Bagli`}
              </div>

              <div className="mt-3">
                <input
                  type="text"
                  value={collection}
                  onChange={(e) => setCollection(e.target.value)}
                  placeholder="Koleksiyon adi"
                  className="w-full rounded-lg border border-slate-700/80 bg-slate-950/70 px-3 py-1.5 text-center text-xs text-slate-200 outline-none focus:border-sky-500"
                />
              </div>

              {fusion && (
                <div className="mt-3 flex flex-wrap justify-center gap-1.5 text-[10px]">
                  <button
                    onClick={() => setView("licenses")}
                    className={`rounded-full px-2.5 py-0.5 font-semibold ${
                      highLicWarn
                        ? "bg-rose-500/20 text-rose-300 border border-rose-500/40"
                        : "bg-emerald-500/15 text-emerald-300 border border-emerald-500/30"
                    }`}
                  >
                    {highLicWarn ? "Lisans Uyarisi!" : "Lisans: Uyumlu"}
                  </button>
                  <button
                    onClick={() => setView("matrix")}
                    className="rounded-full border border-slate-700 bg-slate-800/90 px-2.5 py-0.5 text-slate-300 hover:text-white"
                  >
                    {fusion.feature_matrix.length} Ozellik
                  </button>
                </div>
              )}

              <button
                onClick={handleAnalyze}
                disabled={loading}
                className="mt-4 flex w-full items-center justify-center gap-2 rounded-xl bg-gradient-to-r from-sky-500 to-indigo-500 px-4 py-2.5 text-xs font-extrabold text-white shadow-lg shadow-sky-500/25 transition hover:brightness-110 disabled:opacity-50"
              >
                <Wand2 className="h-4 w-4" />
                {loading ? "Calisiyor..." : "Sentez Calistir"}
              </button>
            </div>
          </div>

          {/* RIGHT COLUMN: PRODUCT IDEA OUTPUT NODES */}
          <div className="z-10 flex w-[340px] shrink-0 flex-col gap-4">
            <div className="flex items-center justify-between px-1">
              <span className="text-[11px] font-bold uppercase tracking-wider text-slate-400">
                Urun Fikri Dugumleri (3)
              </span>
              {fusion && (
                <button
                  onClick={() => setView("summary")}
                  className="text-[11px] font-medium text-sky-400 hover:underline"
                >
                  Kanitli Ozeti Ac →
                </button>
              )}
            </div>

            {fusion ? (
              fusion.ideas.map((idea, idx) => (
                <div
                  key={idea.id}
                  className="node-card relative rounded-2xl p-4"
                  style={{ borderRightWidth: "3px", borderRightColor: NODE_THEMES[idx % 3].border }}
                >
                  {/* Input Port Dot on Left Edge */}
                  <span className="absolute -left-2 top-1/2 h-3.5 w-3.5 -translate-y-1/2 rounded-full border-2 border-slate-950 bg-sky-400" />

                  <div className="flex items-start justify-between gap-2">
                    <div className="font-mono text-[10px] font-bold text-amber-300">
                      CIKTI #{idx + 1} · {idea.potential.toUpperCase()}
                    </div>
                    <span className="rounded bg-slate-800 px-1.5 py-0.5 text-[10px] text-slate-400">
                      {idea.difficulty}
                    </span>
                  </div>
                  <div className="mt-1 text-sm font-extrabold text-white">{idea.name}</div>
                  <div className="mt-0.5 text-xs font-medium text-sky-300">{idea.tagline}</div>
                  <p className="mt-1.5 line-clamp-2 text-[11px] leading-relaxed text-slate-400">
                    {idea.value_proposition}
                  </p>
                  <div className="mt-3 flex items-center justify-between border-t border-slate-800/80 pt-2.5">
                    <span className="truncate text-[10px] text-slate-500">
                      {idea.target_audience}
                    </span>
                    <button
                      onClick={() => handleGeneratePrd(idea)}
                      disabled={prdLoading}
                      className="flex shrink-0 items-center gap-1 rounded-lg bg-sky-600 px-2.5 py-1 text-[11px] font-bold text-white hover:bg-sky-500"
                    >
                      <FileText className="h-3 w-3" /> PRD Uret
                    </button>
                  </div>
                </div>
              ))
            ) : (
              [0, 1, 2].map((i) => (
                <div
                  key={i}
                  className="relative rounded-2xl border border-dashed border-slate-800 bg-slate-900/35 p-4 text-slate-500"
                >
                  <span className="absolute -left-2 top-1/2 h-3 w-3 -translate-y-1/2 rounded-full border-2 border-slate-950 bg-slate-700" />
                  <div className="font-mono text-[10px]">CIKTI DUGUMU #{i + 1}</div>
                  <div className="mt-1 text-xs font-medium text-slate-400">
                    Sentez bekleniyor...
                  </div>
                  <div className="mt-1 text-[11px] text-slate-600">
                    Sol dugumlere repo girip "Sentez Calistir"a tiklayin.
                  </div>
                </div>
              ))
            )}
          </div>
        </div>

        {/* OVERLAY WORKSPACE PANELS (Summary, Matrix, Licenses, PRD, Library, History, About) */}
        {view !== "canvas" && (
          <div className="fixed inset-x-0 bottom-20 top-14 z-30 flex items-center justify-center bg-black/55 p-5 backdrop-blur-sm">
            <div className="overlay-panel flex max-h-full w-full max-w-5xl flex-col overflow-hidden rounded-2xl">
              <div className="flex items-center justify-between border-b border-slate-800 px-5 py-3.5">
                <span className="text-sm font-bold text-white">
                  {view === "summary" && "Kanitli Repo Ozeti"}
                  {view === "matrix" && "Ozellik Matrisi & Benzerlik Analizi"}
                  {view === "licenses" && "Deterministik Lisans Uyarilari"}
                  {view === "prd" && `Markdown PRD${prdIdeaName ? `: ${prdIdeaName}` : ""}`}
                  {view === "library" && `Repo Kutuphanesi (${savedRepos.length})`}
                  {view === "history" && `Gecmis Fuzyonlar & PRD'ler (${savedFusions.length})`}
                  {view === "about" && "RepoFusion Hakkinda"}
                </span>
                <button
                  onClick={() => setView("canvas")}
                  className="flex items-center gap-1 rounded-lg border border-slate-700 bg-slate-800 px-2.5 py-1 text-xs text-slate-200 hover:bg-slate-700"
                >
                  <X className="h-3.5 w-3.5" /> Tuvale Don
                </button>
              </div>

              <div className="flex-1 overflow-y-auto p-5">
                {view === "summary" && (
                  fusion ? (
                    <div className="space-y-4">
                      {fusion.repo_analyses.map((ra, idx) => {
                        const snap =
                          fusion.repos.find((r) => r.full_name === ra.full_name) ?? fusion.repos[idx];
                        return (
                          <div key={ra.full_name} className="rounded-xl border border-slate-800 bg-slate-950/70 p-4 space-y-3">
                            <div className="flex flex-wrap items-center justify-between gap-2">
                              <span className="flex items-center gap-2 font-bold text-white">
                                <FolderGit2 className="h-4 w-4 text-sky-400" />
                                {ra.full_name}
                              </span>
                              {snap && (
                                <span className="text-xs text-slate-400">
                                  {snap.language} · ★ {snap.stars.toLocaleString()} · {snap.license}
                                </span>
                              )}
                            </div>
                            <p className="text-xs text-slate-300">{ra.summary}</p>
                            <div className="text-xs text-slate-400">
                              <strong className="text-sky-300">Mimari:</strong> {ra.architecture}
                            </div>
                            <div className="grid gap-2 sm:grid-cols-2">
                              {ra.evidenced_features.map((ef, i) => (
                                <div key={i} className="rounded-lg border border-slate-800 bg-slate-900/70 p-2.5 text-xs">
                                  <div className="font-semibold text-white">{ef.feature}</div>
                                  <div className="mt-0.5 font-mono text-[11px] text-sky-400">{ef.evidence_path}</div>
                                  <div className="mt-0.5 text-[11px] text-slate-400">{ef.note}</div>
                                </div>
                              ))}
                            </div>
                          </div>
                        );
                      })}
                    </div>
                  ) : (
                    <div className="py-12 text-center text-xs text-slate-400">Once tuvalde bir sentez calistirin.</div>
                  )
                )}

                {view === "matrix" && (
                  fusion ? (
                    <div className="space-y-4">
                      <div className="rounded-xl border border-slate-800 bg-slate-950/70 p-4 text-xs text-slate-200">
                        <strong className="text-sky-300">Benzerlik Analizi:</strong> {fusion.similarity_notes}
                      </div>
                      <div className="overflow-x-auto rounded-xl border border-slate-800">
                        <table className="w-full text-left text-xs">
                          <thead className="bg-slate-950 text-slate-400">
                            <tr>
                              <th className="px-4 py-3">Yetenek</th>
                              {fusion.repos.map((r) => (
                                <th key={r.full_name} className="px-4 py-3 text-slate-200">{r.full_name}</th>
                              ))}
                            </tr>
                          </thead>
                          <tbody className="divide-y divide-slate-800">
                            {fusion.feature_matrix.map((row, i) => (
                              <tr key={i} className="hover:bg-slate-800/30">
                                <td className="px-4 py-2.5 font-semibold text-white">{row.capability}</td>
                                {row.coverage.map((c, j) => (
                                  <td key={j} className="px-4 py-2.5 text-slate-300">{c}</td>
                                ))}
                              </tr>
                            ))}
                          </tbody>
                        </table>
                      </div>
                    </div>
                  ) : (
                    <div className="py-12 text-center text-xs text-slate-400">Once tuvalde bir sentez calistirin.</div>
                  )
                )}

                {view === "licenses" && (
                  fusion ? (
                    <div className="space-y-3">
                      {fusion.license_warnings.map((w, idx) => (
                        <div
                          key={idx}
                          className={`rounded-xl border p-4 text-xs ${
                            w.severity === "high"
                              ? "border-rose-500/40 bg-rose-950/40 text-rose-200"
                              : w.severity === "medium"
                              ? "border-amber-500/40 bg-amber-950/40 text-amber-200"
                              : "border-emerald-500/40 bg-emerald-950/40 text-emerald-200"
                          }`}
                        >
                          <div className="flex items-center gap-2 font-bold">
                            {w.severity === "info" ? <ShieldCheck className="h-4 w-4" /> : <AlertTriangle className="h-4 w-4" />}
                            {w.title}
                          </div>
                          <p className="mt-1 opacity-90">{w.detail}</p>
                        </div>
                      ))}
                    </div>
                  ) : (
                    <div className="py-12 text-center text-xs text-slate-400">Once tuvalde bir sentez calistirin.</div>
                  )
                )}

                {view === "prd" && (
                  prdLoading ? (
                    <div className="flex flex-col items-center justify-center gap-3 py-14 text-sm text-slate-300">
                      <Loader2 className="h-6 w-6 animate-spin text-sky-400" />
                      Markdown PRD ve gorev listesi hazirlaniyor...
                    </div>
                  ) : prdMarkdown ? (
                    <div className="space-y-3">
                      <div className="flex justify-end gap-2">
                        <button
                          onClick={handleCopyPrd}
                          className="flex items-center gap-1.5 rounded-lg border border-slate-700 bg-slate-800 px-3 py-1.5 text-xs text-slate-200 hover:bg-slate-700"
                        >
                          {copied ? <Check className="h-3.5 w-3.5 text-emerald-400" /> : <Copy className="h-3.5 w-3.5" />}
                          {copied ? "Kopyalandi" : "Kopyala"}
                        </button>
                        <button
                          onClick={handleDownloadPrd}
                          className="flex items-center gap-1.5 rounded-lg bg-sky-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-sky-500"
                        >
                          <Download className="h-3.5 w-3.5" /> .md Indir
                        </button>
                      </div>
                      <pre className="whitespace-pre-wrap rounded-xl border border-slate-800 bg-slate-950 p-5 font-mono text-xs leading-relaxed text-slate-200">
                        {prdMarkdown}
                      </pre>
                    </div>
                  ) : (
                    <div className="py-12 text-center text-xs text-slate-400">
                      Tuvaldeki bir urun fikri dugumunden "PRD Uret" dugmesine tiklayin.
                    </div>
                  )
                )}

                {view === "library" && (
                  <div className="grid gap-3 sm:grid-cols-2">
                    {savedRepos.map((r) => (
                      <div key={r.full_name} className="rounded-xl border border-slate-800 bg-slate-950/70 p-4">
                        <div className="flex items-center justify-between">
                          <span className="font-bold text-white">{r.full_name}</span>
                          <span className="rounded bg-slate-800 px-2 py-0.5 text-[10px] text-sky-300">{r.collection}</span>
                        </div>
                        <p className="mt-1 line-clamp-2 text-xs text-slate-400">{r.description}</p>
                        <div className="mt-3 flex items-center justify-between border-t border-slate-800 pt-2">
                          <button
                            onClick={() => addRepoToCanvas(r.url)}
                            className="text-xs font-semibold text-sky-400 hover:text-sky-300"
                          >
                            + Tuvale Ekle
                          </button>
                          <button
                            onClick={async () => {
                              await invoke("delete_saved_repo", { fullName: r.full_name });
                              refreshLibrary();
                            }}
                            className="text-slate-500 hover:text-rose-400"
                          >
                            <Trash2 className="h-3.5 w-3.5" />
                          </button>
                        </div>
                      </div>
                    ))}
                    {savedRepos.length === 0 && (
                      <div className="col-span-2 py-12 text-center text-xs text-slate-400">
                        Henuz kaydedilmis repo yok.
                      </div>
                    )}
                  </div>
                )}

                {view === "history" && (
                  <div className="space-y-3">
                    {savedFusions.map((f) => (
                      <div key={f.id} className="flex items-center justify-between rounded-xl border border-slate-800 bg-slate-950/70 p-4">
                        <div>
                          <div className="font-bold text-white">{f.title}</div>
                          <div className="text-[11px] text-slate-400">
                            {f.repo_names.join(" + ")} · {new Date(f.created_at).toLocaleString("tr-TR")}
                          </div>
                        </div>
                        <div className="flex gap-2">
                          {f.prd_markdown && (
                            <button
                              onClick={() => {
                                setPrdIdeaName(f.title);
                                setPrdMarkdown(f.prd_markdown);
                                setView("prd");
                              }}
                              className="rounded-lg bg-sky-600/20 px-3 py-1 text-xs text-sky-300 hover:bg-sky-600/30"
                            >
                              PRD Ac
                            </button>
                          )}
                          <button
                            onClick={async () => {
                              await invoke("delete_saved_fusion", { id: f.id });
                              refreshLibrary();
                            }}
                            className="text-slate-500 hover:text-rose-400"
                          >
                            <Trash2 className="h-4 w-4" />
                          </button>
                        </div>
                      </div>
                    ))}
                    {savedFusions.length === 0 && (
                      <div className="py-12 text-center text-xs text-slate-400">Henuz kayitli fuzyon yok.</div>
                    )}
                  </div>
                )}

                {view === "about" && (
                  <div className="space-y-4 text-xs text-slate-300">
                    <p>
                      <strong>RepoFusion v0.1.0</strong> - Tauri v2 + Saf Rust + SQLite ile tum isletim
                      sistemleri icin gelistirilmis hafif (~5.7 MB), portable GitHub urun sentez tuvali.
                    </p>
                    <div className="rounded-xl border border-slate-800 bg-slate-950/80 p-4 space-y-2">
                      <div className="font-bold text-white">Urun sahibi: Umut Celik</div>
                      <div className="flex gap-4">
                        <a href="https://x.com/umutc6230" target="_blank" rel="noreferrer" className="inline-flex items-center gap-1 text-sky-400 hover:underline">
                          X: https://x.com/umutc6230 <ArrowUpRight className="h-3 w-3" />
                        </a>
                        <a href="https://github.com/umutc6230" target="_blank" rel="noreferrer" className="inline-flex items-center gap-1 text-sky-400 hover:underline">
                          GitHub: https://github.com/umutc6230 <ArrowUpRight className="h-3 w-3" />
                        </a>
                      </div>
                    </div>
                  </div>
                )}
              </div>
            </div>
          </div>
        )}
      </main>

      {/* Bottom Floating Dock Bar */}
      <nav className="dock-bar fixed bottom-4 left-1/2 z-40 flex -translate-x-1/2 items-center gap-1 rounded-2xl px-2.5 py-2">
        {[
          { id: "canvas", label: "Tuval", icon: Layers },
          { id: "summary", label: "Kanitli Ozet", icon: FolderGit2 },
          { id: "matrix", label: "Matris", icon: Table2 },
          { id: "licenses", label: "Lisanslar", icon: ShieldCheck },
          { id: "prd", label: "PRD", icon: FileText },
          { id: "library", label: "Kutuphane", icon: BookOpen },
          { id: "history", label: "Gecmis", icon: History },
        ].map((item) => {
          const Icon = item.icon;
          const active = view === item.id;
          return (
            <button
              key={item.id}
              onClick={() => {
                setView(item.id as DockView);
                if (item.id === "library" || item.id === "history") refreshLibrary();
              }}
              className={`flex items-center gap-1.5 rounded-xl px-3 py-1.5 text-xs font-semibold transition ${
                active
                  ? "bg-sky-400 text-slate-950 shadow-md shadow-sky-400/25"
                  : "text-slate-300 hover:bg-slate-800/80 hover:text-white"
              }`}
            >
              <Icon className="h-3.5 w-3.5" />
              <span className="hidden sm:inline">{item.label}</span>
            </button>
          );
        })}
      </nav>

      {/* AI Settings Modal */}
      {showSettings && (
        <AiSettingsModal onClose={() => setShowSettings(false)} onNotify={notify} />
      )}

      {/* Toast */}
      {toast && (
        <div
          className={`fixed right-5 top-16 z-50 rounded-xl border px-4 py-2.5 text-xs font-semibold shadow-2xl backdrop-blur-md ${
            toast.kind === "ok"
              ? "border-emerald-500/40 bg-emerald-950/90 text-emerald-200"
              : "border-rose-500/40 bg-rose-950/90 text-rose-200"
          }`}
        >
          {toast.msg}
        </div>
      )}
    </div>
  );
}
