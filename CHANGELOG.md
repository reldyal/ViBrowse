# Changelog

Seluruh perubahan penting pada proyek **ViBrowse** dicatat di dokumen ini.

## [V1.2.12] — Multi-Window Single-Process (Fix Keyboard Jam) & Manajemen Download SQLite WAL

### Perbaikan Bug & Peningkatan Stabilitas
- **Multi-Window dalam 1 Proses Tunggal (Fix Keyboard Jam & Data Tidak Sinkron)**:
  - Menambahkan mekanisme single-instance berbasis kernel exclusive lock (`share_mode(0)` di Windows) + IPC loopback terautentikasi (`single_instance.rs`) yang diintegrasikan dengan arsitektur **multi-window dalam 1 proses Tauri** (`create_browser_window`, `WindowState` per-jendela, `Ctrl+N`).
  - Mengklik ikon ViBrowse ke-2/ke-3 (atau menekan `Ctrl+N`) kini membuka **jendela baru yang independen** (tab bar, address bar, side panel, & fullscreen terpisah) di dalam **1 proses tunggal** — menghilangkan bentrok `UserDataFolder` WebView2 (penyebab keyboard macet/jam) sekaligus menjaga seluruh data tetap konsisten.
  - Mengisolasi event `browser-state` per-jendela via `EventTarget::webview(...)` + filter `window_id`, melindungi tab aktif di seluruh jendela dari Auto Tab Sleeping, serta memastikan `cmd_restart_app` dan penutupan jendela terakhir melepas lock & keluar bersih (`app.exit(0)`).
- **Manajemen Download Konsisten Berbasis SQLite WAL (Sinkron Lintas Jendela)**:
  - Memigrasikan persistensi daftar unduhan dari `downloads.json` ke tabel transaksional ACID `downloads` di SQLite WAL (`vibrowse.db`) dengan `PRAGMA busy_timeout = 5000` dan `persist_lock` (dengan migrasi otomatis 1 kali dari `downloads.json` lama agar riwayat pengguna sebelumnya tidak hilang).
  - Menyiarkan pembaruan `dm-updated` secara real-time ke seluruh jendela ViBrowse yang sedang terbuka sehingga Download Manager & Side Panel selalu 100% sinkron.
  - Memperbaiki bug `controls` yang tidak dibersihkan saat worker HTTP/Video/Torrent berakhir gagal (`Failed`), sehingga tombol **Resume / Retry (▶)** kini selalu berfungsi normal, ditambah deduplikasi unduhan aktif/paused untuk HTTP, Video, & Torrent serta sinkronisasi ukuran file parsial HTTP saat startup.

---

## [V1.2.11] — Security Hardening (CSP, Validasi Auto-Update, Sanitasi DoH, & Buka File Aman)

### Peningkatan Keamanan
- **Proteksi Buka File di Windows (`cmd_open_path`)**: Mengganti pemanggilan `cmd /C start` dengan `explorer.exe` langsung beserta validasi keberadaan file lokal agar nama file unduhan dengan metakarakter shell (`&`, `|`, `^`, `%VAR%`) tidak berisiko memicu command injection.
- **Validasi Origin Resmi Auto-Update**: Menambahkan whitelist ketat `is_trusted_update_url()` sehingga installer pembaruan hanya dapat diunduh lewat HTTPS dari `github.com/vibrainstudioofficial/ViBrowse/releases/download/` atau `browse.vibrain.id/download/`.
- **Content Security Policy (CSP) Ketat**: Mengaktifkan CSP pada webview UI chrome & panel (`default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' https: data:`).
- **Sanitasi Custom DNS (DoH) & Verifikasi TLS `yt-dlp`**: Memvalidasi `custom_dns_url` dengan `url::Url::parse` serta menolak spasi/tanda kutip/karakter kontrol agar tidak bisa menyisipkan flag Chromium ke `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`, menghapus `--no-check-certificates` pada `yt-dlp`, serta memperbarui fallback URL rilis di UI ke repositori resmi `vibrainstudioofficial/ViBrowse`.

---

## [V1.2.10] — Riwayat Download Persisten (Auto-Resume Torrent/Video/HTTP) & Opsi Hapus File

### Fitur Baru & Perbaikan Bug
- **Riwayat Download Persisten (Tidak Hilang Saat Browser Ditutup)**:
  - Seluruh daftar unduhan kini tersimpan otomatis secara atomik ke `<app_data_dir>/downloads.json` (saat status berubah, berkala tiap 3 detik, dan saat aplikasi ditutup) sehingga riwayat unduhan tetap utuh saat ViBrowse dibuka kembali dan pengguna tahu file apa saja yang sudah pernah diunduh.
  - Unduhan yang masih berjalan saat browser ditutup otomatis dipulihkan dalam status `Paused` agar dapat dilanjutkan kembali dengan 1 klik **Resume (▶)** tanpa membuat entri duplikat:
    - **Torrent (`librqbit`)**: menyambung kembali di folder `ViBrowse Torrents` sambil memverifikasi blok yang sudah ada di disk.
    - **Video (`yt-dlp`)**: melanjutkan file parsial menggunakan `--continue` dan kualitas/format asli.
    - **HTTP / IDM**: melanjutkan dari offset byte file parsial di disk via header `Range: bytes=<offset>-`.
- **Opsi Hapus Riwayat Unduhan (Hapus Daftar Saja vs Hapus Daftar & File)**:
  - Menambahkan dialog konfirmasi saat menghapus item unduhan maupun membersihkan riwayat selesai (baik di halaman **Download Manager** maupun **Side Panel Downloads**) dengan pilihan **Hapus Daftar Saja**, **Hapus Daftar & File**, dan **Batal**.
  - Penghapusan file torrent dilindungi dengan pelacakan daftar file relatif (`torrent_files`) & `session.delete(..., true)` agar hanya menghapus file/folder milik torrent terkait tanpa menyentuh folder `Downloads` atau torrent lain.

---

## [V1.2.9] — Fix Verifikasi Loop Shopee & Fix Buffer/Cache YouTube Sering Ter-clear

### Perbaikan Bug
- **Fix Verifikasi Loop & Gagal Lanjut di Shopee**:
  - Melindungi seluruh ekosistem Shopee & ShopeePay (`shopee.co.id`, `shopee.com`, `shopeemobile.com`, `susercontent.com`, `shopeepay.*`, `sea.com`) serta provider anti-bot/CAPTCHA (`datadome.co`, `perimeterx.net`, `challenges.cloudflare.com`, `recaptcha.net`, `hcaptcha.com`, `geetest.com`, `arkoselabs.com`) dan path `/verify` dari intersepsi AdBlock, cosmetic CSS, serta modifikasi JS.
  - Menghapus monkey-patch `window.open` dan menonaktifkan patch `window.fetch` pada Windows (yang sudah memakai `WebResourceRequested` native) agar pengecekan keaslian fungsi native anti-bot Shopee tidak lagi gagal.
  - Menetapkan `PreferredTrackingPreventionLevel` WebView2 ke `None` agar cookie lintas subdomain verifikasi tidak diblokir diam-diam oleh Edge Tracking Prevention, memperbaiki deteksi `root_domain()` untuk ccTLD dua tingkat (`.co.id`, `.com.my`, `.com.sg`, dll.), serta memperketat deteksi click-trap `mousedown` agar tidak menghapus lapisan modal/slider verifikasi.
- **Fix YouTube Buffer / Cache Sering Ter-clear**:
  - Menghapus aturan bawaan `||googlevideo.com/videoplayback*&ctier=L`, `||googlevideo.com/videoplayback*&oad=`, dan `||youtube.com/ptracking^`, menaikkan versi cache filter (`ADBLOCK_CACHE_VERSION = 2`) agar `adblock_engine.dat` lama otomatis diperbarui, serta menambahkan fast-path bypass untuk `googlevideo.com` dan endpoint penting pemutaran YouTube (`/s/player/`, `/youtubei/v1/player`, `/youtubei/v1/att/`, `/api/stats/playback`, `/api/stats/watchtime`, `/api/stats/qoe`, `/generate_204`) agar MSE `SourceBuffer` tidak lagi ter-flush saat buffering.
  - Memperbaiki `skipYouTubeAds` agar tidak pernah melakukan seek saat video sedang buffering (`readyState < 2`) serta mengembalikan status `muted` dan `playbackRate` semula setelah iklan selesai.
  - Melacak status audio tab (`ICoreWebView2_8::IsDocumentPlayingAudio`) sehingga Auto Tab Sleeping tidak menidurkan tab YouTube yang sedang memutar media di latar belakang.

---

## [V1.2.8] — Fix Login & Blank Screen pada LinkedIn, OAuth/SSO Popup, & SPA Modern

### Perbaikan Bug
- **Fix Popup Login / OAuth (`window.opener`)**: Mengizinkan popup native (`NewWindowResponse::Allow`) untuk alur autentikasi/OAuth/SSO serta dialog JS berukuran khusus agar referensi `window.opener` dan `postMessage` (mis. *Sign in with Google/Apple* di LinkedIn) tetap bekerja tanpa berakhir di layar putih.
- **Proteksi Halaman Login, Captcha, & First-Party SPA**: Menambahkan deteksi otomatis URL autentikasi (`is_auth_or_oauth_url`), melindungi penyedia captcha/SSO (Arkose Labs/FunCaptcha, reCAPTCHA, hCaptcha, Cloudflare Turnstile, Auth0, Okta, LinkedIn CDN), serta mencegah EasyPrivacy memblokir request *first-party* (`script`/`fetch`/`xhr`/`stylesheet`) yang menyebabkan SPA modern gagal render.
- **Fix `WebResourceRequested` & CSP**: Membaca URL halaman aktif langsung dari `core.Source` WebView2 untuk menghindari *race condition* saat redirect, menyertakan header `Content-Type` & `Access-Control-Allow-Origin: *` pada respons blokir, serta menghapus patch `XMLHttpRequest` ke `data:text/plain,` agar tidak melanggar CSP situs ketat.

---

## [V1.2.7] — Fix Download YouTube ke MP3 (Konversi FFmpeg, Metadata ID3 & Path Final)

### Perbaikan Bug
- **Konversi Nyata YouTube ke MP3**: Menambahkan ekstraksi & konversi audio `-x --audio-format mp3 --audio-quality 0 --embed-metadata` + `--ffmpeg-location` ketika `ffmpeg` tersedia (deteksi `bin/` lokal & `PATH`), dengan fallback otomatis ke `M4A` jika `ffmpeg` tidak terpasang.
- **Fix Fallback Retry Mengunduh Video**: Memastikan percobaan ulang (`attempt == 1`) pada mode audio tetap mengunduh stream audio (bukan `best/b` video penuh).
- **Fix Path File MP3 Final (`Buka File` / `Buka Folder`)**: Mem-parsing output `[ExtractAudio] Destination:` dan fallback `.with_extension("mp3")` agar `filename` dan `save_path` di Download Manager selalu menunjuk ke file `.mp3` hasil konversi.

---

## [V1.2.6] — Full URL Real-Time di Address Bar (SPA & History API Sync)

### Perbaikan
- **Sinkronisasi Full URL Real-Time di Navbar**: Menambahkan listener native `SourceChangedEventHandler` (Windows WebView2) dan `connect_uri_notify` (Linux WebKitGTK) agar address bar selalu menampilkan full URL (path, query string, hash, redirect, serta navigasi SPA `pushState`/`replaceState`) secara real-time di semua situs.
- **Peningkatan UI/UX Omnibox**: Menambahkan tooltip full URL pada address bar, reset scroll horizontal ke awal URL saat tidak fokus, pemulihan full URL saat menekan `Escape`, serta perbaikan flex `min-width: 0` agar lebar address bar maksimal.

---

## [V1.2.5] — Hotfix `yt-dlp` Non-UTF-8 Broken Pipe & Network Retry

### Perbaikan Bug
- **Fix `yt-dlp berhenti dengan kode exit code: 1` pada Video Berjudul Emoji/Unicode**: Mengganti pembacaan `stdout` & `stderr` `yt-dlp` dari `BufReader::lines()` (strict UTF-8) menjadi `read_until(b'\n')` + `String::from_utf8_lossy()` agar karakter non-UTF-8/emoji pada judul video YouTube/Shorts tidak lagi memutus pipe unduhan.
- **Peningkatan Toleransi Jaringan `yt-dlp`**: Menaikkan `--retries 10`, `--fragment-retries 10`, dan `--socket-timeout 30` agar lebih tahan terhadap jitter/timeout koneksi ISP.

---

## [V1.2.4] — Fix Download Pause/Stop, Custom DNS (DoH), & Import/Export Bookmarks

### Perbaikan & Fitur Baru
- **Fix Tombol Pause & Stop Download Manager**:
  - Memperbaiki Pause & Stop pada **IDM HTTP Multi-Koneksi** dengan `tokio::select!` + `Notify`: klik Pause kini benar-benar menutup koneksi TCP (0 B/s) lalu melanjutkan tepat dari byte offset (`Range`) saat Resume; klik Stop langsung menghentikan unduhan & menghapus file parsial seketika.
  - Memperbaiki Pause & Stop pada **Video Downloader (`yt-dlp`)**: menambahkan `--continue` untuk Pause/Resume nyata serta terminasi process tree instan (`taskkill /F /T /PID` di Windows) saat Stop.
- **Custom DNS (DNS-over-HTTPS / DoH)**: Pilihan DNS terenkripsi native WebView2 di panel **Settings** dengan preset **Cloudflare (`1.1.1.1`)**, **Google (`8.8.8.8`)**, **AdGuard DNS**, **Quad9**, dan **Custom DoH URL** (NextDNS, dll.) lengkap dengan tombol **Simpan & Restart ViBrowse**.
- **Import & Export Bookmarks**:
  - Auto-detect 1-klik dari browser terpasang (**Google Chrome**, **Microsoft Edge**, **Brave**, **Vivaldi**, **Opera**) di Windows & Linux.
  - Import dari file standar **Netscape Bookmark HTML (`bookmarks.html`)** (Firefox/Chrome/Edge/Safari) serta tombol **Export HTML** di panel Bookmarks.

---

## [V1.2.3] — Fix Google Drive/Docs/Sheets, Linux Mint GTK3 Maximize & WebKitGTK Repaint

### Perbaikan Bug
- **Fix Google Drive, Google Sheets, & Google Docs (Windows & Linux)**: Melindungi seluruh host Google Workspace (`drive/docs/sheets/slides/forms/calendar/mail/meet/apis/clients*/gstatic/googleusercontent`) dari intersepsi `adblock-rust`, cosmetic filtering, dan JS fetch/XHR patch, serta mengizinkan alur `window.open("about:blank")` saat membuka dokumen dari Drive.
- **Fix Address Bar Tertimpa URL Iframe/Tracker**: Memindahkan pembaruan `tab.url` dari `on_navigation` (yang ikut terpanggil oleh `<iframe>` di WebKitGTK) ke `on_page_load` (khusus main frame).
- **Fix Linux Mint 22.2 / Ubuntu 24.04 Window Lock & Start Page Overlap**:
  - Menetapkan `WEBKIT_DISABLE_DMABUF_RENDERER=1` secara otomatis di Linux untuk mencegah glitch repaint/compositing WebKitGTK 4.1.
  - Memperbaiki ukuran awal jendela agar ramah layar laptop `1366×768` (`1180×680`, min `640×420`) serta menerapkan `gtk_window.set_geometry_hints(MIN_SIZE)` + `queue_resize/queue_draw` agar `GtkFixed` tidak mengunci resize maupun tombol Maximize.
  - Menyembunyikan `#workspace` & `#newtab-page` di DOM saat tab web eksternal aktif sehingga Start Page tidak pernah menindih halaman web.
- **Migrasi Repositori Resmi GitHub**: Memindahkan repositori resmi ke `https://github.com/vibrainstudioofficial/ViBrowse`.

---

## [V1.2.2] — Upgrade Ad-Blocker ke Brave `adblock-rust` + Auto-Sync Filter List

### Peningkatan Utama
- **Ad-Blocker Engine v2 (`Brave adblock-rust`)**: Mengganti daftar blokir statis dengan engine **`adblock-rust`** milik Brave untuk pemblokiran iklan, tracker, pop-under, dan elemen kosmetik yang jauh lebih akurat dan menyeluruh.
- **Auto-Sync Filter List Komunitas (100.000+ Aturan)**: Sinkronisasi otomatis di latar belakang tiap 24 jam (plus tombol **Sync Filter List** manual di panel AdBlock) untuk **EasyList**, **EasyPrivacy**, **ABPindo** (iklan & banner situs Indonesia), serta **Peter Lowe's Ad & Tracker List** dengan cache biner cepat (`adblock_engine.dat`).
- **Cosmetic Filtering Dinamis & YouTube Ad-Stripper**: Menyembunyikan elemen iklan per-situs secara otomatis (Windows & Linux) serta mempercepat/melewati iklan video YouTube & menyembunyikan banner anti-adblock.
- **Catatan Ukuran File**: Sebagai konsekuensi integrasi engine `adblock-rust` + database Public Suffix List (`psl`), ukuran file binary/installer mengalami sedikit penambahan ukuran agar kualitas pemblokiran iklan jauh lebih baik.

---

## [V1.2.1] — Fix Google Logout, Clear Cache & Cookies, Profile Management, & Auto Update

### Perbaikan & Fitur Baru
- **Fix Login/Logout Google & YouTube**: Menambahkan seluruh domain autentikasi Google/YouTube (`accounts.youtube.com`, `myaccount.google.com`, `mail.google.com`, `ogs.google.com`, `google.com`, `google.co.id`, `youtube.com`) ke whitelist popup agar alur logout Google/YouTube tidak terblokir.
- **Clear Cache & Cookies (1-Klik Logout Semua Akun)**: Fitur pembersihan cache, cookies, localStorage, dan sesi login aktif secara native (`Webview::clear_all_browsing_data`) melalui panel **Profiles & Privacy** dan **Settings**.
- **Profile Management (Multi-Profil Terisolasi)**: Buat, pilih, dan hapus profil browser terpisah (dengan warna custom & folder `data_directory` terisolasi untuk cookies/login masing-masing profil) langsung dari toolbar.
- **Default Browser Check & Auto Update**: Banner pengecekan Default Browser ala Chrome, dukungan argumen CLI URL, serta deteksi update otomatis via GitHub Releases + fallback `https://browse.vibrain.id/version.json`.
- **Dual Mirror Download**: Seluruh paket Windows (`.exe`, `.zip`), Linux (`.deb`, `.rpm`), dan Source Code (`.zip`) tersedia sekaligus di **Cloudflare Edge (`browse.vibrain.id`)** dan **GitHub Releases**.

---

## [V1.2a] — Refactoring Kode, Dokumentasi Referensi Variabel & Fungsi

### Peningkatan & Refactoring
- **Pembersihan Kode & Penghapusan Redundansi**:
  - Menambahkan `TaskStatus` enum bertipe kuat, `DownloadTaskDto::new()`, `register_task()`, `update_task()`, dan `wait_if_paused()` di `src/downloader.rs` sehingga eliminasi duplikasi mutasi status download dan penyeragaman `tauri::async_runtime::spawn`.
  - Menghapus `RwLock` yang tidak perlu pada `blocked_domains` di `src/adblock.rs` serta prekomputasi JSON domain blokir satu kali saat startup.
  - Menambahkan helper `InnerState::tab()`, `InnerState::tab_mut()`, `tab_label()` di `src/state.rs` serta menyederhanakan loop layout di `src/tabs.rs` dan command di `src/commands.rs`.
  - Menghapus field/parameter tak terpakai (`homepage` di `BrowserSettings`, `folder` di `add_bookmark`, `ICONS.check` di `ui/app.js`).
  - Merapikan `ui/app.js` dengan helper `isInternal()`, `withTab()`, `createBadge()`, `saveSettings()`, `SHORTCUTS`, dan binding panel berbasis `data-panel`.
  - Menambahkan `/gen/` ke `.gitignore` agar artefak build Tauri tidak ikut ter-commit.
- **Dokumentasi Baru & Perbaikan GitHub**:
  - Menambahkan **[05-referensi-variabel-dan-fungsi.md](dokumen/05-referensi-variabel-dan-fungsi.md)** berisi peta lengkap konstanta, struct/enum, variabel, fungsi Rust & JS, serta event IPC.
  - Merapikan urutan dokumentasi `dokumen/01` s.d. `05` dan memperbaiki tampilan logo serta tautan rilis di `README.md`.

---

## [V1.1.a] — Rilis Publik Perdana

### Fitur Utama
- **Multi-Tab Browser & Auto Tab Sleeping (RAM Saver)**: Unload otomatis tab tidak aktif di latar belakang untuk membebaskan RAM, didukung Pin Tab, Sleep manual, dan Reopen Closed Tab (`Ctrl+Shift+T`).
- **Native Ad-Blocker & Smart Popup Blocker**: Pemblokiran subresource iklan/tracker di level WebView2 (`WebResourceRequested`), netralisasi klik-overlay transparan, serta pemblokir *pop-under* lintas domain dengan opsi pengecualian per situs.
- **Unified Download Manager (`vibrowse://downloads`)**:
  - Akselerator unduhan HTTP/HTTPS hingga **16 koneksi paralel** ala IDM.
  - **Video / Media Sniffer** otomatis di toolbar untuk stream `.mp4`, `.m3u8` (HLS), `.webm`, `.mp3`, dan `.m4a`.
  - Integrasi **YouTube & 1000+ platform video** melalui `yt-dlp` dengan tombol *1-Klik Auto-Install*.
  - Klien **BitTorrent / Magnet P2P Native Rust** (`librqbit 8.1`) dengan intersep otomatis tautan `magnet:`.
- **Mode Incognito (`Ctrl+Shift+N`)**: Penjelajahan privat terisolasi tanpa pencatatan riwayat.
- **Penyimpanan Lokal SQLite WAL**: Bookmarks, Bookmarks Bar (`Ctrl+Shift+B`), History, Omnibox autocomplete, dan pengaturan persisten.
- **True Monitor Fullscreen**: Dukungan penuh HTML5 video fullscreen satu layar penuh di Windows (`WebView2`) & Linux (`WebKitGTK`), ditambah shortcut `F11`.
- **Modern SVG UI + Light & Dark Mode**: Ikon vektor tajam bergaya Lucide, peralihan tema terang/gelap instan, serta halaman informasi **`vibrowse://about`**.
- **Optimasi Ukuran Binary Ekstrem**: Installer Windows hanya **2.45 MB** dan versi Portable ZIP **2.91 MB**, dilengkapi builder lintas platform Linux (`.deb` & `.rpm`).
