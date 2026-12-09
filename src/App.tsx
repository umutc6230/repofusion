import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { Atom, BookOpen, FileText, FolderGit2, History, Info, Languages, Layers, Monitor, Moon, Settings, ShieldCheck, Sun, Table2, X } from "lucide-react";
import { AiSettingsModal } from "./components/AiSettingsModal";
import { Canvas } from "./components/Canvas";
import {
  AboutPanel,
  HistoryPanel,
  LibraryPanel,
  LicensesPanel,
  MatrixPanel,
  panelTitle,
  PrdPanel,
  SummaryPanel,
  type PanelView,
} from "./components/Panels";
import type { FusionProgress, FusionResult, ProductIdea, SavedFusion, SavedRepo } from "./types";
import {
  applyLang,
  applyTheme,
  getLang,
  loadLangPref,
  loadThemePref,
  saveLangPref,
  saveThemePref,
  systemLang,
  t,
  watchSystemTheme,
  type LangPref,
  type ThemePref,
} from "./prefs";

const APP_VERSION = "0.2.0";
type View = "canvas" | PanelView;

const presets = () => [
  {
    label: t("Yerel AI Masaüstü"),
    collection: t("AI Masaüstü"),
    urls: ["https://github.com/tauri-apps/tauri", "https://github.com/ollama/ollama", "https://github.com/sqlite/sqlite"],
  },
  {
    label: t("Dev Otomasyon"),
    collection: "DevTools",
    urls: ["https://github.com/n8n-io/n8n", "https://github.com/BurntSushi/ripgrep", "https://github.com/ratatui/ratatui"],
  },
  {
    label: t("Bilgi Motoru"),
    collection: "Knowledge",
    urls: [
      "https://github.com/logseq/logseq",
      "https://github.com/meilisearch/meilisearch",
      "https://github.com/excalidraw/excalidraw",
    ],
  },
];

const dock = (): { id: View; label: string; icon: typeof Layers }[] => [
  { id: "canvas", label: t("Tuval"), icon: Layers },
  { id: "summary", label: t("Kanıtlı Özet"), icon: FolderGit2 },
  { id: "matrix", label: t("Matris"), icon: Table2 },
  { id: "licenses", label: t("Lisanslar"), icon: ShieldCheck },
  { id: "prd", label: "PRD", icon: FileText },
  { id: "library", label: t("Kütüphane"), icon: BookOpen },
  { id: "history", label: t("Geçmiş"), icon: History },
];

interface Toast {
  msg: string;
  kind: "ok" | "err";
  action?: { label: string; run: () => void };
}

const LANG_NEXT: Record<LangPref, LangPref> = { auto: "tr", tr: "en", en: "auto" };
const THEME_NEXT: Record<ThemePref, ThemePref> = { auto: "light", light: "dark", dark: "auto" };

export default function App() {
  const [langPref, setLangPref] = useState<LangPref>(loadLangPref);
  const [themePref, setThemePref] = useState<ThemePref>(loadThemePref);
  const [view, setView] = useState<View>("canvas");
  const [showSettings, setShowSettings] = useState(false);
  const [toast, setToast] = useState<Toast | null>(null);
  const toastTimer = useRef<number | undefined>(undefined);

  const [urls, setUrls] = useState<string[]>(["", "", ""]);
  const [collection, setCollection] = useState(() => t("Genel"));
  const [loading, setLoading] = useState(false);
  const [progress, setProgress] = useState<FusionProgress | null>(null);
  const [fusion, setFusion] = useState<FusionResult | null>(null);

  const [prdLoading, setPrdLoading] = useState(false);
  const [prdMarkdown, setPrdMarkdown] = useState("");
  const [prdIdeaName, setPrdIdeaName] = useState("");
  const [copied, setCopied] = useState(false);
  const [exporting, setExporting] = useState(false);

  const [savedRepos, setSavedRepos] = useState<SavedRepo[]>([]);
  const [savedFusions, setSavedFusions] = useState<SavedFusion[]>([]);

  const notify = (msg: string, kind: "ok" | "err" = "ok", action?: Toast["action"]) => {
    window.clearTimeout(toastTimer.current);
    setToast({ msg, kind, action });
    toastTimer.current = window.setTimeout(() => setToast(null), action || kind === "err" ? 9000 : 4000);
  };

  const refreshLibrary = async () => {
    try {
      const [repos, fusions] = await Promise.all([
        invoke<SavedRepo[]>("list_saved_repos"),
        invoke<SavedFusion[]>("list_saved_fusions"),
      ]);
      setSavedRepos(repos);
      setSavedFusions(fusions);
    } catch (e) {
      notify(t("Kütüphane okunamadı: {e}", { e: String(e) }), "err");
    }
  };

  const openExternal = async (target: string) => {
    try {
      await invoke("open_external", { target });
    } catch (e) {
      notify(String(e), "err");
    }
  };

  // Backend hata/lisans metinleri ve AI cikti dili arayuz diline uyar.
  useEffect(() => {
    invoke("set_ui_lang", { lang: getLang() }).catch(() => {});
  }, [langPref]);

  useEffect(() => {
    applyTheme(themePref);
    return themePref === "auto" ? watchSystemTheme(() => applyTheme("auto")) : undefined;
  }, [themePref]);

  const cycleLang = () => {
    const next = LANG_NEXT[langPref];
    saveLangPref(next);
    applyLang(next);
    setLangPref(next);
  };

  const cycleTheme = () => {
    const next = THEME_NEXT[themePref];
    saveThemePref(next);
    setThemePref(next);
  };

  const langLabel = langPref === "auto" ? t("Sistem ({v})", { v: systemLang().toUpperCase() }) : langPref.toUpperCase();
  const themeLabel = themePref === "auto" ? t("Sistem") : themePref === "light" ? t("Açık") : t("Koyu");

  useEffect(() => {
    refreshLibrary();
    invoke<string | null>("startup_error")
      .then((err) => err && notify(err, "err"))
      .catch(() => {});
    let unlisten: (() => void) | undefined;
    listen<FusionProgress>("fusion-progress", (e) => setProgress(e.payload))
      .then((fn) => (unlisten = fn))
      .catch(() => {});
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") setView("canvas");
    };
    window.addEventListener("keydown", onKey);
    return () => {
      unlisten?.();
      window.removeEventListener("keydown", onKey);
    };
  }, []);

  const handleAnalyze = async () => {
    const valid = urls.map((u) => u.trim()).filter(Boolean);
    if (valid.length === 0) {
      notify(t("En az bir GitHub repo düğümü doldurun."), "err");
      return;
    }
    setLoading(true);
    setProgress(null);
    setPrdMarkdown("");
    try {
      const res = await invoke<FusionResult>("analyze_and_fuse", {
        urls: valid,
        collection: collection.trim() || t("Genel"),
      });
      setFusion(res);
      setView("canvas");
      const total = res.repo_analyses.reduce((n, r) => n + r.evidenced_features.length, 0);
      const ok = res.repo_analyses.reduce((n, r) => n + r.evidenced_features.filter((e) => e.verified).length, 0);
      notify(
        t("{repos} repo sentezlendi, {ideas} ürün fikri hazır. Kanıt: {ok}/{total} doğrulandı.", {
          repos: res.repos.length,
          ideas: res.ideas.length,
          ok,
          total,
        })
      );
      refreshLibrary();
    } catch (e) {
      notify(String(e), "err");
    } finally {
      setLoading(false);
      setProgress(null);
    }
  };

  const handleCancel = () => {
    invoke("cancel_fusion").catch(() => {});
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
      notify(t("\"{name}\" için Markdown PRD hazır.", { name: idea.name }));
      refreshLibrary();
    } catch (e) {
      notify(String(e), "err");
    } finally {
      setPrdLoading(false);
    }
  };

  const handleCopyPrd = async () => {
    try {
      await navigator.clipboard.writeText(prdMarkdown);
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    } catch (e) {
      notify(t("Panoya kopyalanamadı: {e}", { e: String(e) }), "err");
    }
  };

  const handleExportPrd = async () => {
    setExporting(true);
    try {
      const path = await invoke<string>("export_prd", { title: prdIdeaName || "PRD", markdown: prdMarkdown });
      notify(t("PRD kaydedildi: {path}", { path }), "ok", { label: t("Klasörde Göster"), run: () => openExternal(path) });
    } catch (e) {
      notify(String(e), "err");
    } finally {
      setExporting(false);
    }
  };

  const addRepoToCanvas = (repoUrl: string) => {
    if (urls.includes(repoUrl)) {
      notify(t("Bu repo zaten tuvalde."));
      setView("canvas");
      return;
    }
    const idx = urls.findIndex((x) => !x.trim());
    setUrls(idx !== -1 ? urls.map((u, i) => (i === idx ? repoUrl : u)) : [...urls, repoUrl]);
    setView("canvas");
    notify(t("Repo düğümü tuvale eklendi."));
  };

  const loadFusion = (f: FusionResult) => {
    setFusion(f);
    setUrls(f.repos.map((r) => r.url));
    setPrdMarkdown("");
    setView("canvas");
    notify(t("Geçmiş füzyon tuvale yüklendi."));
  };

  const runDelete = async (cmd: string, args: Record<string, string>) => {
    try {
      await invoke(cmd, args);
      notify(t("Silindi."));
    } catch (e) {
      notify(String(e), "err");
    }
    refreshLibrary();
  };

  const overlayTitle =
    view === "canvas"
      ? ""
      : view === "prd" && prdIdeaName
      ? `${panelTitle("prd")}: ${prdIdeaName}`
      : view === "library"
      ? `${panelTitle("library")} (${savedRepos.length})`
      : view === "history"
      ? `${panelTitle("history")} (${savedFusions.length})`
      : panelTitle(view);

  return (
    <div className="spatial-canvas relative flex h-screen w-screen flex-col overflow-hidden text-slate-100">
      <header className="z-20 flex items-center justify-between gap-3 border-b border-slate-800/70 bg-slate-950/70 px-5 py-3 backdrop-blur-md">
        <div className="flex items-center gap-3">
          <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-gradient-to-br from-sky-500 via-indigo-500 to-violet-600 shadow-lg shadow-sky-500/20">
            <Atom className="h-4 w-4 text-white" />
          </div>
          <span className="text-sm font-extrabold tracking-tight text-slate-50">RepoFusion</span>
          <span className="hidden rounded bg-slate-800 px-1.5 py-0.5 font-mono text-[10px] text-sky-300 lg:inline">v{APP_VERSION}</span>
        </div>

        <div className="hidden items-center gap-1.5 md:flex">
          <span className="mr-1 text-[11px] text-slate-500">{t("Hazır Şablon:")}</span>
          {presets().map((p) => (
            <button
              key={p.label}
              disabled={loading}
              onClick={() => {
                setUrls(p.urls);
                setCollection(p.collection);
                setView("canvas");
              }}
              className="whitespace-nowrap rounded-lg border border-slate-800 bg-slate-900/80 px-2.5 py-1 text-[11px] font-medium text-slate-300 transition hover:border-sky-500/50 hover:text-sky-200 disabled:opacity-50"
            >
              {p.label}
            </button>
          ))}
        </div>

        <div className="flex items-center gap-2">
          <button
            onClick={() => setShowSettings(true)}
            className="flex items-center gap-1.5 whitespace-nowrap rounded-lg border border-slate-700/80 bg-slate-900/90 px-3 py-1.5 text-xs font-semibold text-slate-200 hover:border-sky-500/50 hover:text-slate-50"
          >
            <Settings className="h-3.5 w-3.5 text-sky-400" />
            {t("AI Ayarları")}
          </button>
          <button
            onClick={cycleLang}
            className="flex items-center gap-1 rounded-lg border border-slate-800 bg-slate-900/80 px-2 py-1.5 font-mono text-[11px] font-bold text-slate-300 hover:border-slate-700 hover:text-slate-50"
            title={t("Dil: {v}", { v: langLabel })}
            aria-label={t("Dil: {v}", { v: langLabel })}
          >
            <Languages className="h-3.5 w-3.5 text-sky-400" />
            {langPref === "auto" ? t("Oto") : langPref.toUpperCase()}
          </button>
          <button
            onClick={cycleTheme}
            className="rounded-lg border border-slate-800 bg-slate-900/80 p-1.5 text-slate-400 hover:border-slate-700 hover:text-slate-50"
            title={t("Tema: {v}", { v: themeLabel })}
            aria-label={t("Tema: {v}", { v: themeLabel })}
          >
            {themePref === "auto" ? <Monitor className="h-4 w-4" /> : themePref === "light" ? <Sun className="h-4 w-4" /> : <Moon className="h-4 w-4" />}
          </button>
          <button
            onClick={() => setView(view === "about" ? "canvas" : "about")}
            className="rounded-lg border border-slate-800 bg-slate-900/80 p-1.5 text-slate-400 hover:border-slate-700 hover:text-slate-50"
            title={t("Hakkında")}
            aria-label={t("Hakkında")}
          >
            <Info className="h-4 w-4" />
          </button>
        </div>
      </header>

      <main className="relative flex-1 overflow-auto pb-24">
        <Canvas
          urls={urls}
          setUrls={setUrls}
          collection={collection}
          setCollection={setCollection}
          loading={loading}
          progress={progress}
          fusion={fusion}
          prdLoading={prdLoading}
          onAnalyze={handleAnalyze}
          onCancel={handleCancel}
          onGeneratePrd={handleGeneratePrd}
          onOpenView={setView}
        />
      </main>

      {view !== "canvas" && (
        <div
          className="overlay-backdrop fixed inset-x-0 bottom-20 top-14 z-30 flex items-center justify-center bg-black/55 p-5 backdrop-blur-sm"
          onClick={(e) => e.target === e.currentTarget && setView("canvas")}
        >
          <div role="dialog" aria-label={overlayTitle} className="overlay-panel flex max-h-full w-full max-w-5xl flex-col overflow-hidden rounded-2xl">
            <div className="flex items-center justify-between gap-3 border-b border-slate-800 px-5 py-3.5">
              <span className="truncate text-sm font-bold text-slate-50">{overlayTitle}</span>
              <button
                onClick={() => setView("canvas")}
                className="flex shrink-0 items-center gap-1 rounded-lg border border-slate-700 bg-slate-800 px-2.5 py-1 text-xs text-slate-200 hover:bg-slate-700"
              >
                <X className="h-3.5 w-3.5" /> {t("Tuvale Dön")}
              </button>
            </div>
            <div className="flex-1 overflow-y-auto p-5">
              {view === "summary" && <SummaryPanel fusion={fusion} onOpen={openExternal} />}
              {view === "matrix" && <MatrixPanel fusion={fusion} />}
              {view === "licenses" && <LicensesPanel fusion={fusion} />}
              {view === "prd" && (
                <PrdPanel
                  loading={prdLoading}
                  markdown={prdMarkdown}
                  onCopy={handleCopyPrd}
                  copied={copied}
                  onExport={handleExportPrd}
                  exporting={exporting}
                />
              )}
              {view === "library" && (
                <LibraryPanel
                  repos={savedRepos}
                  onAdd={addRepoToCanvas}
                  onDelete={(fullName) => runDelete("delete_saved_repo", { fullName })}
                />
              )}
              {view === "history" && (
                <HistoryPanel
                  fusions={savedFusions}
                  onLoadFusion={loadFusion}
                  onOpenPrd={(f) => {
                    setPrdIdeaName(f.title.replace(/^PRD:\s*/, ""));
                    setPrdMarkdown(f.prd_markdown);
                    setView("prd");
                  }}
                  onDelete={(id) => runDelete("delete_saved_fusion", { id })}
                />
              )}
              {view === "about" && <AboutPanel onOpen={openExternal} version={APP_VERSION} />}
            </div>
          </div>
        </div>
      )}

      <nav
        aria-label={t("Görünümler")}
        className="dock-bar fixed bottom-4 left-1/2 z-40 flex -translate-x-1/2 items-center gap-1 rounded-2xl px-2.5 py-2"
      >
        {dock().map((item) => {
          const Icon = item.icon;
          const active = view === item.id;
          return (
            <button
              key={item.id}
              aria-label={item.label}
              aria-current={active ? "page" : undefined}
              onClick={() => {
                setView(item.id);
                if (item.id === "library" || item.id === "history") refreshLibrary();
              }}
              className={`flex items-center gap-1.5 whitespace-nowrap rounded-xl px-3 py-1.5 text-xs font-semibold transition ${
                active ? "bg-sky-400 text-slate-950 shadow-md shadow-sky-400/25" : "text-slate-300 hover:bg-slate-800/80 hover:text-slate-50"
              }`}
            >
              <Icon className="h-3.5 w-3.5" />
              <span className="hidden sm:inline">{item.label}</span>
            </button>
          );
        })}
      </nav>

      {showSettings && <AiSettingsModal onClose={() => setShowSettings(false)} onNotify={notify} />}

      {toast && (
        <div
          role="status"
          className={`fixed bottom-24 right-5 z-50 flex max-w-md items-start gap-3 rounded-xl border px-4 py-2.5 text-xs font-semibold shadow-2xl backdrop-blur-md ${
            toast.kind === "ok"
              ? "border-emerald-500/40 bg-emerald-950/90 text-emerald-200"
              : "border-rose-500/40 bg-rose-950/90 text-rose-200"
          }`}
        >
          <span className="break-words">{toast.msg}</span>
          {toast.action && (
            <button onClick={toast.action.run} className="shrink-0 rounded-md border border-current px-2 py-0.5 text-[11px] hover:bg-white/10">
              {toast.action.label}
            </button>
          )}
          <button onClick={() => setToast(null)} aria-label={t("Bildirimi kapat")} className="shrink-0 opacity-70 hover:opacity-100">
            <X className="h-3.5 w-3.5" />
          </button>
        </div>
      )}
    </div>
  );
}
