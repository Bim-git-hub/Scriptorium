# Scriptorium

Jurnal harian surat medieval. Offline, lokal, tanpa akun, tanpa telemetri.

## Jalankan

```powershell
npm install
npm start
```

Build installer/portable Windows:

```powershell
npm run dist
```

Hasil ada di `release/`. Tanpa code signing — Windows SmartScreen akan memperingatkan
"publisher tidak dikenal" (wajar untuk MVP).

## Arsitektur (M0)

```
index.html              UI + lapisan store (browser / IPC)
src/main/index.js       jendela, keamanan, IPC
src/main/db.js          SQLite, skema, query
src/preload/index.js    contextBridge → window.api
assets/fonts/           font OFL lokal (Cinzel, Cinzel Decorative, EB Garamond)
```

Renderer tidak pernah menyentuh file system. Semua lewat `window.api` yang diekspos
preload. `contextIsolation: true`, `nodeIntegration: false`, `sandbox: true`, CSP ketat,
semua permintaan jaringan diblokir di `session.webRequest`.

Database: **`node:sqlite`** bawaan Electron 45 (SQLite 3.54 + FTS5). Tidak ada
`better-sqlite3`, tidak ada `electron-rebuild`, tidak ada modul native. Ini mengikuti
mitigasi risiko #1 di PRD §14.

Lokasi data:
- Normal: `%APPDATA%\Scriptorium\scriptorium.db`
- Portable: `PORTABLE_EXECUTABLE_DIR` (di-set electron-builder) atau file
  `portable.flag` di samping `.exe` → folder `data\` di sebelahnya

Mode WAL + `synchronous = NORMAL`. Skema: PRD §8.5 (`codices`, `entries`,
`entry_revisions`, `tags`, `entry_tags`, `attachments`, `settings`, `achievements`,
`entries_fts`).

`index.html` juga bisa dibuka langsung di browser. Mode itu memakai data contoh di
memori (tidak disimpan) — berguna untuk prototipe UI.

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
