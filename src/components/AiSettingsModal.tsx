import React, { useEffect, useMemo, useState } from "react";

const DEFAULT_MODEL = "openrouter/free";
const OLLAMA_URL = "http://127.0.0.1:11434/v1";
import { invoke } from "@tauri-apps/api/core";
import {
  AlertTriangle,
  CheckCircle2,
  KeyRound,
  RefreshCw,
  Search,
  Settings,
  ShieldAlert,
  Trash2,
  X,
  Zap,
} from "lucide-react";
import type { AiConfig, AiTestResult, KeyStatus, ModelInfo } from "../types";
import { locale, t } from "../prefs";

interface Props {
  onClose: () => void;
  onNotify: (msg: string, kind?: "ok" | "err") => void;
}

const providers = () => [
  { id: "openrouter", label: t("OpenRouter (Varsayılan)"), needsKey: true },
  { id: "ollama", label: t("Ollama (Yerel)"), needsKey: false },
  { id: "openai", label: "OpenAI", needsKey: true },
  { id: "deepseek", label: "DeepSeek", needsKey: true },
  { id: "groq", label: "Groq", needsKey: true },
  { id: "custom", label: t("Özel (OpenAI Uyumlu)"), needsKey: true },
];

export const AiSettingsModal: React.FC<Props> = ({ onClose, onNotify }) => {
  const [config, setConfig] = useState<AiConfig>({
    provider: "openrouter",
    model_id: DEFAULT_MODEL,
    custom_base_url: "",
    temperature: 0.4,
    max_tokens: 8192,
  });
  const [keyStatus, setKeyStatus] = useState<KeyStatus>({ has_key: false, source: "none" });
  const [ghStatus, setGhStatus] = useState<KeyStatus>({ has_key: false, source: "none" });
  const [newKey, setNewKey] = useState("");
  const [newGhKey, setNewGhKey] = useState("");
  const [confirmDeleteKey, setConfirmDeleteKey] = useState(false);

  const [models, setModels] = useState<ModelInfo[]>([]);
  const [modelsFetchedAt, setModelsFetchedAt] = useState("");
  const [modelsWarning, setModelsWarning] = useState<string | null>(null);
  const [loadingModels, setLoadingModels] = useState(false);
  const [search, setSearch] = useState("");
  const [onlyFree, setOnlyFree] = useState(false);
  const [showAdvanced, setShowAdvanced] = useState(false);

  const [testing, setTesting] = useState(false);
  const [testResult, setTestResult] = useState<AiTestResult | null>(null);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => e.key === "Escape" && onClose();
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  useEffect(() => {
    (async () => {
      try {
        const cfg = await invoke<AiConfig>("get_ai_config");
        setConfig(cfg);
        const ks = await invoke<KeyStatus>("get_key_status", { provider: cfg.provider });
        setKeyStatus(ks);
        const gh = await invoke<KeyStatus>("get_key_status", { provider: "github" });
        setGhStatus(gh);
        await loadModels(cfg, false);
      } catch (e) {
        onNotify(String(e), "err");
      }
    })();
  }, []);

  const loadModels = async (cfg: AiConfig, force: boolean): Promise<ModelInfo[]> => {
    setLoadingModels(true);
    try {
      const res = await invoke<{
        models: ModelInfo[];
        fetched_at: string;
        warning?: string | null;
      }>("fetch_ai_models", { config: cfg, forceRefresh: force });
      setModels(res.models);
      setModelsFetchedAt(res.fetched_at);
      setModelsWarning(res.warning ?? null);
      return res.models;
    } catch (e) {
      setModelsWarning(String(e));
      return [];
    } finally {
      setLoadingModels(false);
    }
  };

  const handleProviderChange = async (provider: string) => {
    const next: AiConfig = {
      ...config,
      provider,
      custom_base_url:
        provider === "ollama"
          ? OLLAMA_URL
          : provider === "custom" && config.custom_base_url === OLLAMA_URL
          ? ""
          : config.custom_base_url,
    };
    setConfig(next);
    setConfirmDeleteKey(false);
    setTestResult(null);
    try {
      const ks = await invoke<KeyStatus>("get_key_status", { provider });
      setKeyStatus(ks);
    } catch (e) {
      onNotify(String(e), "err");
    }
    const list = await loadModels(next, false);
    // Onceki saglayicinin modeli yeni saglayicida yoksa sessiz hata yerine onerilen modele gec.
    if (list.length > 0 && !list.some((m) => m.id === next.model_id)) {
      const pick =
        list.find((m) => m.id === DEFAULT_MODEL) ??
        list.find((m) => m.is_free && m.supports_structured) ??
        list.find((m) => m.supports_structured) ??
        list[0];
      setConfig((c) => ({ ...c, model_id: pick.id }));
      onNotify(t("Model \"{name}\" olarak değiştirildi (önceki model bu sağlayıcıda yok).", { name: pick.name }), "ok");
    }
  };

  const handleSaveKey = async () => {
    if (!newKey.trim()) return;
    try {
      const ks = await invoke<KeyStatus>("set_api_key", {
        provider: config.provider,
        key: newKey.trim(),
      });
      setKeyStatus(ks);
      setNewKey("");
      onNotify(ks.encrypted ? t("API anahtarı şifreli olarak kaydedildi.") : t("API anahtarı kaydedildi (bu platformda şifrelenmez)."), "ok");
    } catch (e) {
      onNotify(String(e), "err");
    }
  };

  const handleDeleteKey = async () => {
    try {
      const ks = await invoke<KeyStatus>("delete_api_key", { provider: config.provider });
      setKeyStatus(ks);
      setConfirmDeleteKey(false);
      onNotify(t("Kayıtlı API anahtarı silindi."), "ok");
    } catch (e) {
      onNotify(String(e), "err");
    }
  };

  const handleSaveGhKey = async () => {
    if (!newGhKey.trim()) return;
    try {
      const ks = await invoke<KeyStatus>("set_api_key", {
        provider: "github",
        key: newGhKey.trim(),
      });
      setGhStatus(ks);
      setNewGhKey("");
      onNotify(t("GitHub Token kaydedildi."), "ok");
    } catch (e) {
      onNotify(String(e), "err");
    }
  };

  const clamped = (): AiConfig => ({ ...config, max_tokens: Math.min(Math.max(config.max_tokens, 256), 65536) });

  const handleSaveConfig = async () => {
    setSaving(true);
    try {
      await invoke("save_ai_config", { config: clamped() });
      onNotify(t("AI ayarları kaydedildi."), "ok");
      onClose();
    } catch (e) {
      onNotify(String(e), "err");
    } finally {
      setSaving(false);
    }
  };

  const handleTest = async () => {
    setTesting(true);
    setTestResult(null);
    try {
      // Test, kaydedilmemis ayarlarla calisir; "Vazgec" gercekten vazgecer.
      const res = await invoke<AiTestResult>("test_ai_connection", { config: clamped() });
      setTestResult(res);
    } catch (e) {
      setTestResult({
        ok: false,
        message: String(e),
        elapsed_ms: 0,
      });
    } finally {
      setTesting(false);
    }
  };

  const filteredModels = useMemo(() => {
    const q = search.trim().toLowerCase();
    return models
      .filter((m) => (!onlyFree ? true : m.is_free))
      .filter(
        (m) =>
          !q ||
          m.name.toLowerCase().includes(q) ||
          m.id.toLowerCase().includes(q) ||
          m.provider.toLowerCase().includes(q)
      )
      .slice(0, 80);
  }, [models, search, onlyFree]);

  const currentProvider = providers().find((p) => p.id === config.provider);
  const selectedModel = models.find((m) => m.id === config.model_id);
  const fmtPrice = (v: number) => (v < 0 ? t("bilinmiyor") : v === 0 ? t("ücretsiz") : `$${v.toFixed(2)}`);

  return (
    <div className="overlay-backdrop fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-sm">
      <div className="flex max-h-[90vh] w-full max-w-2xl flex-col overflow-hidden rounded-2xl border border-slate-800 bg-slate-900 shadow-2xl">
        {/* Header */}
        <div className="flex items-center justify-between border-b border-slate-800 px-5 py-4">
          <div className="flex items-center gap-2.5">
            <Settings className="h-5 w-5 text-sky-400" />
            <h2 className="text-base font-semibold text-slate-50">{t("AI & GitHub Ayarları")}</h2>
          </div>
          <button
            onClick={onClose}
            aria-label={t("Kapat")}
            className="rounded-lg p-1.5 text-slate-400 hover:bg-slate-800 hover:text-slate-50"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        {/* Body */}
        <div className="flex-1 space-y-5 overflow-y-auto p-5 text-sm">
          {/* Provider */}
          <div>
            <label className="mb-1.5 block text-xs font-medium text-slate-400">{t("AI Sağlayıcı")}</label>
            <div className="grid grid-cols-2 gap-2 sm:grid-cols-3">
              {providers().map((p) => (
                <button
                  key={p.id}
                  onClick={() => handleProviderChange(p.id)}
                  className={`rounded-lg border px-3 py-2 text-left text-xs font-medium transition ${
                    config.provider === p.id
                      ? "border-sky-500 bg-sky-500/15 text-sky-300"
                      : "border-slate-800 bg-slate-950 text-slate-300 hover:border-slate-700"
                  }`}
                >
                  {p.label}
                </button>
              ))}
            </div>
          </div>

          {/* Custom / Ollama Base URL */}
          {(config.provider === "ollama" || config.provider === "custom") && (
            <div>
              <label className="mb-1 block text-xs font-medium text-slate-400">
                {t("Base URL (https:// veya yerel http://127.0.0.1:11434/v1)")}
              </label>
              <input
                type="text"
                value={config.custom_base_url ?? ""}
                onChange={(e) => setConfig({ ...config, custom_base_url: e.target.value })}
                placeholder="http://127.0.0.1:11434/v1"
                className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-slate-100 outline-none focus:border-sky-500"
              />
            </div>
          )}

          {/* API Key */}
          {currentProvider?.needsKey && (
            <div className="rounded-xl border border-slate-800 bg-slate-950/60 p-3.5">
              <div className="mb-2 flex items-center justify-between">
                <span className="flex items-center gap-1.5 text-xs font-medium text-slate-300">
                  <KeyRound className="h-3.5 w-3.5 text-amber-400" />
                  {t("API Anahtarı ({p})", { p: config.provider })}
                </span>
                {keyStatus.has_key ? (
                  <span className="rounded-full bg-emerald-500/15 px-2.5 py-0.5 text-[11px] text-emerald-300">
                    {keyStatus.masked} ({keyStatus.source === "env" ? t("ortam değişkeni") : keyStatus.encrypted ? t("şifreli kayıtlı") : t("kayıtlı, şifresiz")})
                  </span>
                ) : (
                  <span className="text-[11px] text-slate-500">{t("Kayıtlı anahtar yok")}</span>
                )}
              </div>
              <div className="flex gap-2">
                <input
                  type="password"
                  value={newKey}
                  onChange={(e) => setNewKey(e.target.value)}
                  aria-label={t("Yeni API anahtarı")}
                  placeholder={keyStatus.encrypted === false ? t("Yeni API anahtarı girin") : t("Yeni API anahtarı girin (şifreli saklanır)")}
                  className="flex-1 rounded-lg border border-slate-800 bg-slate-900 px-3 py-1.5 text-xs text-slate-100 outline-none focus:border-sky-500"
                />
                <button
                  onClick={handleSaveKey}
                  disabled={!newKey.trim()}
                  className="rounded-lg bg-sky-600 px-3 py-1.5 text-xs font-medium text-white hover:bg-sky-500 disabled:opacity-40"
                >
                  {t("Kaydet")}
                </button>
                {keyStatus.has_key && keyStatus.source === "stored" && (
                  !confirmDeleteKey ? (
                    <button
                      onClick={() => setConfirmDeleteKey(true)}
                      className="rounded-lg border border-rose-500/40 px-2.5 py-1.5 text-xs text-rose-300 hover:bg-rose-500/10"
                      title={t("Anahtarı sil")}
                      aria-label={t("Anahtarı sil")}
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                    </button>
                  ) : (
                    <button
                      onClick={handleDeleteKey}
                      className="rounded-lg bg-rose-600 px-2.5 py-1.5 text-xs font-medium text-white hover:bg-rose-500"
                    >
                      {t("Silmeyi Onayla")}
                    </button>
                  )
                )}
              </div>
              {keyStatus.encrypted === false && (
                <p className="mt-2 text-[11px] text-amber-300">
                  {t(
                    "Bu platformda anahtar yalnızca dosya izinleriyle korunur, şifrelenmez. Daha güvenli kullanım için anahtarı ortam değişkeni olarak verin (ör. OPENROUTER_API_KEY)."
                  )}
                </p>
              )}
            </div>
          )}

          {/* Model Picker */}
          <div className="space-y-2">
            <div className="flex items-center justify-between">
              <label className="text-xs font-medium text-slate-400">
                {t("Model Seçimi")} <span className="text-sky-400">({config.model_id})</span>
              </label>
              <button
                onClick={() => loadModels(config, true)}
                disabled={loadingModels}
                className="flex items-center gap-1 text-xs text-sky-400 hover:text-sky-300"
              >
                <RefreshCw className={`h-3.5 w-3.5 ${loadingModels ? "animate-spin" : ""}`} />
                {t("Yenile")}
              </button>
            </div>

            {modelsWarning && (
              <div className="flex items-center gap-2 rounded-lg border border-amber-500/30 bg-amber-500/10 px-3 py-2 text-xs text-amber-200">
                <ShieldAlert className="h-4 w-4 shrink-0" />
                <span>{modelsWarning}</span>
              </div>
            )}

            <div className="flex gap-2">
              <div className="relative flex-1">
                <Search className="pointer-events-none absolute left-2.5 top-2.5 h-3.5 w-3.5 text-slate-500" />
                <input
                  type="text"
                  value={search}
                  onChange={(e) => setSearch(e.target.value)}
                  aria-label={t("Model ara")}
                  placeholder={t("Model ara (ör. gemini, claude, qwen, free)...")}
                  className="w-full rounded-lg border border-slate-800 bg-slate-950 py-1.5 pl-8 pr-3 text-xs text-slate-100 outline-none focus:border-sky-500"
                />
              </div>
              <label className="flex cursor-pointer items-center gap-1.5 rounded-lg border border-slate-800 bg-slate-950 px-3 text-xs text-slate-300">
                <input
                  type="checkbox"
                  checked={onlyFree}
                  onChange={(e) => setOnlyFree(e.target.checked)}
                  className="accent-sky-500"
                />
                {t("Yalnız Ücretsiz")}
              </label>
            </div>

            <div className="max-h-44 overflow-y-auto rounded-xl border border-slate-800 bg-slate-950 divide-y divide-slate-800/70">
              {filteredModels.map((m) => {
                const selected = m.id === config.model_id;
                return (
                  <button
                    key={m.id}
                    onClick={() => setConfig({ ...config, model_id: m.id })}
                    className={`flex w-full items-center justify-between px-3 py-2 text-left text-xs transition ${
                      selected ? "bg-sky-500/15 text-sky-200" : "hover:bg-slate-900 text-slate-300"
                    }`}
                  >
                    <div className="min-w-0 pr-2">
                      <div className="truncate font-medium">{m.name}</div>
                      <div className="truncate text-[11px] text-slate-500">{m.id}</div>
                    </div>
                    <div className="flex shrink-0 items-center gap-2 text-[11px]">
                      <span className="text-slate-400">{Math.round(m.context_length / 1000)}K</span>
                      {m.is_free ? (
                        <span className="rounded bg-emerald-500/15 px-1.5 py-0.5 text-emerald-300">
                          {t("Ücretsiz")}
                        </span>
                      ) : m.prompt_price_per_m >= 0 ? (
                        <span className="text-slate-400">
                          ${m.prompt_price_per_m.toFixed(2)}/1M
                        </span>
                      ) : (
                        <span className="text-slate-500">{t("Dinamik")}</span>
                      )}
                    </div>
                  </button>
                );
              })}
              {filteredModels.length === 0 && (
                <div className="p-3 text-center text-xs text-slate-500">
                  {t("Eşleşen model bulunamadı. Aşağıdan elle ID girebilirsiniz.")}
                </div>
              )}
            </div>

            <input
              type="text"
              value={config.model_id}
              onChange={(e) => setConfig({ ...config, model_id: e.target.value })}
              aria-label="Model ID"
              placeholder={t("Manuel model ID (ör. qwen2.5-coder:7b)")}
              className="w-full rounded-lg border border-slate-800 bg-slate-950 px-3 py-1.5 text-xs text-slate-200 outline-none focus:border-sky-500"
            />
            {selectedModel ? (
              <div className="rounded-lg border border-slate-800 bg-slate-950/60 px-3 py-2 text-[11px] text-slate-400">
                <span className="font-semibold text-slate-200">{selectedModel.name}</span> · {t("Bağlam")}{" "}
                {Math.round(selectedModel.context_length / 1000)}K · {t("Girdi")} {fmtPrice(selectedModel.prompt_price_per_m)}/1M ·{" "}
                {t("Çıktı")} {fmtPrice(selectedModel.completion_price_per_m)}/1M ·{" "}
                {selectedModel.supports_structured ? t("JSON çıktı destekli") : t("JSON çıktı desteği yok")}
                {!selectedModel.supports_structured && (
                  <div className="mt-1 flex items-center gap-1 text-amber-300">
                    <AlertTriangle className="h-3 w-3" /> {t("Sentez JSON çıktı ister; bu modelle başarısız olabilir.")}
                  </div>
                )}
              </div>
            ) : (
              models.length > 0 &&
              !loadingModels && (
                <div className="flex items-center gap-1.5 rounded-lg border border-amber-500/30 bg-amber-500/10 px-3 py-2 text-[11px] text-amber-200">
                  <AlertTriangle className="h-3.5 w-3.5 shrink-0" />
                  {t("Seçili model sağlayıcının listesinde yok; kaldırılmış veya emekliye ayrılmış olabilir. Listeden bir model seçin.")}
                </div>
              )
            )}
            {modelsFetchedAt && (
              <div className="text-[11px] text-slate-500">
                {t("Liste güncelleme: {d}", { d: new Date(modelsFetchedAt).toLocaleString(locale()) })}
              </div>
            )}
          </div>

          {/* GitHub Token (Optional) */}
          <div className="rounded-xl border border-slate-800 bg-slate-950/60 p-3.5">
            <div className="mb-1.5 flex items-center justify-between">
              <span className="text-xs font-medium text-slate-300">
                {t("GitHub Personal Access Token (isteğe bağlı - yüksek hız limiti için)")}
              </span>
              {ghStatus.has_key && (
                <span className="rounded-full bg-emerald-500/15 px-2 py-0.5 text-[11px] text-emerald-300">
                  {ghStatus.masked}
                </span>
              )}
            </div>
            <div className="flex gap-2">
              <input
                type="password"
                value={newGhKey}
                onChange={(e) => setNewGhKey(e.target.value)}
                aria-label="GitHub token"
                placeholder={t("ghp_... (isteğe bağlı)")}
                className="flex-1 rounded-lg border border-slate-800 bg-slate-900 px-3 py-1.5 text-xs text-slate-100 outline-none focus:border-sky-500"
              />
              <button
                onClick={handleSaveGhKey}
                disabled={!newGhKey.trim()}
                className="rounded-lg bg-slate-700 px-3 py-1.5 text-xs font-medium text-slate-50 hover:bg-slate-600 disabled:opacity-40"
              >
                {t("Kaydet")}
              </button>
            </div>
          </div>

          {/* Advanced */}
          <div>
            <button
              onClick={() => setShowAdvanced(!showAdvanced)}
              className="text-xs font-medium text-slate-400 hover:text-slate-200"
            >
              {showAdvanced ? t("- Gelişmiş ayarları gizle") : t("+ Gelişmiş ayarlar (sıcaklık, max token)")}
            </button>
            {showAdvanced && (
              <div className="mt-2 grid grid-cols-2 gap-3 rounded-xl border border-slate-800 bg-slate-950/50 p-3">
                <div>
                  <label className="mb-1 block text-xs text-slate-400">
                    {t("Sıcaklık")} ({config.temperature})
                  </label>
                  <input
                    type="number"
                    step="0.1"
                    min="0"
                    max="2"
                    value={config.temperature}
                    aria-label={t("Sıcaklık")}
                    onChange={(e) => {
                      // 0 gecerli bir sicaklik; yalnizca bos/gecersiz girdi yok sayilir.
                      const v = parseFloat(e.target.value);
                      if (Number.isFinite(v)) setConfig({ ...config, temperature: Math.min(Math.max(v, 0), 2) });
                    }}
                    className="w-full rounded-lg border border-slate-800 bg-slate-900 px-2.5 py-1.5 text-xs text-slate-100"
                  />
                </div>
                <div>
                  <label className="mb-1 block text-xs text-slate-400">{t("Max Çıktı Token")}</label>
                  <input
                    type="number"
                    step="256"
                    min="256"
                    max="65536"
                    value={config.max_tokens}
                    aria-label={t("Max çıktı token")}
                    onChange={(e) => {
                      const v = parseInt(e.target.value, 10);
                      if (Number.isFinite(v)) setConfig({ ...config, max_tokens: v });
                    }}
                    // Yazarken degil, alandan cikinca sinirla: "4096" yazmak "4" adiminda bozulmasin.
                    onBlur={() =>
                      setConfig((c) => ({ ...c, max_tokens: Math.min(Math.max(c.max_tokens, 256), 65536) }))
                    }
                    className="w-full rounded-lg border border-slate-800 bg-slate-900 px-2.5 py-1.5 text-xs text-slate-100"
                  />
                </div>
              </div>
            )}
          </div>

          {/* Test Result */}
          {testResult && (
            <div
              className={`rounded-xl border p-3 text-xs ${
                testResult.ok
                  ? "border-emerald-500/40 bg-emerald-500/10 text-emerald-200"
                  : "border-rose-500/40 bg-rose-500/10 text-rose-200"
              }`}
            >
              <div className="flex items-center gap-1.5 font-medium">
                {testResult.ok ? <CheckCircle2 className="h-4 w-4 shrink-0" /> : <AlertTriangle className="h-4 w-4 shrink-0" />}
                {testResult.message} ({testResult.elapsed_ms} ms)
              </div>
              {testResult.ok && (
                <div className="mt-1 text-[11px] opacity-85">
                  {t("Token: {in} giriş / {out} çıktı", { in: testResult.prompt_tokens ?? "?", out: testResult.completion_tokens ?? "?" })}
                  {testResult.cost_usd != null ? t(" | Maliyet: {c}", { c: `$${testResult.cost_usd.toFixed(6)}` }) : ""}
                  {testResult.finish_reason ? t(" | Bitiş: {r}", { r: testResult.finish_reason }) : ""}
                </div>
              )}
            </div>
          )}
        </div>

        {/* Footer */}
        <div className="flex items-center justify-between border-t border-slate-800 px-5 py-3.5">
          <button
            onClick={handleTest}
            disabled={testing}
            className="flex items-center gap-1.5 rounded-lg border border-slate-700 bg-slate-800 px-3.5 py-2 text-xs font-medium text-slate-200 hover:bg-slate-700 disabled:opacity-50"
          >
            <Zap className="h-3.5 w-3.5 text-amber-400" />
            {testing ? t("Test ediliyor...") : t("Bağlantıyı Test Et")}
          </button>
          <div className="flex gap-2">
            <button
              onClick={onClose}
              className="rounded-lg px-3.5 py-2 text-xs text-slate-400 hover:text-slate-50"
            >
              {t("Vazgeç")}
            </button>
            <button
              onClick={handleSaveConfig}
              disabled={saving}
              className="rounded-lg bg-sky-600 px-4 py-2 text-xs font-semibold text-white hover:bg-sky-500 disabled:opacity-50"
            >
              {saving ? t("Kaydediliyor...") : t("Ayarları Kaydet")}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
};
