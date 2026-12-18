# SCOPE untuk Tauri v2

Source untuk mengubah SCOPE (Simple Construction Pricing & Estimation, Ver. 1.00 Dec 2026) menjadi aplikasi desktop dengan Tauri v2. Installer yang dihasilkan kecil (sekitar 5-10 MB) karena memakai WebView bawaan sistem.

```
SCOPE-tauri/
  app/index.html              SCOPE satu file; data harga dan AHS sudah di dalamnya
  icon.png                    ikon sumber 1024 x 1024 (ganti dengan logo Anda)
  package.json                skrip npm (dev, build, icons)
  src-tauri/
    Cargo.toml                dependensi Rust (tauri, plugin dialog, plugin fs)
    build.rs
    tauri.conf.json           nama aplikasi, jendela, ikon, installer
    capabilities/default.json izin: dialog Simpan dan tulis file
    icons/                    ikon siap pakai (png, ico, icns)
    src/main.rs               titik masuk aplikasi
  .github/workflows/build.yml build installer otomatis di GitHub Actions
```

## Cara 1: build di komputer sendiri

Syarat:
- Node.js 20 atau lebih baru
- Rust (https://rustup.rs)
- Windows: Microsoft C++ Build Tools ("Desktop development with C++") dan WebView2 (sudah ada di Windows 10/11)
- macOS: Xcode Command Line Tools (`xcode-select --install`)
- Linux: lihat https://v2.tauri.app/start/prerequisites/

Langkah:

```
npm install
npm run dev      # jalankan untuk uji coba
npm run build    # buat installer
```

Hasil installer ada di `src-tauri/target/release/bundle/`:
- Windows: `msi/SCOPE_1.0.0_x64_en-US.msi` dan `nsis/SCOPE_1.0.0_x64-setup.exe`
- macOS: `dmg/SCOPE_1.0.0_*.dmg` (harus dibangun di Mac)
- Linux: `deb/` dan `appimage/`

Build pertama memakan waktu cukup lama (5-15 menit) karena Rust mengunduh dan mengompilasi dependensi. Build berikutnya jauh lebih cepat.

## Cara 2: build di GitHub (tanpa memasang Rust)

1. Buat repositori GitHub baru (boleh private), unggah seluruh isi folder ini.
2. Buka tab **Actions**, pilih **Build SCOPE**, klik **Run workflow**.
3. Setelah selesai (sekitar 15-20 menit), unduh installer dari bagian **Artifacts** di halaman run tersebut. Installer Windows, macOS, dan Linux dibuat sekaligus.

## Mengganti ikon

Ganti `icon.png` (persegi, minimal 1024 x 1024, latar transparan lebih baik), lalu jalankan:

```
npm run icons
```

Perintah ini menimpa isi `src-tauri/icons/`.

## Memperbarui SCOPE

`app/index.html` adalah file offline SCOPE. Untuk versi baru, ganti file itu dengan file offline terbaru (`Prototipe RAB Revisi 5 (offline).html`, ubah namanya menjadi `index.html`), naikkan `version` di `src-tauri/tauri.conf.json` dan `src-tauri/Cargo.toml`, lalu build ulang.

## Perilaku di aplikasi desktop

- **Simpan file**: Ekspor Excel, Unduh CSV, dan Simpan proyek (.json) membuka dialog "Simpan sebagai" milik sistem operasi (lewat plugin dialog dan fs). Ini berlaku di Windows, macOS, dan Linux.
- **Data proyek** tersimpan di penyimpanan lokal aplikasi, terpisah dari data SCOPE di browser. Untuk memindahkan proyek dari browser: di browser pakai Simpan proyek (.json), lalu di aplikasi pakai Buka proyek.
- **Backup**: tetap rutin Simpan proyek (.json). Uninstall atau hapus data aplikasi bisa menghapus data lokal.
- **Link volume ke Excel**: di Windows (WebView2) berjalan seperti di Chrome. Di macOS dan Linux (WebKit) pemilih file Excel yang sama tidak tersedia.
- **Link ke Google Sheets** butuh internet dan sheet yang dibagikan "siapa saja yang memiliki link".
- **Font**: tanpa internet tampilan memakai font sistem.
- **Cetak**: memakai dialog cetak sistem. Di Windows berjalan; di macOS dan Linux bisa terbatas.
- **Izin tulis file**: dibatasi ke folder pengguna (Home, Desktop, Documents, Downloads). Menyimpan langsung ke drive lain (misalnya D:\ di Windows) mungkin ditolak; kalau perlu, tambahkan path di `src-tauri/capabilities/default.json`.
- **Peringatan keamanan**: installer tanpa tanda tangan digital memunculkan peringatan Windows SmartScreen ("More info" lalu "Run anyway") atau Gatekeeper macOS (klik kanan lalu Open). Untuk distribusi luas, gunakan sertifikat code signing.

## Status pengujian

- `app/index.html` sudah diuji di Chrome dari file lokal tanpa server.
- Jalur simpan file khusus Tauri (dialog Simpan lalu tulis file) sudah diuji dengan tiruan API Tauri di Chrome: dialog menerima nama file yang benar dan file Excel/JSON ditulis utuh.
- Proyek Tauri ini **belum di-build atau dijalankan sungguhan** (lingkungan pembuatnya tidak punya akses internet untuk memasang Rust dan dependensi). Kalau ada galat saat `npm install`, `npm run dev`, atau `npm run build`, kirimkan pesan galatnya untuk diperbaiki.
