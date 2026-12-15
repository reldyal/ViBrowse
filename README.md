<div align="center">
  <table align="center">
    <tr>
      <td align="center">
<pre>
╭─────────────────────────────────────────────────────────────────────────────╮
│                                                                             │
│   ██╗   ██╗ ██╗ ██████╗                                                     │
│   ██║   ██║ ╚═╝ ██╔══██╗                                                    │
│   ██║   ██║ ██╗ ██║  ██║ ██████╗   ██████╗  ██╗    ██╗ ███████╗  ██████╗    │
│   ██║   ██║ ██║ ██████╔╝ ██╔══██╗ ██╔═══██╗ ██║    ██║ ██╔════╝ ██╔═══██╗   │
│   ╚██╗ ██╔╝ ██║ ██╔══██╗ ██║  ╚═╝ ██║   ██║ ██║ █╗ ██║ ███████╗ ████████║   │
│    ╚████╔╝  ██║ ██║  ██║ ██║      ██║   ██║ ██║███╗██║ ╚════██║ ██╔═════╝   │
│     ╚██╔╝   ██║ ██████╔╝ ██║      ╚██████╔╝ ╚███╔███╔╝ ███████║ ╚███████╗   │
│      ╚═╝    ╚═╝ ╚═════╝  ╚═╝       ╚═════╝   ╚══╝╚══╝  ╚══════╝  ╚══════╝   │
│                                                                             │
╰─────────────────────────────────────────────────────────────────────────────╯
</pre>
      </td>
    </tr>
  </table>
  <p><strong>Browser Desktop Modern yang Ultra-Ringan (~2.45 MB), Hemat RAM, &amp; Kompatibel Setara Google Chrome</strong></p>
  <p>
    <a href="https://browse.vibrain.id"><img src="https://img.shields.io/badge/Release-V1.2.12-2563eb?style=for-the-badge" alt="Version V1.2.12" /></a>
    <img src="https://img.shields.io/badge/Built%20With-Rust%20%2B%20Tauri%20v2-f97316?style=for-the-badge" alt="Rust + Tauri v2" />
    <a href="LICENSE"><img src="https://img.shields.io/badge/License-GPL--3.0-10b981?style=for-the-badge" alt="GPL-3.0 License" /></a>
  </p>
</div>

---

## Website Resmi & Struktur Repositori

- **Website / Landing Page**: **[https://browse.vibrain.id](https://browse.vibrain.id)**
- **Source Code Aplikasi**: [`app/`](app/) — Proyek lengkap aplikasi desktop **ViBrowse** (Rust + Tauri v2, `src/`, `ui/`, `dokumen/`, `scripts/`, `release/`).

---

## Mengapa ViBrowse?

**ViBrowse** dibangun dari nol menggunakan **Rust + Tauri v2** dengan memanfaatkan engine WebView bawaan Sistem Operasi (**WebView2 / Chromium** di Windows dan **WebKitGTK** di Linux). Hasilnya: **100% kompatibilitas web modern** tanpa harus membundel biner Chromium 200 MB milik sendiri.

- **Ukuran Ekstrem Kecil**: Installer Windows hanya **2.45 MB** (`Portable.zip` **2.91 MB**).
- **Auto Tab Sleeping (RAM Saver)**: Tab tidak aktif otomatis di-*unload* oleh background worker Tokio untuk membebaskan RAM hingga 100% tanpa kehilangan posisi maupun URL tab.
- **Native Ad-Blocker & Smart Popup Blocker**: Mencegat `<script>`, `<iframe>`, tracker di level engine sebelum keluar ke jaringan + pemblokir *pop-under* lintas domain (dengan fitur pengecualian per situs).
- **Download Manager Terpadu (IDM + YouTube + BitTorrent)**:
  - **IDM Accelerator**: Unduhan HTTP/HTTPS terbagi hingga **16 segmen koneksi paralel** (`Range` requests) dengan *Pause/Resume*.
  - **Tombol Floating Video ala IDM**: Muncul di pojok kanan atas player YouTube / video HTML5 dengan pemilih kualitas (`Best`, `1080p`, `720p`, `480p`, `Audio M4A`) + tombol close.
  - **YouTube & 1000+ Situs**: Integrasi `yt-dlp` otomatis (auto-install + auto-retry EJS/fallback).
  - **Native Rust BitTorrent (`librqbit`)**: Klien P2P/DHT tertanam langsung untuk tautan `magnet:` dan file `.torrent`.
- **Privasi & Kenyamanan Penuh**: Mode Incognito (`InPrivate`), penyimpanan lokal SQLite WAL, True Monitor Fullscreen (`F11` & HTML5 video), DevTools (`F12`), Chrome Keyboard Shortcuts, serta **Dark Mode & Light Mode** dengan ikon vektor SVG modern.

---

## Unduh Rilis Resmi (V1.2.12)

Unduh langsung lewat **[GitHub Releases](https://github.com/vibrainstudioofficial/ViBrowse/releases/latest)** atau melalui **[Website Resmi](https://browse.vibrain.id/#unduh)**:

| Platform | Paket | Ukuran | Tautan Unduh |
| --- | --- | --- | --- |
| **Windows 10 / 11 (x64)** | `ViBrowse-V1.2.12-Setup.exe` | **2.85 MB** | [GitHub Releases](https://github.com/vibrainstudioofficial/ViBrowse/releases/download/V1.2.12/ViBrowse-V1.2.12-Setup.exe) |
| **Windows 10 / 11 (x64)** | `ViBrowse-V1.2.12-Portable.zip` | **3.41 MB** | [GitHub Releases](https://github.com/vibrainstudioofficial/ViBrowse/releases/download/V1.2.12/ViBrowse-V1.2.12-Portable.zip) |
| **Linux Debian / Ubuntu (x64)** | `ViBrowse-V1.2.12-linux-amd64.deb` | **2.8 MB** | [GitHub Releases](https://github.com/vibrainstudioofficial/ViBrowse/releases/download/V1.2.12/ViBrowse-V1.2.12-linux-amd64.deb) |
| **Linux Fedora / RHEL (x64)** | `ViBrowse-V1.2.12-linux-x86_64.rpm` | **3.0 MB** | [GitHub Releases](https://github.com/vibrainstudioofficial/ViBrowse/releases/download/V1.2.12/ViBrowse-V1.2.12-linux-x86_64.rpm) |
| **Source Code (Compile Sendiri)** | `ViBrowse-V1.2.12-source.zip` | **215 KB** | [GitHub Releases](https://github.com/vibrainstudioofficial/ViBrowse/releases/download/V1.2.12/ViBrowse-V1.2.12-source.zip) |

---

## Ringkasan Update & Patch Terbaru

Seluruh riwayat lengkap tersedia di [**CHANGELOG.md**](CHANGELOG.md):

### `V1.2.12` (Terbaru)
- **Multi-Window dalam 1 Proses Tunggal (Fix Keyboard Jam)**: Membuka ViBrowse ke-2/ke-3 (atau tekan `Ctrl+N`) kini melahirkan **jendela baru yang independen** di dalam 1 proses tunggal (single-instance lock + IPC handoff) sehingga tidak lagi bentrok WebView2 `UserDataFolder` penyebab keyboard macet & seluruh data tetap sinkron.
- **Manajemen Download Konsisten (SQLite WAL, Sinkron Lintas Jendela)**: Migrasi penyimpanan download ke SQLite WAL transaksional (auto-migrasi dari `downloads.json`), sinkronisasi real-time `dm-updated` ke semua jendela terbuka, perbaikan tombol Resume/Retry pada task gagal, & deduplikasi unduhan HTTP/Video/Torrent.

### `V1.2.11`
- **Security Hardening (Zero UX Impact)**: Mengganti `cmd /C start` menjadi `explorer.exe` langsung pada fitur Buka File, validasi origin HTTPS resmi pada Auto-Update, mengaktifkan Content Security Policy (CSP) ketat pada UI, sanitasi URL Custom DNS (DoH) dari injeksi flag, serta mengaktifkan kembali verifikasi sertifikat TLS `yt-dlp`.

### `V1.2.10`
- **Riwayat Download Persisten & Resume Setelah Restart**: Daftar unduhan kini tersimpan otomatis ke disk (`downloads.json`) sehingga tidak hilang saat aplikasi ditutup; unduhan Torrent (`librqbit`), Video (`yt-dlp --continue`), dan HTTP (`Range`) dapat langsung dilanjutkan kembali dari posisi terakhir.
- **Opsi Hapus Daftar Saja vs Hapus Daftar & File**: Modal konfirmasi di Download Manager & Side Panel saat menghapus item atau membersihkan riwayat selesai, dengan proteksi agar penghapusan file torrent tidak menyentuh folder torrent lain.

### `V1.2.9`
- **Fix Verifikasi Loop Shopee**: Melindungi domain Shopee/ShopeePay & CAPTCHA dari AdBlock dan JS tamper (`window.fetch`/`window.open`), menonaktifkan Edge Tracking Prevention bawaan WebView2, memperbaiki `root_domain()` untuk `.co.id`, serta memperketat deteksi overlay click-trap agar modal/slider verifikasi tidak terhapus.
- **Fix Buffer/Cache YouTube Sering Ter-clear**: Menghapus blokir `googlevideo.com/videoplayback` (`ctier=L`/`oad=`) + fast-path bypass media & endpoint playback YouTube, memperbaiki `skipYouTubeAds` agar aman saat buffering & memulihkan `muted`/`playbackRate`, serta melindungi tab pemutar audio dari Auto Tab Sleeping.

### `V1.2.8`
- **Fix Login & Blank Screen (LinkedIn, OAuth/SSO, & SPA Modern)**: Mempertahankan `window.opener` untuk popup login/OAuth, melindungi alur autentikasi/captcha (Arkose Labs, Turnstile, reCAPTCHA, Auth0, Okta) serta request *first-party* SPA dari EasyPrivacy, dan memperbaiki header respons blokir & sinkronisasi URL `WebResourceRequested`.

### `V1.2.7`
- **Fix Download YouTube ke MP3**: Konversi nyata `-x --audio-format mp3 --audio-quality 0 --embed-metadata` via `ffmpeg` (auto-detect lokal & `PATH`), perbaikan fallback retry agar tetap audio, serta sinkronisasi `save_path` & `filename` dari `[ExtractAudio] Destination:` agar tombol Buka File/Folder akurat.

### `V1.2.6`
- **Full URL Real-Time di Address Bar**: Sinkronisasi native `SourceChanged` (WebView2) & `connect_uri_notify` (WebKitGTK) agar full URL (path, query, hash, dan navigasi SPA `pushState`/`replaceState`) selalu tampil akurat di navbar, plus tooltip full URL dan perbaikan layout flex omnibox.

### `V1.2.5`
- **Hotfix `yt-dlp` Exit Code 1**: Perbaikan crash broken pipe akibat karakter non-UTF-8/emoji pada judul video YouTube/Shorts (`read_until` + `from_utf8_lossy`) serta peningkatan retry & timeout jaringan (`--retries 10`, `--socket-timeout 30`).

### `V1.2.4`
- **Patch Download Manager**: Perbaikan nyata tombol **Pause** & **Stop** untuk HTTP IDM (tutup TCP & resume via `Range`) dan `yt-dlp` (`--continue` + `taskkill /F /T` instan).
- **Fitur Custom DNS (DoH)**: Pilihan DNS terenkripsi native (**Cloudflare 1.1.1.1**, **Google 8.8.8.8**, **AdGuard**, **Quad9**, & **Custom DoH URL**) di Settings + tombol 1-klik **Simpan & Restart**.
- **Fitur Import & Export Bookmarks**: Auto-detect 1-klik dari **Chrome, Edge, Brave, Vivaldi, Opera** + Import/Export file **`bookmarks.html`**.

### `V1.2.3`
- **Patch Google Workspace**: Perbaikan tidak bisa membuka **Google Drive, Google Sheets, & Google Docs** (whitelist subresource & JS Workspace + dukungan popup `about:blank`).
- **Patch Linux Mint 22.2 / Ubuntu 24.04**: Fix jendela terkunci tidak bisa maximize (`GtkFixed` min-size hints + ukuran awal `1180×680`), fix Start Page menindih halaman web (`#workspace` hidden + `WEBKIT_DISABLE_DMABUF_RENDERER=1`), & fix address bar tertimpa URL iframe.
- **Migrasi GitHub**: Repositori resmi kini berada di `vibrainstudioofficial/ViBrowse`.

### `V1.2.2`
- **Upgrade Ad-Blocker (`Brave adblock-rust`)**: Mengganti pemblokir statis dengan engine **`adblock-rust`** milik Brave + auto-sync **EasyList**, **EasyPrivacy**, **ABPindo**, & **Peter Lowe** (100.000+ aturan) dengan binary cache cepat, cosmetic filtering dinamis, tombol sync manual, serta **YouTube Ad-Stripper & Auto-Skipper**.
- **Catatan Ukuran File**: Pemblokiran iklan kini jauh lebih baik & akurat dengan konsekuensi sedikit penambahan ukuran file binary.

### `V1.2.1`
- **Patch**: Perbaikan bug login/logout Google & YouTube (whitelist seluruh domain autentikasi Google/YouTube).
- **Fitur**: **Clear Cache & Cookies** 1-klik (`Webview::clear_all_browsing_data`) untuk paksa logout semua akun di panel *Profiles & Privacy* dan *Settings*.
- **Fitur**: **Profile Management Terisolasi** — buat, pilih, dan hapus profil terpisah dengan warna custom & folder `data_directory` sendiri.
- **Patch**: Perbaikan deteksi Default Browser di **Windows 11 (24H2+)** via key `UserChoiceLatest\ProgId`.
- **Patch**: Perbaikan kompatibilitas build Linux WebKitGTK (`platform_wv.inner()` di Tauri v2.12) untuk paket `.deb` & `.rpm`.
- **Distribusi**: Dual Mirror Download (**Cloudflare Edge** + **GitHub Releases**) untuk Windows, Debian/Ubuntu, Fedora/RHEL, & Source Code.

### `V1.2a`
- **Fitur**: Auto Update otomatis (`GitHub Releases` + fallback `browse.vibrain.id/version.json`) & banner cek Default Browser ala Chrome.
- **Fitur**: Tombol floating **Download Video** ala IDM di pojok kanan atas player YouTube/X/HTML5 + tombol close (`×`) & pemilih kualitas.
- **Patch**: Fix `yt-dlp 2026` (`--js-runtimes` + `--remote-components ejs:github` + 2-pass fallback + `PYTHONUTF8=1`) & perbaikan parse error installer `Setup.exe`.

---

## Dokumentasi Teknis Lengkap

Seluruh pembahasan arsitektur, pemilihan library, cara kerja engine, hingga referensi variabel & fungsi tersedia di folder [`app/dokumen/`](app/dokumen/README.md):

1. [**Arsitektur Sistem & Tech Stack**](app/dokumen/01-arsitektur-dan-tech-stack.md) — Alasan pemilihan setiap crate Rust, layout Multi-WebView 3-Zona Disjoint, dan optimasi ukuran binary.
2. [**Spesifikasi Fitur & Implementasi**](app/dokumen/02-fitur-dan-implementasi.md) — Bedah teknis semua modul & referensi lengkap 41 Tauri IPC Commands.
3. [**Panduan Build & Pengembangan**](app/dokumen/03-panduan-build-dan-pengembangan.md) — Cara kompilasi lokal di Windows & Linux (`.deb` / `.rpm`) serta roadmap fitur.
4. [**Bedah Mendalam WebView2, WebKitGTK (`libwebkit2gtk`), CEF & Lintas Platform**](app/dokumen/04-bedah-engine-webview-dan-lintas-platform.md) — Mengapa memakai OS WebView dibanding mem-bundle Chromium mentah, serta kesiapan Windows, Linux, dan Android.
5. [**Referensi Variabel, Struktur Data, & Fungsi**](app/dokumen/05-referensi-variabel-dan-fungsi.md) — Peta lengkap konstanta, struct/enum, variabel, fungsi Rust (`app/src/`) & frontend (`app/ui/app.js`), serta event IPC.

---

## Cara Build dari Source Code

```powershell
cd app
cargo run
# Build release teroptimasi:
cargo build --release
```

---

## Lisensi

Proyek ini dilisensikan di bawah [**GNU General Public License v3.0 (GPL-3.0)**](LICENSE). Setiap modifikasi dan distribusi ulang wajib tetap bersifat *open-source* di bawah lisensi yang sama.
