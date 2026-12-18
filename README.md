# Scriptorium

Jurnal harian surat medieval. Offline, lokal, tanpa akun, tanpa telemetri.
Ditulis ulang ke **Rust (Tauri 2)** — back end Rust + SQLite, antarmuka tetap
HTML/CSS yang sama.

## Jalankan

```powershell
npm install
npm run dev
```

Build installer/portable Windows:

```powershell
npm run build
```

Hasil ada di `src-tauri/target/release/bundle/`. Tanpa code signing — Windows
SmartScreen akan memperingatkan "publisher tidak dikenal" (wajar untuk MVP).

Uji:

```powershell
npm test
```

## Arsitektur

```
ui/index.html             UI + lapisan store (browser / IPC)
ui/assets/fonts/          font OFL lokal (Cinzel, Cinzel Decorative, EB Garamond)
src-tauri/src/main.rs     jendela, resolusi folder data, pasang DB
src-tauri/src/api.rs      satu command IPC `api(channel, args)` → dispatch
src-tauri/src/db.rs       SQLite via rusqlite (bundled), skema, query, unit test
src-tauri/tauri.conf.json jendela, CSP, ikon, bundel NSIS
```

Renderer tidak pernah menyentuh file system. Semua lewat `window.api` yang
dibangun kecil di `<head>` `ui/index.html` dari `__TAURI__.core.invoke`
(`withGlobalTauri: true`). CSP ketat, `connect-src 'none'`.

Database: **`rusqlite` dengan fitur `bundled`** (SQLite 3 dirakit dari sumber,
termasuk FTS5). Tidak perlu modul native terpisah.

Lokasi data:
- Normal: `%APPDATA%\com.scriptorium.app\scriptorium.db`
- Portable: env `PORTABLE_EXECUTABLE_DIR` atau file `portable.flag` di samping
  `.exe` → folder `data\` di sebelahnya

Mode WAL + `synchronous = NORMAL`. Skema: PRD §8.5 (`codices`, `entries`,
`entry_revisions`, `tags`, `entry_tags`, `attachments`, `settings`,
`achievements`, `entries_fts`).

`ui/index.html` juga bisa dibuka langsung di browser. Mode itu memakai data
contoh di memori (tidak disimpan) — berguna untuk prototipe UI.

## Animasi di PC lemah

Tiga lapis:

1. **`prefers-reduced-motion` / hardwareConcurrency ≤ 2 / deviceMemory ≤ 2 GB**
   → langsung tier `low`.
2. **Pengukuran 80 frame saat startup**: frame lambat → tier `low`/`mid` otomatis.
3. **Toggle "Kurangi animasi"** di pengaturan (tersimpan di DB).

Tier `low`: debu emas dimatikan, `mix-blend-mode` tekstur kertas diganti `normal`,
sapuan emas/pendaran dimatikan, animasi masuk halaman dimatikan. Tier `mid`: debu
dibatasi 6 partikel. Semua animasi dijeda saat jendela tidak terlihat.

Tekstur dan bayangan ada di elemen statis (bukan di dalam kontainer scroll), jadi
tidak menggambar ulang saat scroll.

## Yang belum masuk (milestone berikutnya)

TipTap, tray + pengingat, enkripsi Peti Terkunci, backup `.scrp`, ekspor PDF/MD,
lintasan Surat Terkubur terhadap jam sistem, lampiran, tsconfig + React.
