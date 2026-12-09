import { useState, type ReactNode } from "react";
import {
  AlertTriangle,
  ArrowUpRight,
  Check,
  CheckCircle2,
  CircleHelp,
  Copy,
  FileDown,
  FolderGit2,
  Loader2,
  ShieldCheck,
  Trash2,
} from "lucide-react";
import { Markdown } from "./Markdown";
import type { FusionResult, SavedFusion, SavedRepo } from "../types";
import { locale, t } from "../prefs";

export type PanelView = "summary" | "matrix" | "licenses" | "prd" | "library" | "history" | "about";

export const panelTitle = (v: PanelView): string =>
  ({
    summary: t("Kanıtlı Repo Özeti"),
    matrix: t("Özellik Matrisi & Benzerlik Analizi"),
    licenses: t("Deterministik Lisans Uyarıları"),
    prd: t("Markdown PRD"),
    library: t("Repo Kütüphanesi"),
    history: t("Geçmiş Füzyonlar & PRD'ler"),
    about: t("RepoFusion Hakkında"),
  })[v];

const Empty = ({ children }: { children: ReactNode }) => (
  <div className="py-12 text-center text-xs text-slate-400">{children}</div>
);

/** Iki adimli silme: ilk tik onay ister, ikinci tik siler (native confirm yok). */
function DeleteButton({ label, onConfirm }: { label: string; onConfirm: () => void }) {
  const [armed, setArmed] = useState(false);
  return armed ? (
    <span className="flex items-center gap-1">
      <button onClick={onConfirm} className="rounded-lg bg-rose-600 px-2 py-1 text-[11px] font-semibold text-white hover:bg-rose-500">
        {t("Sil")}
      </button>
      <button onClick={() => setArmed(false)} className="rounded-lg px-2 py-1 text-[11px] text-slate-400 hover:text-slate-50">
        {t("Vazgeç")}
      </button>
    </span>
  ) : (
    <button onClick={() => setArmed(true)} className="text-slate-500 hover:text-rose-400" aria-label={label} title={label}>
      <Trash2 className="h-3.5 w-3.5" />
    </button>
  );
}

export function SummaryPanel({ fusion, onOpen }: { fusion: FusionResult | null; onOpen: (url: string) => void }) {
  if (!fusion) return <Empty>{t("Önce tuvalde bir sentez çalıştırın.")}</Empty>;
  return (
    <div className="space-y-4">
      {fusion.repo_analyses.map((ra, idx) => {
        const snap = fusion.repos.find((r) => r.full_name.toLowerCase() === ra.full_name.toLowerCase()) ?? fusion.repos[idx];
        const verified = ra.evidenced_features.filter((e) => e.verified).length;
        return (
          <div key={`${ra.full_name}-${idx}`} className="space-y-3 rounded-xl border border-slate-800 bg-slate-950/70 p-4">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <span className="flex items-center gap-2 font-bold text-slate-50">
                <FolderGit2 className="h-4 w-4 text-sky-400" />
                {ra.full_name}
              </span>
              {snap && (
                <span className="text-xs text-slate-400">
                  {snap.language} · ★ {snap.stars.toLocaleString(locale())} · {snap.license}
                </span>
              )}
            </div>
            <p className="text-xs text-slate-300">{ra.summary}</p>
            <div className="text-xs text-slate-400">
              <strong className="text-sky-300">{t("Mimari:")}</strong> {ra.architecture}
            </div>
            {ra.strengths.length > 0 && (
              <div className="flex flex-wrap gap-1.5">
                {ra.strengths.map((s, i) => (
                  <span key={i} className="rounded-full border border-slate-700 bg-slate-900 px-2 py-0.5 text-[11px] text-slate-300">
                    {s}
                  </span>
                ))}
              </div>
            )}
            <div className="text-[11px] text-slate-500">
              {t("Kanıt:")}{" "}
              <span className={verified === ra.evidenced_features.length ? "text-emerald-300" : "text-amber-300"}>
                {t("{ok}/{total} dosya yolu GitHub ağacında doğrulandı", { ok: verified, total: ra.evidenced_features.length })}
              </span>
            </div>
            <div className="grid gap-2 sm:grid-cols-2">
              {ra.evidenced_features.map((ef, i) => (
                <div
                  key={i}
                  className={`rounded-lg border p-2.5 text-xs ${
                    ef.verified ? "border-slate-800 bg-slate-900/70" : "border-amber-500/30 bg-amber-950/20"
                  }`}
                >
                  <div className="flex items-start justify-between gap-2">
                    <span className="font-semibold text-slate-50">{ef.feature}</span>
                    {ef.verified ? (
                      <span className="flex shrink-0 items-center gap-1 text-[10px] text-emerald-300">
                        <CheckCircle2 className="h-3 w-3" /> {t("Doğrulandı")}
                      </span>
                    ) : (
                      <span className="flex shrink-0 items-center gap-1 text-[10px] text-amber-300" title={t("Model bu yolu uydurmuş olabilir; repo ağacında bulunamadı.")}>
                        <CircleHelp className="h-3 w-3" /> {t("Doğrulanamadı")}
                      </span>
                    )}
                  </div>
                  {ef.verified && snap ? (
                    <button
                      onClick={() => onOpen(`${snap.url}/blob/${snap.default_branch}/${ef.evidence_path}`)}
                      className="mt-0.5 break-all text-left font-mono text-[11px] text-sky-400 hover:underline"
                      title={t("Dosyayı GitHub'da aç")}
                    >
                      {ef.evidence_path}
                    </button>
                  ) : (
                    <div className="mt-0.5 break-all font-mono text-[11px] text-slate-500 line-through decoration-amber-500/50">
                      {ef.evidence_path}
                    </div>
                  )}
                  <div className="mt-0.5 text-[11px] text-slate-400">{ef.note}</div>
                </div>
              ))}
            </div>
          </div>
        );
      })}
    </div>
  );
}

const coverageClass = (c: string) => {
  const v = c.toLocaleLowerCase("tr-TR");
  if (/^(var|yes|present|full)/.test(v)) return "text-emerald-300";
  if (/^(kısmi|kismi|partial)/.test(v)) return "text-amber-300";
  if (/^(yok|no\b|none|absent)/.test(v) || v === "-") return "text-slate-500";
  return "text-slate-300";
};

export function MatrixPanel({ fusion }: { fusion: FusionResult | null }) {
  if (!fusion) return <Empty>{t("Önce tuvalde bir sentez çalıştırın.")}</Empty>;
  return (
    <div className="space-y-4">
      <div className="rounded-xl border border-slate-800 bg-slate-950/70 p-4 text-xs text-slate-200">
        <strong className="text-sky-300">{t("Benzerlik Analizi:")}</strong> {fusion.similarity_notes}
      </div>
      <div className="overflow-x-auto rounded-xl border border-slate-800">
        <table className="w-full text-left text-xs">
          <thead className="bg-slate-950 text-slate-400">
            <tr>
              <th className="px-4 py-3">{t("Yetenek")}</th>
              {fusion.repos.map((r) => (
                <th key={r.full_name} className="px-4 py-3 text-slate-200">
                  {r.full_name}
                </th>
              ))}
            </tr>
          </thead>
          <tbody className="divide-y divide-slate-800">
            {fusion.feature_matrix.map((row, i) => (
              <tr key={i} className="hover:bg-slate-800/30">
                <td className="px-4 py-2.5 font-semibold text-slate-50">{row.capability}</td>
                {fusion.repos.map((_, j) => {
                  const c = row.coverage[j] ?? "-";
                  return (
                    <td key={j} className={`px-4 py-2.5 ${coverageClass(c)}`}>
                      {c}
                    </td>
                  );
                })}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
}

export function LicensesPanel({ fusion }: { fusion: FusionResult | null }) {
  if (!fusion) return <Empty>{t("Önce tuvalde bir sentez çalıştırın.")}</Empty>;
  return (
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
          {w.repos.length > 0 && <p className="mt-2 font-mono text-[11px] opacity-75">{w.repos.join(" · ")}</p>}
        </div>
      ))}
      <p className="text-[11px] text-slate-500">
        {t("Bu uyarılar GitHub'ın bildirdiği SPDX kimliğine dayanır ve hukuki tavsiye değildir.")}
      </p>
    </div>
  );
}

interface PrdProps {
  loading: boolean;
  markdown: string;
  onCopy: () => void;
  copied: boolean;
  onExport: () => void;
  exporting: boolean;
}

export function PrdPanel({ loading, markdown, onCopy, copied, onExport, exporting }: PrdProps) {
  const [raw, setRaw] = useState(false);
  if (loading)
    return (
      <div className="flex flex-col items-center justify-center gap-3 py-14 text-sm text-slate-300">
        <Loader2 className="h-6 w-6 animate-spin text-sky-400" />
        {t("Markdown PRD ve görev listesi hazırlanıyor...")}
      </div>
    );
  if (!markdown) return <Empty>{t("Tuvaldeki bir ürün fikrinden \"PRD Üret\" düğmesine tıklayın.")}</Empty>;
  return (
    <div className="space-y-3">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex rounded-lg border border-slate-700 p-0.5 text-[11px]">
          {[t("Görünüm"), t("Ham Markdown")].map((l, i) => (
            <button
              key={l}
              onClick={() => setRaw(i === 1)}
              className={`rounded-md px-2.5 py-1 ${raw === (i === 1) ? "bg-slate-700 text-slate-50" : "text-slate-400 hover:text-slate-50"}`}
            >
              {l}
            </button>
          ))}
        </div>
        <div className="flex gap-2">
          <button onClick={onCopy} className="flex items-center gap-1.5 rounded-lg border border-slate-700 bg-slate-800 px-3 py-1.5 text-xs text-slate-200 hover:bg-slate-700">
            {copied ? <Check className="h-3.5 w-3.5 text-emerald-400" /> : <Copy className="h-3.5 w-3.5" />}
            {copied ? t("Kopyalandı") : t("Kopyala")}
          </button>
          <button
            onClick={onExport}
            disabled={exporting}
            className="flex items-center gap-1.5 rounded-lg bg-sky-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-sky-500 disabled:opacity-50"
          >
            <FileDown className="h-3.5 w-3.5" /> {t(".md Olarak Kaydet")}
          </button>
        </div>
      </div>
      <div className="rounded-xl border border-slate-800 bg-slate-950 p-5">
        {raw ? (
          <pre className="whitespace-pre-wrap font-mono text-xs leading-relaxed text-slate-200">{markdown}</pre>
        ) : (
          <Markdown source={markdown} />
        )}
      </div>
    </div>
  );
}

export function LibraryPanel({
  repos,
  onAdd,
  onDelete,
}: {
  repos: SavedRepo[];
  onAdd: (url: string) => void;
  onDelete: (fullName: string) => void;
}) {
  if (repos.length === 0) return <Empty>{t("Henüz kaydedilmiş repo yok. Analiz edilen her repo buraya eklenir.")}</Empty>;
  return (
    <div className="grid gap-3 sm:grid-cols-2">
      {repos.map((r) => (
        <div key={r.full_name} className="rounded-xl border border-slate-800 bg-slate-950/70 p-4">
          <div className="flex items-center justify-between gap-2">
            <span className="truncate font-bold text-slate-50">{r.full_name}</span>
            <span className="shrink-0 rounded bg-slate-800 px-2 py-0.5 text-[10px] text-sky-300">{r.collection}</span>
          </div>
          <p className="mt-1 line-clamp-2 text-xs text-slate-400">{r.description || t("Açıklama yok.")}</p>
          <div className="mt-1 text-[11px] text-slate-500">
            {r.language} · ★ {r.stars.toLocaleString(locale())} · {r.license}
          </div>
          <div className="mt-3 flex items-center justify-between border-t border-slate-800 pt-2">
            <button onClick={() => onAdd(r.url)} className="text-xs font-semibold text-sky-400 hover:text-sky-300">
              {t("+ Tuvale Ekle")}
            </button>
            <DeleteButton label={t("{name} reposunu kütüphaneden sil", { name: r.full_name })} onConfirm={() => onDelete(r.full_name)} />
          </div>
        </div>
      ))}
    </div>
  );
}

export function parseFusion(f: SavedFusion): FusionResult | null {
  try {
    const v = JSON.parse(f.result_json);
    return Array.isArray(v?.repos) && Array.isArray(v?.ideas) ? (v as FusionResult) : null;
  } catch {
    return null;
  }
}

export function HistoryPanel({
  fusions,
  onLoadFusion,
  onOpenPrd,
  onDelete,
}: {
  fusions: SavedFusion[];
  onLoadFusion: (f: FusionResult) => void;
  onOpenPrd: (f: SavedFusion) => void;
  onDelete: (id: string) => void;
}) {
  if (fusions.length === 0) return <Empty>{t("Henüz kayıtlı füzyon yok.")}</Empty>;
  return (
    <div className="space-y-3">
      {fusions.map((f) => {
        const parsed = f.prd_markdown ? null : parseFusion(f);
        return (
          <div key={f.id} className="flex items-center justify-between gap-3 rounded-xl border border-slate-800 bg-slate-950/70 p-4">
            <div className="min-w-0">
              <div className="flex items-center gap-2">
                <span className={`rounded px-1.5 py-0.5 text-[10px] font-bold ${f.prd_markdown ? "bg-sky-500/15 text-sky-300" : "bg-violet-500/15 text-violet-300"}`}>
                  {f.prd_markdown ? "PRD" : t("FÜZYON")}
                </span>
                <span className="truncate font-bold text-slate-50">{f.title}</span>
              </div>
              <div className="mt-0.5 truncate text-[11px] text-slate-400">
                {f.repo_names.join(" + ")} · {new Date(f.created_at).toLocaleString(locale())}
              </div>
            </div>
            <div className="flex shrink-0 items-center gap-2">
              {f.prd_markdown ? (
                <button onClick={() => onOpenPrd(f)} className="rounded-lg bg-sky-600/20 px-3 py-1 text-xs text-sky-300 hover:bg-sky-600/30">
                  {t("PRD Aç")}
                </button>
              ) : parsed ? (
                <button onClick={() => onLoadFusion(parsed)} className="rounded-lg bg-violet-600/20 px-3 py-1 text-xs text-violet-200 hover:bg-violet-600/30">
                  {t("Tuvale Yükle")}
                </button>
              ) : null}
              <DeleteButton label={t("{name} kaydını sil", { name: f.title })} onConfirm={() => onDelete(f.id)} />
            </div>
          </div>
        );
      })}
    </div>
  );
}

export function AboutPanel({ onOpen, version }: { onOpen: (url: string) => void; version: string }) {
  const link = (url: string, label: string) => (
    <button onClick={() => onOpen(url)} className="inline-flex items-center gap-1 text-sky-400 hover:underline">
      {label} <ArrowUpRight className="h-3 w-3" />
    </button>
  );
  return (
    <div className="space-y-4 text-xs text-slate-300">
      <p>
        <strong>RepoFusion v{version}</strong> -{" "}
        {t(
          "Tauri v2 + Rust + SQLite ile geliştirilmiş, kurulum gerektirmeyen (portable) GitHub ürün sentez tuvali. Repoları analiz eder, kanıtları GitHub ağacında doğrular, lisans risklerini kural tabanlı kontrol eder ve seçilen fikirden PRD üretir."
        )}
      </p>
      <div className="space-y-2 rounded-xl border border-slate-800 bg-slate-950/80 p-4">
        <div className="font-bold text-slate-50">{t("Ürün sahibi: Umut Çelik")}</div>
        <div className="flex flex-wrap gap-4">
          {link("https://x.com/umutc6230", "X: x.com/umutc6230")}
          {link("https://github.com/umutc6230", "GitHub: github.com/umutc6230")}
        </div>
      </div>
      <p className="text-[11px] text-slate-500">
        {t("Verileriniz uygulamanın yanındaki data/ klasöründe, dışa aktarılan PRD'ler exports/ klasöründe tutulur.")}
      </p>
    </div>
  );
}
