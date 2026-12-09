# RepoFusion - DURUM

guncel: 2026-12-09
son arac: Claude Code (Opus 5.5)
dal: main -> origin https://github.com/umutc6230/repofusion (private)
asama: v0.2.0 - inceleme duzeltmeleri + yeni ozellikler + TR/EN + acik/koyu tema; portable teslim edildi
paketleme: portable (C:\Users\umuti\Desktop\Portable Programlar\RepoFusion\)

## Ne
GitHub repolarindan yeni urun tasarlama masaustu uygulamasi (Tauri v2 + Saf Rust + React/TypeScript + SQLite).
Hafif (~6 MB tek binary), cross-platform (Windows/macOS/Linux), OpenRouter + Ollama destekli.

## Calistir / Test
- Frontend dev: `npm run dev` (Vite 1420)
- Tauri dev: `npm run tauri dev`
- Build: `npm run build` (check-i18n + tsc + vite), `npm run tauri build -- --no-bundle`
- Rust test: `cargo test --manifest-path src-tauri/Cargo.toml` (22 gecti, 1 ignored canli)
- Canli: `REPOFUSION_DATA_DIR=... LIVE_LANG=en LIVE_OUT=x.json cargo test --lib live -- --ignored --nocapture`

## Son Oturum (2026-12-08/09)
- Inceleme bulgularinin tamami duzeltildi + 5 yeni ozellik (kanit dogrulama, akilli dosya secimi,
  gecmisten yukleme, PRD render/kaydet, ilerleme+iptal).
- Dil TR/EN: frontend `src/prefs.ts` t() (anahtar = Turkce metin) + `src/locales/en.json` (161 anahtar),
  `scripts/check-i18n.mjs` build'de (eksik/kullanilmayan anahtar, sarilmamis Turkce metin). Backend `i18n.rs`
  `tl!` makrosu + `set_ui_lang` komutu; AI cikti dili, PRD basliklari, zorluk/potansiyel/coverage ornekleri dile uyar.
- Tema: `[data-theme=light]` Tailwind renk degiskenlerini ters cevirir (index.css, deger tailwind paletinden);
  notr yuzeyde `text-slate-50`, `text-white` yalniz dolu renkli dugmede. Oto = sistem (matchMedia dinlenir).
- Header: dil (Oto/TR/EN) ve tema (Sistem/Acik/Koyu) dongusel dugmeler, localStorage `rf.lang`/`rf.theme`.
- Canli EN deneme: 28/28 kanit dogrulandi, Ingilizce fikir+PRD; PRD 4096'da yarim kaliyordu -> MIN_PRD_TOKENS 8192.
- README (EN, rozet, mermaid, 4 kombinasyon ekran goruntusu), LICENSE MIT, CONTRIBUTING, SECURITY, CHANGELOG.
- Portable exe kopyalandi, .bat ile acildi (PID 18788 acik birakildi), PrintWindow goruntusu 00-windows-app.png.

## Siradaki Adim
- [x] GitHub private repo olusturuldu + push (2026-12-09), About aciklamasi + 13 topic ayarli
- [x] Sosyal onizleme karti `docs/social-preview.png` (1280x640, codex-gorsel maskot + Edge headless render) push edildi
- [ ] Karti GitHub Settings -> Social preview alanina yukle (API yok; tarayicida GitHub oturumu gerekli).
      Dogrula: `gh api graphql -f query='{repository(owner:"umutc6230",name:"repofusion"){usesCustomOpenGraphImage}}'` -> true
- [ ] (Ops.) X paylasimi sorusu (push sonrasi)
Dogrulanmayan: macOS/Linux build, gercek Tauri penceresinde ilerleme event'i ve "Klasorde Goster" (explorer).
Bilincli atlanan: OpenRouter data_collection=deny (girdi public repo; ucretsiz modelleri kirar), mac/linux keyring.
Ekran goruntusu uretimi: scratchpad `mkshots.py` + `.playwright-mcp/shots-*.js` (gitignore), mock IPC gercek sonuctan.

## Dokunulmayacak Kararlar
- Saf Rust backend (Python sidecar yok - hafif ve cross-platform).
- Paketleme: portable (`data/` uygulama yaninda, goreli yollar).
- AI ayarlari standardi: OpenRouter varsayilan + Ollama/ozel OpenAI-uyumlu, anahtar istemciye gitmez.
- i18n: Turkce metin anahtar; yeni UI metni `t()` + en.json, backend metni `tl!`.
