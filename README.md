# RepoFusion

GitHub repolarindan yeni urun tasarlama studyosu. Ilgi duyulan repolari yerel bir kutuphanede toplar; kaynak kodu yapisini, ozelliklerini, mimarisini, bagimliliklarini ve lisans bilgilerini analiz ederek birlesimlerinden yeni urun fikirleri ve Markdown PRD uretir.

## Ozellikler

- **3+ Repo Fuzyonu:** GitHub repo URL'lerinden kanitli ozet (gercek dosya yollariyla), 3 yeni urun fikri ve secilen fikirden Markdown PRD + gorev listesi uretir.
- **Ozellik Matrisi & Benzerlik Analizi:** Repolarin ortak ve birbirini tamamlayan yeteneklerini tablo halinde karsilastirir.
- **Deterministik Lisans Uyari Motoru:** MIT, Apache-2.0, BSD, GPL-2.0/3.0, AGPL-3.0, LGPL/MPL ve lisanssiz repolari kural tabanli kontrol eder (or. AGPL SaaS uyarisi, GPL-2.0 + Apache-2.0 uyumsuzlugu).
- **Yerel Repo Kutuphanesi & Gecmis:** SQLite uzerinde koleksiyonlar, kaydedilmis repolar ve uretilmis PRD'ler.
- **AI Ayarlari (OpenRouter + Ollama + Ozel):** Tek OpenAI-uyumlu istemci; canli model listesi + 24 saat onbellek, ucretsiz model filtresi, baglanti testi ve sifreli anahtar saklama (Windows DPAPI).
- **Hafif & Cross-Platform:** Tauri v2 + Saf Rust + React (TypeScript). Windows, macOS ve Linux icin tek kod tabanindan yerel ikili (binary) uretir.

## Gelistirme

```bash
npm install
npm run tauri dev
```

### Testler

```bash
cargo test --manifest-path src-tauri/Cargo.toml
npm run build
```

### Portable Derleme

```bash
npm run tauri build
```

Derlenen ikili (`repofusion.exe` / `repofusion`) tum verilerini yanindaki `data/` klasorunde (`repofusion.db`, `secrets.bin`, `models-*.json`) saklar; kurulum veya yonetici izni gerektirmez.

## Urun Sahibi

- **Urun sahibi:** Umut Celik
- **X:** https://x.com/umutc6230
- **GitHub:** https://github.com/umutc6230
