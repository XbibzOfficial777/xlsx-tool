<p align="center">
  <img src="docs/assets/banner.png" alt="XlsxRefine AI" width="100%">
</p>

<h1 align="center">XlsxRefine AI</h1>

<p align="center"><strong>Bersihkan file Excel yang berantakan dengan rencana AI yang bisa kamu review sebelum diterapkan.</strong></p>

<p align="center"><a href="README.md">English</a> · Bahasa Indonesia</p>

---

XlsxRefine AI adalah aplikasi inspeksi, pembersihan, penataan ulang, dan pemformatan spreadsheet berbasis AI Agent. Bedanya dengan cleaner biasa: AI **tidak** menulis ulang tabelmu sebagai teks. Core Rust memprofilkan workbook, AI menyusun rencana transformasi terstruktur, kamu melihat diff per sel dalam mode dry-run, lalu engine menerapkannya secara deterministik dengan backup otomatis.

## Fitur

- **Profiler workbook mendalam** — mendeteksi banner judul, header multi-baris/merged, rentang data, footer total, tipe kolom, duplikat, baris/kolom kosong, dan error formula.
- **Deteksi tipe semantik** — angka, mata uang, tanggal (termasuk nama bulan Indonesia), nomor HP, NIK/kode dengan leading zero, email, boolean, formula, dan teks bebas.
- **Rencana AI yang bisa direview** — operasi terstruktur dengan preview diff, bukan penulisan ulang data oleh LLM.
- **Operasi pembersihan deterministik** — unmerge, normalisasi header, hapus baris/kolom kosong, bersihkan teks, standarisasi tanggal dan angka, jaga ID sebagai teks, isi nilai kosong, deduplikasi, perbaiki formula, dan styling tabel.
- **Empat provider AI** — OpenAI/Codex, Anthropic Claude, Agnes AI, dan OpenRouter.
- **Analitik token dan biaya** — tercatat lokal di SQLite, lengkap dengan konversi IDR.
- **Satu core, dua antarmuka** — CLI native Linux/macOS dan aplikasi Android Kotlin + Jetpack Compose lewat UniFFI.
- **Inspeksi offline** — perintah `inspect` tidak butuh API key dan tidak mengirim data ke mana pun.

## Mulai cepat

```bash
git clone https://github.com/XbibzOfficial777/xlsx-tool.git
cd xlsx-tool

# Inspeksi offline, tanpa API key
cargo run --release -p xlsxrefine-cli -- inspect file.xlsx

# Bersihkan dengan AI
export OPENROUTER_API_KEY="kunci-kamu"
cargo run --release -p xlsxrefine-cli -- clean file.xlsx \
  --provider openrouter \
  --prompt "Standarisasi tanggal, hapus duplikat, format header. Lindungi formula dan ID."

# Preview saja, tidak menulis file
cargo run --release -p xlsxrefine-cli -- clean file.xlsx --dry-run
```

## Contoh workbook sintetis

Folder [`examples/`](examples/README.md) berisi beberapa workbook kecil dengan
data sintetis, aman untuk demo dan test:

- `merged-sales-report.xlsx`: header multi-baris yang di-merge, campuran tanggal Indonesia/ISO, nilai `Rp` sebagai teks, baris duplikat, error formula, dan footer total.
- `inventory-keys.xlsx`: SKU berawalan nol, duplikat business key, dan kapitalisasi tidak konsisten.
- `attendance-dates.xlsx`: campuran tanggal Indonesia/ISO, NIK berawalan nol, error formula, dan footer total.

Highlight hasil `inspect` untuk setiap file ada di
[`examples/README.md`](examples/README.md).

## Android

```bash
cargo install cargo-ndk
./scripts/build-android-libs.sh
cd android && ./gradlew assembleDebug
```

## Kontribusi dan lisensi

Baca [CONTRIBUTING.md](CONTRIBUTING.md) sebelum mengirim pull request. Proyek ini berlisensi [MIT](LICENSE) © 2026 Xbibz Official.

Kalau tool ini membantumu, kasih ⭐ ya, biar makin banyak yang menemukan.
