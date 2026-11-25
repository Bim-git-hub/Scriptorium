# PRD — Scriptorium

*Aplikasi Catatan Harian Bergaya Surat Medieval untuk Windows (Electron, Offline)*

Versi 1.0 · 25 November 2026 · Status: Draft untuk review

## 1. Ringkasan Produk

Scriptorium adalah aplikasi desktop Windows untuk menulis catatan harian dalam bentuk **surat di atas lembaran perkamen**. Setiap hari pengguna menulis surat untuk dirinya sendiri, lalu menutupnya dengan **segel lilin**. Seluruh data tersimpan lokal di komputer, tanpa akun, tanpa internet, tanpa telemetri. Aplikasi dibangun dengan Electron dan dikemas menjadi file `.exe` (installer dan versi portable).

**Nama kerja:** Scriptorium (ruang juru tulis naskah di biara abad pertengahan). Alternatif: Perkamen, Tinta Senja, Gulungan Harian.

**Tagline:** “Setiap hari, satu surat untuk dirimu sendiri.”

## 2. Latar Belakang dan Tujuan

**Masalah.** Aplikasi jurnal modern terasa seperti formulir sehingga sulit dijadikan kebiasaan. Banyak orang juga ragu menulis hal pribadi di aplikasi berbasis cloud.

**Tujuan produk**

1. Membuat menulis harian terasa seperti ritual: membuka gulungan, menulis surat, menyegelnya.
2. Menjamin privasi penuh: 100% offline, data di tangan pengguna, bisa dienkripsi.
3. Menyediakan fitur jurnal yang lengkap (pencarian, kalender, tag, lampiran, backup, ekspor) dengan estetika medieval yang konsisten.
4. Distribusi sederhana: satu file `.exe` tanpa instalasi tambahan.

**Bukan tujuan (v1)**

- Sinkronisasi cloud, akun pengguna, atau kolaborasi.
- Aplikasi mobile atau web.
- Fitur AI atau analisis berbasis server.
- Dukungan macOS/Linux (arsitektur dibuat agar mudah ditambahkan nanti).

## 3. Target Pengguna

| Persona | Kebutuhan | Yang dicari |
| --- | --- | --- |
| **Penulis Jurnal Reflektif** (20–40 th) | Rutinitas menulis, refleksi diri | Ritual yang menyenangkan, streak, pengingat |
| **Penggemar Fantasi/Sejarah/Game RPG** | Suasana imersif | Estetika medieval otentik, suara, animasi |
| **Pengguna yang Peduli Privasi** | Data tidak keluar dari PC | Offline, kunci sandi, enkripsi, backup lokal |

## 4. Konsep Desain: Metafora Medieval

Setiap fungsi aplikasi diberi padanan medieval agar pengalaman terasa utuh.

| Fungsi modern | Metafora di aplikasi |
| --- | --- |
| Entri harian | **Surat** di atas perkamen |
| Jurnal / notebook | **Kodeks** (buku) atau **Gulungan** |
| Simpan / kunci entri | **Segel lilin** |
| Kunci aplikasi | **Peti Terkunci** |
| Pencarian | **Mencari di Perpustakaan** |
| Kalender | **Almanak** |
| Tag | **Cap / Lambang** |
| Mood | **Empat Humor** (Sanguinis, Koleris, Melankolis, Flegmatis) |
| Pengingat | **Merpati Pembawa Pesan** |
| Backup | **Menyalin Naskah** |
| Streak | **Rantai Tinta** |
| Time capsule | **Surat Terkubur** |
| Pengaturan | **Meja Juru Tulis** |
| Statistik | **Catatan Pustakawan** |

**Contoh struktur surat (otomatis disediakan, bisa diedit)**

- Kepala surat: tempat dan tanggal, mis. “Ditulis di Kota Makassar, pada hari Rabu, 25 November, Anno Domini MMXXVI”.
- Salam pembuka: “Kepada Diriku yang Terhormat,”
- Isi surat: tempat pengguna menulis bebas.
- Salam penutup: “Dengan hormat dan tinta yang setia,”
- Tanda tangan pengguna dan segel lilin.

## 5. Fitur Lengkap

Prioritas: **P0** = wajib ada di rilis pertama, **P1** = penting, rilis 1.1, **P2** = pemanis, rilis berikutnya.

### 5.1 Menulis Surat (Inti)

| ID | Fitur | Deskripsi | Prio |
| --- | --- | --- | --- |
| F-01 | Lembar surat | Editor teks di atas perkamen dengan tepi sobek, tekstur kertas, dan bayangan lembut | P0 |
| F-02 | Kepala surat otomatis | Lokasi, hari, tanggal Masehi, tahun Romawi, bisa diedit dan dimatikan | P0 |
| F-03 | Salam pembuka dan penutup | Pustaka frasa (pilih atau acak), bisa ditambah sendiri | P0 |
| F-04 | Rich text bertema | Tebal (“tinta tebal”), miring, judul bab, daftar, kutipan, coretan, garis pemisah ornamen | P0 |
| F-05 | Huruf awal iluminasi | Drop cap besar berornamen pada huruf pertama paragraf pertama | P1 |
| F-06 | Warna tinta | Hitam jelaga, merah cinnabar, biru lapis lazuli, cokelat sepia, hijau verdigris | P1 |
| F-07 | Pilihan huruf | Blackletter, Uncial, serif klasik, dan tulisan tangan; semua font dibundel offline | P0 |
| F-08 | Autosave | Simpan draf otomatis tiap beberapa detik dan saat aplikasi ditutup; nol kehilangan data | P0 |
| F-09 | Riwayat revisi | Setiap draf tersimpan sebagai versi, bisa dibandingkan dan dipulihkan | P1 |
| F-10 | Mode fokus | Menyembunyikan semua UI, hanya perkamen dan lilin | P1 |
| F-11 | Marginalia | Catatan kecil di pinggir surat, seperti coretan biarawan | P1 |
| F-12 | Lampiran gambar | Tempel gambar dari file atau clipboard sebagai “lukisan”, disimpan lokal | P1 |
| F-13 | Sketsa tinta | Kanvas gambar sederhana (pena, penghapus) yang bisa disisipkan ke surat | P2 |
| F-14 | Animasi pena bulu | Teks tampak ditulis, ada suara goresan pena (bisa dimatikan) | P2 |
| F-15 | Penghitung kata | Jumlah kata dan target harian (“Satu halaman hari ini”) | P1 |

### 5.2 Menyegel dan Mengarsipkan

| ID | Fitur | Deskripsi | Prio |
| --- | --- | --- | --- |
| F-20 | Segel lilin | Tombol “Segel Surat” menjalankan animasi lilin menetes dan stempel; surat berstatus **Tersegel** (hanya baca) | P0 |
| F-21 | Buka segel | Surat tersegel bisa dibuka kembali untuk diedit dengan konfirmasi, dicatat di riwayat | P0 |
| F-22 | Lambang pribadi | Pengguna memilih monogram dan warna segel (merah, hijau, biru, hitam, emas) | P1 |
| F-23 | Surat Terkubur (time capsule) | Surat disegel sampai tanggal tertentu, isinya tidak bisa dibuka sebelum waktunya | P1 |
| F-24 | Kodeks (multi-jurnal) | Beberapa buku terpisah, mis. “Kodeks Pribadi”, “Kodeks Kerja”, “Kodeks Mimpi” | P0 |
| F-25 | Favorit | Menandai surat penting dengan pita merah | P1 |
| F-26 | Tempat sampah | Surat yang dihapus masuk “Perapian” selama 30 hari sebelum hilang permanen | P0 |

### 5.3 Menjelajah dan Mencari

| ID | Fitur | Deskripsi | Prio |
| --- | --- | --- | --- |
| F-30 | Rak Arsip | Daftar surat bergaya gulungan bertumpuk, urut tanggal, tampilan daftar atau kartu | P0 |
| F-31 | Almanak | Kalender bulanan, tiap hari yang ada suratnya diberi tanda segel; klik untuk membuka | P0 |
| F-32 | Pencarian teks penuh | Cari isi, judul, tag, dan rentang tanggal dengan cepat | P0 |
| F-33 | Cap (tag) | Beri tag berlambang pada surat, filter berdasarkan tag | P0 |
| F-34 | Empat Humor | Pilih suasana hati harian dan lihat grafiknya dari waktu ke waktu | P1 |
| F-35 | “Pada hari ini” | Menampilkan surat dari tanggal yang sama di tahun-tahun lalu | P1 |
| F-36 | Peta Rantai Tinta | Heatmap tahunan gaya tinta untuk konsistensi menulis | P1 |
| F-37 | Surat acak | “Ambil surat dari masa lalu” untuk nostalgia | P2 |

### 5.4 Kebiasaan dan Pengingat

| ID | Fitur | Deskripsi | Prio |
| --- | --- | --- | --- |
| F-40 | Merpati Pembawa Pesan | Notifikasi Windows pada jam pilihan pengguna dengan teks bertema | P0 |
| F-41 | Rantai Tinta | Hitungan hari berturut-turut menulis, rekor terpanjang | P1 |
| F-42 | Gelar Kehormatan | Pencapaian opsional berdasarkan jumlah surat/streak: Juru Tulis → Pustakawan → Kesatria → Baron → Adipati | P2 |
| F-43 | Template surat | Surat Syukur, Surat Penyesalan, Titah Kerajaan (rencana harian), Kronik Perjalanan, Surat untuk Diri 10 Tahun Lagi | P1 |
| F-44 | Prompt harian | Pertanyaan pemantik refleksi bergaya medieval (“Apa yang menerangi harimu, wahai pengembara?”) | P2 |

### 5.5 Privasi dan Keamanan

| ID | Fitur | Deskripsi | Prio |
| --- | --- | --- | --- |
| F-50 | Peti Terkunci | Kunci aplikasi dengan sandi atau PIN saat dibuka | P0 |
| F-51 | Enkripsi data | Isi surat dan lampiran dienkripsi AES-256-GCM jika Peti Terkunci aktif | P0 |
| F-52 | Kunci otomatis | Terkunci setelah idle X menit atau saat layar terkunci | P1 |
| F-53 | Kode pemulihan | Kode pemulihan sekali tampil saat sandi dibuat; sandi hilang tanpa kode berarti data tidak dapat dipulihkan | P0 |
| F-54 | Mode layar bersih | Judul jendela dan pratinjau taskbar disamarkan saat terkunci | P2 |

### 5.6 Backup, Ekspor, dan Impor

| ID | Fitur | Deskripsi | Prio |
| --- | --- | --- | --- |
| F-60 | Menyalin Naskah (backup) | Ekspor seluruh data ke satu file `.scrp` (ZIP berisi database dan lampiran), terenkripsi jika Peti aktif | P0 |
| F-61 | Backup otomatis | Jadwal harian/mingguan ke folder pilihan (mis. flashdisk), simpan N salinan terakhir | P1 |
| F-62 | Pulihkan | Impor file `.scrp` (gabung atau timpa) | P0 |
| F-63 | Ekspor surat | PDF bergaya perkamen, Markdown, teks polos, dan HTML | P0 |
| F-64 | Cetak | Cetak surat dengan tema perkamen atau mode hemat tinta | P1 |
| F-65 | Impor | Impor file Markdown/teks sebagai surat | P2 |

### 5.7 Suasana dan Personalisasi

| ID | Fitur | Deskripsi | Prio |
| --- | --- | --- | --- |
| F-70 | Tema | Perkamen Klasik, Vellum Pucat, Kerajaan (merah-emas), dan Cahaya Lilin (mode gelap) | P0 |
| F-71 | Cahaya Lilin | Mode gelap dengan cahaya api berkedip lembut di sekitar kertas | P1 |
| F-72 | Suara ambien | Api unggun, hujan di jendela batu, lonceng biara; volume dan on/off | P2 |
| F-73 | Tekstur dan efek | Intensitas tekstur kertas, noda, dan animasi bisa dikurangi | P1 |
| F-74 | Bahasa | Indonesia dan Inggris | P1 |
| F-75 | Aksesibilitas | Mode Mudah Dibaca (tanpa tekstur, kontras tinggi), ukuran font, hormati “reduce motion” | P0 |
| F-76 | Pintasan keyboard | Surat baru, segel, cari, almanak, mode fokus | P0 |

### 5.8 Perilaku Aplikasi Desktop

| ID | Fitur | Deskripsi | Prio |
| --- | --- | --- | --- |
| F-80 | Satu instance | Membuka aplikasi kedua akan memfokuskan jendela yang sudah ada | P0 |
| F-81 | System tray | Tetap berjalan di tray agar pengingat tetap aktif | P1 |
| F-82 | Mulai bersama Windows | Opsional, default mati | P1 |
| F-83 | Menu dan jendela | Title bar kustom bertema, bisa dimaksimalkan, ingat ukuran dan posisi | P0 |
| F-84 | Asosiasi file | Klik dua kali file `.scrp` untuk memulihkan backup | P2 |

## 6. Alur Pengguna Utama

1. **Pertama kali buka:** layar sambutan berupa gulungan terbuka → pilih nama, lambang segel, tema, opsi Peti Terkunci → tampilkan kode pemulihan → masuk ke Meja Utama.
2. **Menulis harian:** Meja Utama → “Gulung Surat Baru” → kepala surat terisi otomatis → tulis → pilih humor dan cap → “Segel Surat” → animasi segel → kembali ke Rak Arsip.
3. **Membaca masa lalu:** Almanak → pilih tanggal → surat terbuka dalam mode baca.
4. **Mencari:** `Ctrl+K` → ketik kata → hasil dengan sorotan kata.
5. **Backup:** Meja Juru Tulis → Menyalin Naskah → pilih lokasi → selesai.

## 7. Desain UI/UX

### 7.1 Tata Letak

```
+--------------------------------------------------------------+
| Title bar kustom           Scriptorium            _  []  X   |
+------------+-------------------------------------------------+
| Menu kiri  |                                                 |
| (ikon      |        +-----------------------------+          |
| ornamen)   |        |  Ditulis di Makassar,       |          |
|            |        |  Rabu, 25 November MMXXVI   |          |
| Meja Utama |        |                             |          |
| Surat Baru |        |  Kepada Diriku yang         |          |
| Rak Arsip  |        |  Terhormat,                 |          |
| Almanak    |        |                             |          |
| Pencarian  |        |  Hari ini ...               |          |
| Kodeks     |        |                             |          |
| Cap        |        |  Dengan hormat,   (segel)   |          |
| Catatan    |        +-----------------------------+          |
| Meja Juru  |   [Humor] [Cap] [Lampiran]  [Segel Surat]       |
+------------+-------------------------------------------------+
```

### 7.2 Gaya Visual

- **Palet:** perkamen krem `#E8D5A8`, kuning tua `#C9A66B`, cokelat sepia `#6B4423`, tinta jelaga `#2B1D12`, merah segel `#8B1A1A`, emas `#B8923A`.
- **Tipografi:** judul dengan blackletter/uncial (mis. UnifrakturMaguntia, Uncial Antiqua, Cinzel Decorative); isi dengan serif klasik yang mudah dibaca (mis. IM Fell, EB Garamond). Semua font disertakan di dalam aplikasi (offline).
- **Ornamen:** border sulur, huruf iluminasi, pemisah fleur-de-lis, pita bookmark.
- **Animasi:** gulungan membuka, segel menetes, halaman bergeser; semua dapat dikurangi atau dimatikan.
- **Lencana dan ikon:** satu set ikon bertema (pena bulu, tinta, lilin, kunci besi, gulungan).

### 7.3 Panduan Aset Perkamen

Gambar perkamen yang dilampirkan dipakai sebagai referensi visual. Sebelum dipakai sebagai aset:

- Hapus latar putih dan bayangannya, ekspor sebagai PNG/WebP transparan (tepi sobek dipertahankan).
- Buat tekstur bagian tengah yang **seamless** (mis. 1024×1024) agar lembar surat bisa memanjang sesuai panjang tulisan tanpa meregang.
- Pisahkan tepi atas, bawah, kiri, dan kanan sebagai `border-image`, atau hasilkan tepi sobek secara dinamis dengan filter SVG (feTurbulence + feDisplacementMap).
- Gulungan di pojok kanan bawah dipakai sebagai elemen dekoratif tombol “Halaman Berikutnya / Surat Berikutnya”.
- Pastikan lisensi gambar jelas; jika ragu, buat ulang tekstur sendiri atau pakai aset bebas lisensi.

### 7.4 Contoh Microcopy

| Elemen | Teks |
| --- | --- |
| Tombol surat baru | Gulung Surat Baru |
| Tombol simpan | Segel Surat |
| Konfirmasi hapus | Surat ini akan dilempar ke perapian. Yakin, wahai pengembara? |
| Kalender kosong | Belum ada tinta pada hari ini. |
| Pencarian kosong | Rak-rak perpustakaan tak menyimpan apa pun dengan kata itu. |
| Pengingat | Sang merpati tiba membawa kabar: waktunya menulis surat harianmu. |
| Sandi salah | Gembok besi itu tak bergeming. Coba lagi. |

## 8. Arsitektur Teknis

### 8.1 Tumpukan Teknologi

| Lapisan | Pilihan |
| --- | --- |
| Shell desktop | Electron (versi stabil terbaru), target Windows 10/11 x64 |
| Bahasa | TypeScript |
| UI | React + Vite, CSS Modules atau Tailwind, Framer Motion untuk animasi |
| Editor | TipTap (berbasis ProseMirror) dengan ekstensi kustom (drop cap, marginalia, segel) |
| Database | SQLite lewat `better-sqlite3` (WAL mode) dengan FTS5 untuk pencarian |
| Enkripsi | `crypto` Node (AES-256-GCM), kunci turunan dari sandi memakai scrypt atau Argon2id |
| Pengemasan | `electron-builder` (NSIS installer + portable) |
| Pengujian | Vitest (unit), Playwright (E2E Electron) |

### 8.2 Struktur Proses

- **Main process:** jendela, tray, notifikasi, akses file, database, enkripsi, backup, penjadwal pengingat.
- **Preload:** mengekspos API terbatas lewat `contextBridge` (mis. `window.api.entries.create()`), tanpa akses Node langsung.
- **Renderer:** UI React; tidak pernah menyentuh file system secara langsung.
- Komunikasi lewat IPC bertipe dengan validasi skema (mis. Zod) di sisi main.

### 8.3 Struktur Folder

```
scriptorium/
  src/
    main/        (window, ipc, db, crypto, backup, scheduler, tray)
    preload/     (contextBridge API)
    renderer/    (React app, editor, themes, pages)
    shared/      (tipe dan skema bersama)
  assets/        (fonts, textures, icons, sounds)
  build/         (icon.ico, installer assets)
  electron-builder.yml
```

### 8.4 Penyimpanan Data

- Lokasi default: `%APPDATA%\Scriptorium\` (`scriptorium.db`, folder `attachments\`, `backups\`, `settings.json`).
- Mode portable: jika ada file `portable.flag` di samping `.exe`, data disimpan di folder `data\` di sebelahnya (cocok untuk flashdisk).
- Lampiran disimpan sebagai file terenkripsi bernama hash konten (deduplikasi), direferensikan dari database.

### 8.5 Skema Database (ringkas)

| Tabel | Kolom penting |
| --- | --- |
| `codices` | id, name, cover\_style, created\_at |
| `entries` | id, codex\_id, title, body\_json, body\_text, written\_at, status (draft/sealed/buried), unseal\_at, humor, is\_favorite, word\_count, deleted\_at, created\_at, updated\_at |
| `entry_revisions` | id, entry\_id, body\_json, created\_at |
| `tags` | id, name, emblem, color |
| `entry_tags` | entry\_id, tag\_id |
| `attachments` | id, entry\_id, file\_hash, mime, size, created\_at |
| `entries_fts` | virtual FTS5 (title, body\_text) |
| `settings` | key, value |
| `achievements` | id, unlocked\_at |

**Catatan penting soal enkripsi dan pencarian:** jika isi surat dienkripsi di disk, indeks FTS tidak bisa menyimpan teks asli. Solusinya, saat aplikasi dibuka (unlock), indeks pencarian dibangun **di memori** dari data yang sudah didekripsi, dan dibuang saat aplikasi dikunci. Tanpa Peti Terkunci, FTS disimpan di disk seperti biasa.

## 9. Keamanan dan Privasi

- `contextIsolation: true`, `nodeIntegration: false`, `sandbox: true`, dan Content Security Policy ketat.
- Tidak ada permintaan jaringan. Semua permintaan non-lokal diblokir lewat `session.webRequest`; tidak ada analytics atau crash reporting jarak jauh.
- Auto-update dimatikan di v1; pembaruan dilakukan manual lewat installer baru.
- Sandi tidak pernah disimpan; hanya salt dan parameter KDF. Sandi salah berulang menambah jeda antar percobaan.
- Navigasi dan pembukaan jendela baru diblokir; link eksternal hanya dibuka dengan konfirmasi.
- DevTools dinonaktifkan pada build produksi.
- Data sensitif dibersihkan dari memori dan indeks saat aplikasi dikunci.

## 10. Pengemasan menjadi EXE

- Alat: `electron-builder`, dua target: **NSIS installer** (`Scriptorium-Setup-1.0.0.exe`) dan **portable** (`Scriptorium-1.0.0-portable.exe`), arsitektur x64.
- Ikon: `icon.ico` multi-ukuran (16–256 px) berupa segel lilin atau pena bulu.
- Installer: pilihan folder instalasi, shortcut desktop dan Start Menu, uninstall yang menanyakan apakah data dihapus (default: **tidak dihapus**).
- Modul native (`better-sqlite3`) di-rebuild untuk versi Electron yang dipakai (`electron-rebuild` atau bawaan electron-builder), diset `asarUnpack`.
- Penandatanganan kode: opsional di MVP. Tanpa sertifikat, Windows SmartScreen bisa menampilkan peringatan “publisher tidak dikenal”; ini wajar dan perlu dijelaskan di README.
- Perintah build: `npm run build` lalu `npm run dist` menghasilkan file di folder `release/`.

## 11. Persyaratan Non-Fungsional

| Aspek | Target |
| --- | --- |
| Platform | Windows 10 dan 11, 64-bit |
| Waktu buka aplikasi | ≤ 3 detik pada PC kelas menengah |
| Pencarian | ≤ 200 ms untuk 10.000 surat |
| Memori | ≤ 300 MB saat idle |
| Ukuran installer | ≤ 150 MB |
| Keandalan | Tidak ada kehilangan data saat crash atau mati listrik (WAL + autosave) |
| Offline | 100% fungsi berjalan tanpa internet |
| Aksesibilitas | Navigasi keyboard penuh, kontras minimal WCAG AA pada Mode Mudah Dibaca |
| Skala data | Mendukung ≥ 20.000 surat dan 10 GB lampiran |

## 12. Roadmap dan Milestone

| Milestone | Isi | Perkiraan |
| --- | --- | --- |
| M0 — Fondasi | Setup Electron + React + TS, struktur IPC, database, build `.exe` percobaan | 1 minggu |
| M1 — Inti | Editor surat, kepala/salam otomatis, autosave, Kodeks, Rak Arsip, tema perkamen | 3 minggu |
| M2 — Segel dan Arsip | Segel lilin + animasi, Almanak, pencarian, tag, tempat sampah | 2 minggu |
| M3 — Privasi dan Data | Peti Terkunci, enkripsi, backup/pulihkan, ekspor PDF/MD | 2 minggu |
| M4 — Kebiasaan | Pengingat, tray, Rantai Tinta, template, humor, statistik | 2 minggu |
| M5 — Poles | Cahaya Lilin, suara, lampiran, aksesibilitas, bahasa, QA, installer final | 2 minggu |
| v1.0 | Rilis (P0 + sebagian besar P1) | ± 12 minggu (1 developer) |

P2 (sketsa tinta, Gelar Kehormatan, suara ambien, asosiasi file) masuk rilis 1.1 dan seterusnya.

## 13. Kriteria Penerimaan (Contoh)

- Surat baru otomatis memuat kepala surat dengan tanggal hari ini dan tahun Romawi yang benar.
- Menutup aplikasi secara paksa saat menulis tidak menghilangkan lebih dari beberapa detik terakhir tulisan.
- Surat yang disegel tidak bisa diedit tanpa aksi “Buka Segel”, dan aksi itu tercatat.
- Surat Terkubur tidak dapat dibuka sebelum tanggal buka, termasuk lewat pengubahan jam sistem sederhana (validasi terhadap tanggal terakhir aplikasi dibuka).
- Backup `.scrp` dapat dipulihkan di PC lain dan seluruh surat, tag, serta lampiran kembali utuh.
- Dengan Peti Terkunci aktif, isi surat tidak terbaca jika file database dibuka dengan alat lain.
- Aplikasi berjalan penuh dengan koneksi internet dimatikan, dan tidak ada permintaan jaringan keluar.
- Pengingat muncul sesuai jam yang diatur, termasuk saat aplikasi berada di tray.

## 14. Risiko dan Mitigasi

| Risiko | Dampak | Mitigasi |
| --- | --- | --- |
| Sandi dan kode pemulihan hilang | Data tidak bisa dibuka | Peringatan jelas saat setup, wajib konfirmasi kode pemulihan, ingatkan backup |
| Modul native gagal build di Electron | Build tertunda | Kunci versi Electron, uji build sejak M0; cadangan: `sql.js` atau `node:sqlite` |
| Aset tekstur berukuran besar | Aplikasi berat | Pakai WebP, tekstur seamless kecil, CSS untuk tepi |
| Efek visual berat di PC lemah | Lag | Toggle efek, deteksi performa, Mode Mudah Dibaca |
| Peringatan SmartScreen | Pengguna ragu menginstal | Jelaskan di README; pertimbangkan sertifikat code signing |
| Lisensi font/gambar | Masalah hukum | Hanya pakai font OFL dan aset berlisensi jelas |
| Kehilangan data karena korupsi DB | Fatal | WAL, backup otomatis, pemeriksaan integritas saat start |

## 15. Pertanyaan Terbuka

1. Nama final aplikasi: Scriptorium atau alternatif lain?
2. Bahasa utama microcopy: Indonesia baku bergaya kuno, atau campuran dengan istilah Inggris?
3. Apakah satu surat per hari dibatasi (ritual), atau boleh banyak surat per hari?
4. Apakah perlu sertifikat code signing untuk distribusi publik?
5. Apakah gamifikasi (Gelar Kehormatan) diaktifkan secara default atau opsional?
6. Apakah rencana ke depan mencakup macOS/Linux atau sinkronisasi manual lewat file?
