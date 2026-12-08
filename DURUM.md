# RepoFusion - DURUM

guncel: 2026-12-08
son arac: Claude Code (Opus 5.5)
dal: master (HENUZ HIC COMMIT YOK, remote yok)
asama: MVP iskeleti + portable teslim; detayli inceleme yapildi, P1 duzeltmeleri bekliyor
paketleme: portable (C:\Users\umuti\Desktop\Portable Programlar\RepoFusion\)

## Ne
GitHub repolarindan yeni urun tasarlama masaustu uygulamasi (Tauri v2 + Saf Rust + React/TypeScript + SQLite).
Hafif (5.74 MB tek binary), cross-platform (Windows/macOS/Linux), OpenRouter + Ollama destekli.

## Calistir / Test
- Frontend dev: `npm run dev`
- Tauri dev: `npm run tauri dev`
- Rust test: `cargo test --manifest-path src-tauri/Cargo.toml` (9/9 gecti)
- Build: `npm run tauri build`

## Asama Checklist
- [x] Ortam kontrolu (rustc 1.90, node 26, gh 2.88)
- [x] Proje iskeleti, DURUM/AGENTS/CLAUDE, package.json, Cargo.toml
- [x] Rust backend: SQLite, GitHub API, lisans motoru, AI istemci (OpenRouter+Ollama), DPAPI/secrets
- [x] React UI: 3 repo girisi, kanitli ozet, ozellik matrisi, lisans uyarilari, 3 fikir, PRD, kutuphane, AI ayarlari
- [x] Rust birim testleri (9/9 gecti) + frontend build (0 hata)
- [x] Portable paketleme ve C:\Users\umuti\Desktop\Portable Programlar\RepoFusion\ teslimi (5.74 MB, acilis ve DB dogrulandi)

## Son Oturum
2026-12-08 detayli inceleme (kod degismedi). Testler 9/9, build temiz, clippy 4 uyari.
Bulgular: varsayilan model (gemini-2.0-flash-exp:free) canli listede yok; portable DB'de hic fuzyon yok
(uctan uca hic calismamis); key_files ilk 120 alfabetik dosya (.github vb.) -> kanit kalitesi dusuk;
evidence_path dogrulanmiyor; gecmis fuzyon tekrar acilamiyor; macOS/Linux'ta anahtar base64 (sifresiz);
kablolar dugumlerle hizasiz, 960px'te sag sutun tasiyor; "Lisans: Uyumlu" rozeti medium uyarida da yesil;
sicaklik 0 girilince 0.4 oluyor; Hakkinda linkleri Tauri'de acilmiyor olabilir (opener plugin yok).

## Siradaki Adim (2026-12-08 "tumunu duzelt + yeni ozellikler" plani)
- [x] Ilk commit (main, a74d305). Remote/private repo henuz yok.
- [x] B1 ai.rs: varsayilan model `openrouter/free`, max_tokens 8192, bos yanit hatasi, idea id tekillestirme,
      matris hizalama, evidence `verified` alani, prompt-injection notu, parse fonksiyonu ayri + test
- [x] B2 github.rs: akilli key_files secimi (gurultu filtre + oncelik), README temizleme, shorthand dogrulama, 403/429 ayrimi
- [x] B3 lib.rs: ilerleme event'i (`fusion-progress`) + iptal (`cancel_fusion`), `open_external`, `export_prd`, init_db hatasi
- [x] B4 license.rs blessing/public domain; secrets.rs bozuk dosyayi .bak'a al + `encrypted` bayragi (mac/linux base64 uyarisi)
- [x] B5 CSP, thiserror kaldir, clippy temiz, db user_version, REPOFUSION_DATA_DIR override + db testi (aab724a, 21 test, clippy 0)
- [x] F1 Turkce karakterler, kablolar DOM'dan, 960px responsive, lisans rozeti 3 durum, maliyet rozeti
- [x] F2 gecmisten tuvale yukle, PRD markdown render + dosyaya aktar, ilerleme/iptal UI, silme onayi, toast
- [x] F3 AI ayarlari: sicaklik 0 bug, saglayici degisince model, "listede yok"/"structured yok" uyarisi, Test kaydetmesin
- [ ] V gorsel kontrol (1280 + 960), canli deneme (ucretsiz model), portable build + teslim + acilis
- [ ] D README (rozet + ekran goruntusu), DURUM, commit
Bilincli atlanan: OpenRouter data_collection=deny (girdi public repo; ucretsiz modelleri kirar), mac/linux keyring (dis paket + test edilemez).

## Dokunulmayacak Kararlar
- Saf Rust backend (Python sidecar yok - hafif ve cross-platform).
- Paketleme: portable (`data/` uygulama yaninda, goreli yollar).
- AI ayarlari standardi: OpenRouter varsayilan + Ollama/ozel OpenAI-uyumlu, anahtar istemciye gitmez.
