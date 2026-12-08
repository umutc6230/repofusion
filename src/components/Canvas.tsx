import { useLayoutEffect, useRef, useState } from "react";
import { FileText, Loader2, Plus, Sparkles, Star, Trash2, Wand2, X } from "lucide-react";
import type { FusionProgress, FusionResult, ProductIdea } from "../types";

export const NODE_THEMES = [
  { border: "#38bdf8", text: "text-sky-400", port: "bg-sky-400" },
  { border: "#a78bfa", text: "text-violet-400", port: "bg-violet-400" },
  { border: "#34d399", text: "text-emerald-400", port: "bg-emerald-400" },
  { border: "#fbbf24", text: "text-amber-400", port: "bg-amber-400" },
];

export function extractShortName(raw: string): string | null {
  const t = raw.trim().replace(/\/+$/, "").replace(/\.git$/, "");
  if (!t) return null;
  const m = t.match(/github\.com\/([^/\s]+\/[^/\s]+)/i);
  if (m) return m[1];
  if (!t.includes("://") && /^[\w.-]+\/[\w.-]+$/.test(t)) return t;
  return null;
}

interface Cable {
  d: string;
  color: string;
  active: boolean;
}

interface Props {
  urls: string[];
  setUrls: (u: string[]) => void;
  collection: string;
  setCollection: (c: string) => void;
  loading: boolean;
  progress: FusionProgress | null;
  fusion: FusionResult | null;
  prdLoading: boolean;
  onAnalyze: () => void;
  onCancel: () => void;
  onGeneratePrd: (idea: ProductIdea) => void;
  onOpenView: (v: "summary" | "matrix" | "licenses") => void;
}

export function Canvas(p: Props) {
  const { urls, setUrls, fusion, loading, progress } = p;
  const wrapRef = useRef<HTMLDivElement>(null);
  const inPorts = useRef<(HTMLSpanElement | null)[]>([]);
  const outPorts = useRef<(HTMLSpanElement | null)[]>([]);
  const hubIn = useRef<HTMLSpanElement>(null);
  const hubOut = useRef<HTMLSpanElement>(null);
  const [cables, setCables] = useState<Cable[]>([]);

  const filledCount = urls.filter((u) => Boolean(extractShortName(u))).length;
  const severity = fusion?.license_warnings.some((w) => w.severity === "high")
    ? "high"
    : fusion?.license_warnings.some((w) => w.severity === "medium")
    ? "medium"
    : "ok";
  const ideaSlots = fusion ? fusion.ideas.length : 3;

  // Kablolar port noktalarinin gercek DOM konumundan cizilir; dugum eklenince/boyut degisince yeniden olculur.
  useLayoutEffect(() => {
    const wrap = wrapRef.current;
    if (!wrap) return;
    const measure = () => {
      const base = wrap.getBoundingClientRect();
      const center = (el: Element | null) => {
        if (!el) return null;
        const r = el.getBoundingClientRect();
        return { x: r.left + r.width / 2 - base.left, y: r.top + r.height / 2 - base.top };
      };
      const curve = (a: { x: number; y: number }, b: { x: number; y: number }) => {
        const mx = (a.x + b.x) / 2;
        return `M ${a.x} ${a.y} C ${mx} ${a.y}, ${mx} ${b.y}, ${b.x} ${b.y}`;
      };
      const hi = center(hubIn.current);
      const ho = center(hubOut.current);
      const next: Cable[] = [];
      urls.forEach((u, idx) => {
        const a = center(inPorts.current[idx]);
        if (a && hi)
          next.push({
            d: curve(a, hi),
            color: NODE_THEMES[idx % NODE_THEMES.length].border,
            active: Boolean(extractShortName(u)),
          });
      });
      for (let idx = 0; idx < ideaSlots; idx++) {
        const b = center(outPorts.current[idx]);
        if (b && ho) next.push({ d: curve(ho, b), color: "#38bdf8", active: Boolean(fusion?.ideas[idx]) });
      }
      setCables(next);
    };
    measure();
    const ro = new ResizeObserver(measure);
    ro.observe(wrap);
    return () => ro.disconnect();
  }, [urls, fusion, ideaSlots, loading]);

  const progressPct =
    progress && progress.total > 0
      ? progress.stage === "github"
        ? Math.round(((progress.current - 1) / (progress.total + 1)) * 100)
        : progress.stage === "ai"
        ? Math.round((progress.total / (progress.total + 1)) * 100)
        : 100
      : 0;

  return (
    <div
      ref={wrapRef}
      className="relative mx-auto flex min-h-full max-w-[1380px] items-center justify-between gap-12 px-6 py-8"
    >
      {/* Boyut verilmez: SVG kapsayiciyi izler, olcum dongusu/tasma olusmaz. */}
      <svg className="pointer-events-none absolute inset-0 h-full w-full overflow-visible" aria-hidden>
        {cables.map((c, i) => (
          <path
            key={i}
            d={c.d}
            fill="none"
            stroke={c.active ? c.color : "rgba(71, 85, 105, 0.32)"}
            strokeWidth={c.active ? 2.5 : 1.5}
            className={loading && c.active ? "cable-fast" : c.active ? "cable-active" : ""}
          />
        ))}
      </svg>

      {/* SOL: repo dugumleri */}
      <section className="z-10 flex min-w-[230px] max-w-[320px] flex-[1_1_300px] flex-col gap-4" aria-label="Kaynak repolar">
        <div className="flex items-center justify-between px-1">
          <span className="text-[11px] font-bold uppercase tracking-wider text-slate-400">Kaynak Repo Düğümleri</span>
          <button
            onClick={() => setUrls([...urls, ""])}
            className="flex items-center gap-1 rounded-md border border-slate-700/80 bg-slate-900 px-2 py-0.5 text-[11px] text-slate-300 hover:border-sky-500/50 hover:text-white"
          >
            <Plus className="h-3 w-3" /> Düğüm
          </button>
        </div>

        {urls.map((u, idx) => {
          const theme = NODE_THEMES[idx % NODE_THEMES.length];
          const short = extractShortName(u);
          const snap = fusion?.repos.find((r) => short && r.full_name.toLowerCase() === short.toLowerCase());
          const invalid = u.trim() !== "" && !short;
          return (
            <div
              key={idx}
              className="node-card relative rounded-2xl p-3.5"
              style={{ borderLeftWidth: "3px", borderLeftColor: theme.border }}
            >
              <span
                ref={(el) => {
                  inPorts.current[idx] = el;
                }}
                className={`absolute -right-2 top-1/2 h-3.5 w-3.5 -translate-y-1/2 rounded-full border-2 border-slate-950 ${
                  short ? theme.port : "bg-slate-700"
                }`}
              />
              <div className="mb-2 flex items-center justify-between">
                <span className={`font-mono text-[10px] font-bold uppercase ${theme.text}`}>Repo #{idx + 1}</span>
                <div className="flex items-center gap-1.5">
                  {snap && (
                    <span className="rounded bg-slate-800 px-1.5 py-0.5 text-[10px] text-slate-300">{snap.license}</span>
                  )}
                  {urls.length > 1 && (
                    <button
                      onClick={() => setUrls(urls.filter((_, i) => i !== idx))}
                      className="text-slate-500 hover:text-rose-400"
                      aria-label={`Repo #${idx + 1} düğümünü kaldır`}
                      title="Düğümü kaldır"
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
                onKeyDown={(e) => e.key === "Enter" && !loading && p.onAnalyze()}
                aria-label={`Repo #${idx + 1} GitHub adresi`}
                placeholder="github.com/owner/repo"
                className={`w-full rounded-lg border bg-slate-950/90 px-2.5 py-2 text-xs text-slate-100 placeholder-slate-500 outline-none focus:border-sky-500 ${
                  invalid ? "border-rose-500/60" : "border-slate-800"
                }`}
              />
              <div className="mt-2 flex items-center justify-between text-[11px] text-slate-400">
                <span className={`truncate font-mono text-[10px] ${invalid ? "text-rose-300" : ""}`}>
                  {short ?? (invalid ? "Geçersiz adres (owner/repo)" : "URL bekleniyor...")}
                </span>
                {snap && (
                  <span className="flex shrink-0 items-center gap-1 text-amber-300">
                    <Star className="h-3 w-3" /> {snap.stars.toLocaleString("tr-TR")}
                  </span>
                )}
              </div>
            </div>
          );
        })}
      </section>

      {/* ORTA: fuzyon motoru */}
      <section className="z-10 flex w-[240px] shrink-0 flex-col items-center" aria-label="Füzyon motoru">
        <div className="hub-card relative w-full rounded-3xl p-5 text-center">
          <span ref={hubIn} className="absolute -left-2 top-1/2 h-4 w-4 -translate-y-1/2 rounded-full border-2 border-slate-950 bg-sky-400" />
          <span ref={hubOut} className="absolute -right-2 top-1/2 h-4 w-4 -translate-y-1/2 rounded-full border-2 border-slate-950 bg-violet-400" />

          <div className="mx-auto mb-3 flex h-12 w-12 items-center justify-center rounded-2xl bg-gradient-to-br from-sky-500 via-indigo-500 to-violet-600 shadow-lg shadow-sky-500/30">
            {loading ? <Loader2 className="h-6 w-6 animate-spin text-white" /> : <Sparkles className="h-6 w-6 text-white" />}
          </div>
          <div className="font-mono text-[10px] font-bold uppercase tracking-widest text-sky-400">Füzyon Motoru</div>
          <div className="mt-1 text-lg font-extrabold text-white">
            {loading ? "Sentezleniyor..." : `${filledCount} Repo Bağlı`}
          </div>

          {loading ? (
            <div className="mt-3 space-y-2 text-left" aria-live="polite">
              <div className="h-1.5 overflow-hidden rounded-full bg-slate-800">
                <div className="h-full rounded-full bg-gradient-to-r from-sky-500 to-violet-500 transition-all duration-500" style={{ width: `${Math.max(progressPct, 6)}%` }} />
              </div>
              <div className="truncate text-[11px] text-slate-300" title={progress?.label}>
                {!progress && "Başlatılıyor..."}
                {progress?.stage === "github" && `GitHub ${progress.current}/${progress.total}: ${extractShortName(progress.label) ?? progress.label}`}
                {progress?.stage === "ai" && `AI analiz ediyor (${progress.label})`}
                {progress?.stage === "done" && "Kaydediliyor..."}
              </div>
              <button
                onClick={p.onCancel}
                className="flex w-full items-center justify-center gap-1.5 rounded-xl border border-rose-500/40 bg-rose-500/10 px-3 py-2 text-xs font-bold text-rose-200 hover:bg-rose-500/20"
              >
                <X className="h-3.5 w-3.5" /> İptal Et
              </button>
            </div>
          ) : (
            <>
              <input
                type="text"
                value={p.collection}
                onChange={(e) => p.setCollection(e.target.value)}
                placeholder="Koleksiyon adı"
                aria-label="Koleksiyon adı"
                className="mt-3 w-full rounded-lg border border-slate-700/80 bg-slate-950/70 px-3 py-1.5 text-center text-xs text-slate-200 outline-none focus:border-sky-500"
              />
              {fusion && (
                <div className="mt-3 flex flex-wrap justify-center gap-1.5 text-[10px]">
                  <button
                    onClick={() => p.onOpenView("licenses")}
                    className={`rounded-full border px-2.5 py-0.5 font-semibold ${
                      severity === "high"
                        ? "border-rose-500/40 bg-rose-500/20 text-rose-300"
                        : severity === "medium"
                        ? "border-amber-500/40 bg-amber-500/15 text-amber-300"
                        : "border-emerald-500/30 bg-emerald-500/15 text-emerald-300"
                    }`}
                  >
                    {severity === "high" ? "Lisans Uyarısı!" : severity === "medium" ? "Lisans: Dikkat" : "Lisans: Uyumlu"}
                  </button>
                  <button
                    onClick={() => p.onOpenView("matrix")}
                    className="rounded-full border border-slate-700 bg-slate-800/90 px-2.5 py-0.5 text-slate-300 hover:text-white"
                  >
                    {fusion.feature_matrix.length} Özellik
                  </button>
                  {fusion.cost_usd != null && (
                    <span className="rounded-full border border-slate-700 bg-slate-800/90 px-2.5 py-0.5 text-slate-400" title="Bu sentezin AI maliyeti">
                      {fusion.cost_usd === 0 ? "Ücretsiz" : `$${fusion.cost_usd.toFixed(4)}`}
                    </span>
                  )}
                </div>
              )}
              <button
                onClick={p.onAnalyze}
                className="mt-4 flex w-full items-center justify-center gap-2 rounded-xl bg-gradient-to-r from-sky-500 to-indigo-500 px-4 py-2.5 text-xs font-extrabold text-white shadow-lg shadow-sky-500/25 transition hover:brightness-110"
              >
                <Wand2 className="h-4 w-4" /> Sentezi Çalıştır
              </button>
            </>
          )}
        </div>
      </section>

      {/* SAG: urun fikirleri */}
      <section className="z-10 flex min-w-[250px] max-w-[340px] flex-[1_1_320px] flex-col gap-4" aria-label="Ürün fikirleri">
        <div className="flex items-center justify-between gap-2 px-1">
          <span className="text-[11px] font-bold uppercase tracking-wider text-slate-400">Ürün Fikirleri ({ideaSlots})</span>
          {fusion && (
            <button onClick={() => p.onOpenView("summary")} className="shrink-0 text-[11px] font-medium text-sky-400 hover:underline">
              Kanıtlı Özet →
            </button>
          )}
        </div>

        {Array.from({ length: ideaSlots }).map((_, idx) => {
          const idea = fusion?.ideas[idx];
          const portRef = (el: HTMLSpanElement | null) => {
            outPorts.current[idx] = el;
          };
          if (!idea)
            return (
              <div key={idx} className="relative rounded-2xl border border-dashed border-slate-800 bg-slate-900/35 p-4 text-slate-500">
                <span ref={portRef} className="absolute -left-2 top-1/2 h-3 w-3 -translate-y-1/2 rounded-full border-2 border-slate-950 bg-slate-700" />
                <div className="font-mono text-[10px]">ÇIKTI #{idx + 1}</div>
                <div className="mt-1 text-xs font-medium text-slate-400">Sentez bekleniyor...</div>
                <div className="mt-1 text-[11px] text-slate-600">Sol düğümlere repo girip "Sentezi Çalıştır"a tıklayın.</div>
              </div>
            );
          return (
            <div
              key={idx}
              className="node-card relative rounded-2xl p-4"
              style={{ borderRightWidth: "3px", borderRightColor: NODE_THEMES[idx % 3].border }}
            >
              <span ref={portRef} className="absolute -left-2 top-1/2 h-3.5 w-3.5 -translate-y-1/2 rounded-full border-2 border-slate-950 bg-sky-400" />
              <div className="flex items-start justify-between gap-2">
                <div className="font-mono text-[10px] font-bold text-amber-300">
                  ÇIKTI #{idx + 1} · {idea.potential.toLocaleUpperCase("tr-TR")}
                </div>
                <span className="rounded bg-slate-800 px-1.5 py-0.5 text-[10px] text-slate-400" title="Zorluk">
                  {idea.difficulty}
                </span>
              </div>
              <div className="mt-1 text-sm font-extrabold text-white">{idea.name}</div>
              <div className="mt-0.5 text-xs font-medium text-sky-300">{idea.tagline}</div>
              <p className="mt-1.5 line-clamp-2 text-[11px] leading-relaxed text-slate-400" title={idea.value_proposition}>
                {idea.value_proposition}
              </p>
              <div className="mt-3 flex items-center justify-between gap-2 border-t border-slate-800/80 pt-2.5">
                <span className="truncate text-[10px] text-slate-500" title={idea.target_audience}>
                  {idea.target_audience}
                </span>
                <button
                  onClick={() => p.onGeneratePrd(idea)}
                  disabled={p.prdLoading}
                  className="flex shrink-0 items-center gap-1 rounded-lg bg-sky-600 px-2.5 py-1 text-[11px] font-bold text-white hover:bg-sky-500 disabled:cursor-not-allowed disabled:opacity-50"
                >
                  <FileText className="h-3 w-3" /> PRD Üret
                </button>
              </div>
            </div>
          );
        })}
      </section>
    </div>
  );
}
