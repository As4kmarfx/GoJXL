<div align="center">

<a href="README.md"><kbd>🇮🇩 Indonesia</kbd></a> · <a href="README.en.md"><kbd>🇬🇧 English</kbd></a> · <a href="README.jv.md"><kbd>Basa Jawa</kbd></a>

<br><br>

<img src="assets/gojxl-hero.svg" alt="GoJXL: kompres gambar ke JPEG XL" width="100%">

<p>
<img src="https://img.shields.io/badge/Python-3.11+-121314?style=for-the-badge&logo=python&logoColor=5ab8b0">
<img src="https://img.shields.io/badge/Flask-Web%20%2B%20Desktop-5ab8b0?style=for-the-badge&logo=flask&logoColor=121314">
<img src="https://img.shields.io/badge/JPEG%20XL-libjxl-121314?style=for-the-badge">
<a href="https://gojxl.onrender.com"><img src="https://img.shields.io/badge/Demo-Render-5ab8b0?style=for-the-badge&logo=render&logoColor=121314"></a>
</p>

</div>

<img src="assets/gelombang.svg" alt="" width="100%">

<div align="center">
<a href="#apa-itu-jxl"><img src="assets/nav-jxl.svg" alt="Apa itu JXL" width="180"></a>
<a href="#proses-kompresi"><img src="assets/nav-proses.svg" alt="Proses" width="180"></a>
<a href="#fitur-sampai-ke-akarnya"><img src="assets/nav-fitur.svg" alt="Fitur" width="180"></a>
<a href="#pasang-dan-jalankan"><img src="assets/nav-pasang.svg" alt="Pasang" width="180"></a>
</div>

<img src="assets/anim/ketik.svg" alt="Contoh perintah yang diketik" width="100%">

<p align="center"><a href="#lihat-langsung">Lihat langsung</a> &nbsp;|&nbsp; <a href="#tampilan">Tampilan</a> &nbsp;|&nbsp; <a href="#pasang-dan-jalankan">Cara pakai</a> &nbsp;|&nbsp; <a href="#apa-itu-jxl">Tentang JXL</a> &nbsp;|&nbsp; <a href="#referensi-kode">Referensi</a></p>

<h2>Apa itu GoJXL?</h2>

Aplikasi buat ngecilin gambar jadi JXL. Tampilannya kayak desktop beneran: ada jendela, menu di atas, dock di bawah, dan bisa ganti gaya. Perintahnya bisa diketik pakai bahasa Indonesia.

<img src="assets/anatomi.svg" alt="Bagian-bagian layar GoJXL" width="100%">

<h2>Lihat langsung</h2>

Semua gambar di bawah direkam dari aplikasi yang benar-benar jalan (mode browser di Linux). Kursornya digambar oleh skrip perekam, dan foto contohnya buatan.

<img src="assets/gif/kompres.gif" alt="Pilih, kompres, lihat hasil" width="100%">

<table>
<tr>
<td width="50%" align="center" valign="top">
<img src="assets/gif/loading.gif" alt="Loading" width="100%"><br>
<sub>Loading</sub>
</td>
<td width="50%" align="center" valign="top">
<img src="assets/gif/tur-halaman.gif" alt="Keliling halaman" width="100%"><br>
<sub>Keliling halaman</sub>
</td>
</tr>
<tr>
<td width="50%" align="center" valign="top">
<img src="assets/gif/gaya-jendela.gif" alt="Gaya jendela: Mac, Windows, Linux, Windows 95, Android, iOS" width="100%"><br>
<sub>Gaya jendela: Mac, Windows, Linux, Windows 95, Android, iOS</sub>
</td>
<td width="50%" align="center" valign="top">
<img src="assets/gif/gaya-os.gif" alt="Warna ala distro dan OS" width="100%"><br>
<sub>Warna ala distro dan OS</sub>
</td>
</tr>
<tr>
<td width="50%" align="center" valign="top">
<img src="assets/gif/perintah.gif" alt="Ketik perintah (Ctrl+K)" width="100%"><br>
<sub>Ketik perintah (Ctrl+K)</sub>
</td>
<td width="50%" align="center" valign="top">
<img src="assets/gif/alt-tab.gif" alt="Pindah halaman (Alt+Q)" width="100%"><br>
<sub>Pindah halaman (Alt+Q)</sub>
</td>
</tr>
<tr>
<td width="50%" align="center" valign="top">
<img src="assets/gif/klik-kanan.gif" alt="Klik kanan" width="100%"><br>
<sub>Klik kanan</sub>
</td>
<td width="50%" align="center" valign="top">
<img src="assets/gif/jendela.gif" alt="Layar penuh dan jumlah panel" width="100%"><br>
<sub>Layar penuh dan jumlah panel</sub>
</td>
</tr>
</table>

<h2>Tampilan</h2>

Buka <b>Pengaturan</b>, lalu cari kartu <b>Tampilan tambahan</b>.

| Fitur | Kegunaan |
|---|---|
| Liquid glass | dock, bilah jendela, dan kartu jadi kaca buram. |
| Latar slideshow | latar berganti tiap 6 detik. Bisa pakai foto sendiri. |
| Kursor tema | warna kursor mengikuti warna aksen. |
| Bandingkan gambar | pilih file sebelum dan sesudah, lalu geser. File `.jxl` hanya tampil di browser yang mendukung JXL. |
| Mulai ulang | layar loading, lalu aplikasi dimuat ulang. |

<details>
<summary><b>Gaya macOS, Windows, Linux, dan lainnya</b></summary>
<br>

Ini gaya tampilan di dalam aplikasi, bukan tangkapan dari sistem operasi aslinya.

<table>
<tr>
<td width="50%" align="center"><a href="assets/layar/jendela-mac.png"><img src="assets/layar/jendela-mac.png" alt="macOS"></a><br><sub>macOS</sub></td>
<td width="50%" align="center"><a href="assets/layar/jendela-win.png"><img src="assets/layar/jendela-win.png" alt="Windows"></a><br><sub>Windows</sub></td>
</tr>
<tr>
<td width="50%" align="center"><a href="assets/layar/jendela-linux.png"><img src="assets/layar/jendela-linux.png" alt="Linux"></a><br><sub>Linux</sub></td>
<td width="50%" align="center"><a href="assets/layar/jendela-win95.png"><img src="assets/layar/jendela-win95.png" alt="Windows 95"></a><br><sub>Windows 95</sub></td>
</tr>
<tr>
<td width="50%" align="center"><a href="assets/layar/jendela-android.png"><img src="assets/layar/jendela-android.png" alt="Android"></a><br><sub>Android</sub></td>
<td width="50%" align="center"><a href="assets/layar/jendela-ios.png"><img src="assets/layar/jendela-ios.png" alt="iOS"></a><br><sub>iOS</sub></td>
</tr>
<tr>
<td width="50%" align="center"><a href="assets/layar/os-ubuntu.png"><img src="assets/layar/os-ubuntu.png" alt="Ubuntu"></a><br><sub>Ubuntu</sub></td>
<td width="50%" align="center"><a href="assets/layar/os-fedora.png"><img src="assets/layar/os-fedora.png" alt="Fedora"></a><br><sub>Fedora</sub></td>
</tr>
<tr>
<td width="50%" align="center"><a href="assets/layar/os-kde.png"><img src="assets/layar/os-kde.png" alt="KDE"></a><br><sub>KDE</sub></td>
<td width="50%" align="center"><a href="assets/layar/os-kali.png"><img src="assets/layar/os-kali.png" alt="Kali"></a><br><sub>Kali</sub></td>
</tr>
</table>

</details>

<details>
<summary><b>Tangkapan setiap halaman</b></summary>
<br>

Klik gambar untuk ukuran penuh.

<table>
<tr>
<td width="50%" align="center"><a href="assets/layar/source.png"><img src="assets/layar/source.png" alt="Sumber"></a><br><sub>Sumber</sub></td>
<td width="50%" align="center"><a href="assets/layar/results.png"><img src="assets/layar/results.png" alt="Hasil"></a><br><sub>Hasil</sub></td>
</tr>
<tr>
<td width="50%" align="center"><a href="assets/layar/settings.png"><img src="assets/layar/settings.png" alt="Pengaturan"></a><br><sub>Pengaturan</sub></td>
<td width="50%" align="center"><a href="assets/layar/expert.png"><img src="assets/layar/expert.png" alt="Expert"></a><br><sub>Expert</sub></td>
</tr>
<tr>
<td width="50%" align="center"><a href="assets/layar/tools.png"><img src="assets/layar/tools.png" alt="Alat"></a><br><sub>Alat</sub></td>
<td width="50%" align="center"><a href="assets/layar/history.png"><img src="assets/layar/history.png" alt="History"></a><br><sub>History</sub></td>
</tr>
<tr>
<td width="50%" align="center"><a href="assets/layar/log.png"><img src="assets/layar/log.png" alt="Log"></a><br><sub>Log</sub></td>
<td width="50%" align="center"><a href="assets/layar/meta.png"><img src="assets/layar/meta.png" alt="Metadata"></a><br><sub>Metadata</sub></td>
</tr>
<tr>
<td width="50%" align="center"><a href="assets/layar/contoh.png"><img src="assets/layar/contoh.png" alt="Contoh"></a><br><sub>Contoh</sub></td>
<td width="50%" align="center"><a href="assets/layar/live.png"><img src="assets/layar/live.png" alt="Pratinjau"></a><br><sub>Pratinjau</sub></td>
</tr>
<tr>
<td width="50%" align="center"><a href="assets/layar/format.png"><img src="assets/layar/format.png" alt="Format"></a><br><sub>Format</sub></td>
<td width="50%" align="center"><a href="assets/layar/plugin.png"><img src="assets/layar/plugin.png" alt="Plugin"></a><br><sub>Plugin</sub></td>
</tr>
<tr>
<td width="50%" align="center"><a href="assets/layar/belajar.png"><img src="assets/layar/belajar.png" alt="Belajar"></a><br><sub>Belajar</sub></td>
<td width="50%" align="center"><a href="assets/layar/infoplus.png"><img src="assets/layar/infoplus.png" alt="Info lengkap"></a><br><sub>Info lengkap</sub></td>
</tr>
<tr>
<td width="50%" align="center"><a href="assets/layar/animasi.png"><img src="assets/layar/animasi.png" alt="Animasi"></a><br><sub>Animasi</sub></td>
<td width="50%" align="center"><a href="assets/layar/sistem.png"><img src="assets/layar/sistem.png" alt="Sistem"></a><br><sub>Sistem</sub></td>
</tr>
<tr>
<td width="50%" align="center"><a href="assets/layar/about.png"><img src="assets/layar/about.png" alt="Tentang"></a><br><sub>Tentang</sub></td>
<td width="50%" align="center"><a href="assets/layar/klik-kanan.png"><img src="assets/layar/klik-kanan.png" alt="Menu klik kanan"></a><br><sub>Menu klik kanan</sub></td>
</tr>
</table>

</details>

<h2>Animasi</h2>

Bagian ini ilustrasi, bukan rekaman aplikasi.

<table>
<tr>
<td width="50%" align="center" valign="top">
<img src="assets/anim/banding.svg" alt="Sebelum dan sesudah" width="100%"><br>
<sub>Sebelum dan sesudah</sub>
</td>
<td width="50%" align="center" valign="top">
<img src="assets/anim/proses.svg" alt="Alur kompresi" width="100%"><br>
<sub>Alur kompresi</sub>
</td>
</tr>
<tr>
<td width="50%" align="center" valign="top">
<img src="assets/anim/jendela-os.svg" alt="Gaya jendela" width="100%"><br>
<sub>Gaya jendela</sub>
</td>
<td width="50%" align="center" valign="top">
<img src="assets/anim/penyelam.svg" alt="Ombak dan penyelam" width="100%"><br>
<sub>Ombak dan penyelam</sub>
</td>
</tr>
</table>

<details>
<summary><b>12 layar lainnya</b></summary>
<br>

<table>
<tr>
<td width="33%" align="center" valign="top">
<img src="assets/layar-anim/buka.svg" alt="Membuka aplikasi" width="100%"><br>
<sub>Membuka aplikasi</sub>
</td>
<td width="33%" align="center" valign="top">
<img src="assets/layar-anim/perintah.svg" alt="Ketik perintah" width="100%"><br>
<sub>Ketik perintah</sub>
</td>
<td width="33%" align="center" valign="top">
<img src="assets/layar-anim/seret.svg" alt="Seret dan lepas" width="100%"><br>
<sub>Seret dan lepas</sub>
</td>
</tr>
<tr>
<td width="33%" align="center" valign="top">
<img src="assets/layar-anim/proses.svg" alt="Sedang mengompres" width="100%"><br>
<sub>Sedang mengompres</sub>
</td>
<td width="33%" align="center" valign="top">
<img src="assets/layar-anim/hasil.svg" alt="Hasil kompresi" width="100%"><br>
<sub>Hasil kompresi</sub>
</td>
<td width="33%" align="center" valign="top">
<img src="assets/layar-anim/eror.svg" alt="Berkas tidak bisa diproses" width="100%"><br>
<sub>Berkas tidak bisa diproses</sub>
</td>
</tr>
<tr>
<td width="33%" align="center" valign="top">
<img src="assets/layar-anim/notif.svg" alt="Notifikasi" width="100%"><br>
<sub>Notifikasi</sub>
</td>
<td width="33%" align="center" valign="top">
<img src="assets/layar-anim/setelan.svg" alt="Pengaturan" width="100%"><br>
<sub>Pengaturan</sub>
</td>
<td width="33%" align="center" valign="top">
<img src="assets/layar-anim/riwayat.svg" alt="Riwayat" width="100%"><br>
<sub>Riwayat</sub>
</td>
</tr>
<tr>
<td width="33%" align="center" valign="top">
<img src="assets/layar-anim/hp.svg" alt="Akses dari ponsel" width="100%"><br>
<sub>Akses dari ponsel</sub>
</td>
<td width="33%" align="center" valign="top">
<img src="assets/layar-anim/tema.svg" alt="Ganti tema" width="100%"><br>
<sub>Ganti tema</sub>
</td>
<td width="33%" align="center" valign="top">
<img src="assets/layar-anim/ulang.svg" alt="Mulai ulang" width="100%"><br>
<sub>Mulai ulang</sub>
</td>
</tr>
</table>

</details>

Aplikasi memakai [foto Kolam Intel dari situs ITB](https://itb.ac.id/files/cover/170125-Kolam-Intel.jpg) sebagai tautan contoh. Bandingkan hasilnya lewat **Pengaturan → Tampilan tambahan → Bandingkan gambar**.

<h2>Pasang dan jalankan</h2>

| OS | `cjxl` + `djxl` |
|---|---|
| Ubuntu / Debian | `sudo apt install libjxl-tools` |
| macOS | `brew install jpeg-xl` |
| Windows | [libjxl releases](https://github.com/libjxl/libjxl/releases) → PATH |

```bash
pip install flask pillow flaskwebgui
pip install win11toast      # opsional, notifikasi Windows

python ZenJXL2.py           # jendela desktop
python ZenJXL2.py --dev     # browser: http://127.0.0.1:5123
python ZenJXL2.py --hp      # akses dari ponsel (Wi-Fi sama, pakai PIN di terminal)
```

<h2>Contoh pakai</h2>

**Foto buat website:** pilih file, ketik `preset web`, klik Mulai kompres.

**Simpan arsip tanpa rugi:** pakai preset Arsip.

**Folder screenshot:** pilih Folder, pakai preset Screenshot.

Hasil nyata dari dua gambar contoh di atas: 31,7 KB jadi 24,2 KB. Foto asli hasilnya bisa beda jauh.

<h2>Perintah bahasa Indonesia</h2>

<img src="assets/perintah.svg" alt="Contoh perintah bahasa Indonesia" width="100%">

`perintah_id.py` mengenali **99.803 entri perintah** hasil kombinasi kata kerja, parameter, preset, dan saklar. Rangkai beberapa perintah dengan `lalu`, `kemudian`, atau `;`.

| Ketik | Hasil |
|---|---|
| `buka hasil` | Pindah ke halaman Hasil |
| `preset web` | Pakai preset Web |
| `gaya fedora` | Ganti gaya tampilan |
| `bayangan 70` | Atur bayangan jendela |

<h2>Preset</h2>

| Preset | Kualitas | Effort | Skala | Lebar maks. | Untuk |
|---|--:|--:|--:|--:|---|
| Web | 82 | 7 | 100% | – | situs web |
| Sosmed | 75 | 6 | 80% | 1080 | unggahan |
| Cetak | 95 | 9 | 100% | – | cetak |
| Arsip | lossless | 9 | 100% | – | simpan jangka panjang |
| Kecil | 60 | 8 | 70% | 1280 | hemat ruang |
| Ekstrem | 20 | 9 | 50% | 800 | sangat kecil, ada artefak |
| Ultra | 10 | 9 | 25% | 480 | sekecil mungkin |
| Thumbnail | 40 | 8 | 25% | 320 | pratinjau |
| Screenshot | 90 | 9 | 100% | – | tangkapan layar |
| Foto | 88 | 8 | 100% | – | foto |

<h2>Fitur sampai ke akarnya</h2>

Daftar lengkapnya ada di **[FITUR.md](FITUR.md)**: fitur aplikasi, pusat sistem, halaman Alat, animasi loading, tema, bahasa, perintah, sampai rute API.

<h2>Apa itu JXL</h2>

**JPEG XL** (`.jxl`) adalah format gambar dari komite JPEG, distandarkan sebagai ISO/IEC 18181. Satu format untuk foto, grafik, dan tangkapan layar.

| Kemampuan | Artinya |
|---|---|
| Lossy dan lossless | Pilih ukuran kecil atau piksel persis sama |
| Transkode JPEG | JPEG lama mengecil tanpa turun kualitas, dan bisa dikembalikan |
| HDR dan bit tinggi | Warna dan gradasi lebih kaya daripada JPEG 8-bit |
| Transparansi dan animasi | Bisa menggantikan banyak pemakaian PNG dan GIF |
| Progresif | Gambar kasar tampil dulu, lalu menajam |

| | JPEG | PNG | WebP | AVIF | JXL |
|---|:-:|:-:|:-:|:-:|:-:|
| Lossy | ya | – | ya | ya | ya |
| Lossless | – | ya | ya | ya | ya |
| Transparansi | – | ya | ya | ya | ya |
| Transkode JPEG tanpa rugi | – | – | – | – | ya |

<img src="assets/progresif.svg" alt="Ilustrasi decode progresif" width="100%">

<h3>Dukungan browser (Desember 2026)</h3>

| Browser | Status |
|---|---|
| Chrome | Aktif bawaan sejak versi 155 |
| Firefox | Aktif bawaan sejak versi 158 |
| Safari | Sejak versi 17, dukungan sebagian |
| Edge | Belum |

Untuk situs web, tetap sediakan cadangan:

```html
<picture>
  <source srcset="foto.jxl" type="image/jxl">
  <img src="foto.jpg" alt="Foto">
</picture>
```

<h2>Proses kompresi</h2>

<img src="assets/encode.svg" alt="Jalur encoder VarDCT" width="100%">

1. **XYB:** warna diubah ke ruang yang meniru cara mata melihat.
2. **DCT blok variabel:** area rata memakai blok besar, area detail memakai blok kecil.
3. **Kuantisasi adaptif:** detail yang kurang terlihat disimpan lebih hemat. Di sinilah data dibuang pada mode lossy.
4. **Pengodean entropi (ANS):** hasilnya dipadatkan tanpa kehilangan apa pun.

**Modular** adalah jalur kedua: memprediksi tiap piksel dari tetangganya lalu menyimpan selisihnya. Cocok untuk lossless, grafik, dan tangkapan layar.

<h3>Yang terjadi di GoJXL</h3>

```mermaid
flowchart TD
  A[File masuk] --> B{Isinya gambar?}
  B -- tidak --> X[Ditolak]
  B -- ya --> C{JPEG tanpa resize atau edit, EXIF disimpan, lossless JPEG aktif?}
  C -- ya --> D[cjxl langsung]
  C -- tidak --> E[Pillow: orientasi, putar, balik, watermark, resize]
  E --> F[PNG sementara] --> G[cjxl]
  D --> H[Ukuran, rasio, waktu]
  G --> H
```

Diagram ini menggambarkan mode normal. Pada jalur Pillow, gambar 16-bit bisa turun presisinya.

<img src="assets/jpeg-bolak-balik.svg" alt="JPEG ke JXL dan kembali" width="100%">

Untuk memulihkan JPEG asli persis, pakai `djxl foto.jxl foto.jpg` langsung.

<img src="assets/target.svg" alt="4 fase mode target ukuran" width="100%">

Ada juga mode **ukuran pas**: kompresi lossless, lalu bila hasilnya lebih kecil dari target, ditambah data kosong. Piksel tidak berubah.

<h3>Arti pengaturan</h3>

| Pengaturan | Penjelasan |
|---|---|
| Quality (`-q`) | Makin tinggi makin bagus. 90 kira-kira setara distance 1.0 |
| Distance (`-d`) | 0 = lossless, 1.0 = nyaris tak terlihat bedanya |
| Effort (`-e`) | Makin tinggi makin lama, biasanya makin kecil |

```bash
cjxl foto.png foto.jxl -d 1.0 -e 7     # lossy berkualitas tinggi
cjxl foto.png foto.jxl -d 0            # lossless
djxl foto.jxl foto.png                 # buka kembali
```

<h2>Yang belum beres</h2>

- Mode target ukuran berhenti di kualitas 50 kalau sudah muat.
- JXL ke JPG lewat aplikasi belum memulihkan JPEG asli.
- Di gaya Windows 95, sebagian teks susah dibaca.

<h2>Tanya jawab</h2>

<details><summary>Kenapa muncul "cjxl tidak ditemukan"?</summary>

Pasang libjxl dan pastikan `cjxl` serta `djxl` ada di PATH.
</details>

<details><summary>Kenapa hasil JXL kadang lebih besar?</summary>

Biasanya karena mode lossless dipakai pada gambar yang sebelumnya sudah dikompres lossy, atau kualitas diset sangat tinggi.
</details>

<h2>Struktur proyek</h2>

```text
ZenJXL2.py        server Flask + antarmuka
perintah_id.py    mesin perintah
tema100.json      100 tema
lang_en.json      bahasa Inggris
lang_jv.json      bahasa Jawa
social.json       akun kreator
assets/           logo, animasi SVG, tangkapan layar
```

<h2>Referensi kode</h2>

Diambil langsung dari `ZenJXL2.py`. Nomor baris mengacu ke berkas asli, sebelum tambahan tampilan. Klik untuk membuka.

<details>
<summary><b>Daftar fitur (199)</b></summary>

| No | Fitur |
|---|---|
| 1 | Drag & drop multi-file |
| 2 | Drag & drop folder |
| 3 | Paste from clipboard |
| 4 | Multi-select |
| 5 | Select all |
| 6 | Select none |
| 7 | Sort by name |
| 8 | Sort by size |
| 9 | Sort by date |
| 10 | Sort by type |
| 11 | Sort asc/desc |
| 12 | Filter by extension |
| 13 | Filter by size |
| 14 | Search by name |
| 15 | Duplicate detection |
| 16 | Thumbnail preview |
| 17 | EXIF viewer |
| 18 | Histogram viewer |
| 19 | Image info panel |
| 20 | Remove file |
| 21 | Clear all (bersihkan semua) |
| 22 | Double-click open |
| 23 | Double-click folder browse |
| 24 | Recent paths |
| 25 | Quality slider |
| 26 | Effort slider |
| 27 | Distance slider |
| 28 | Lossless mode |
| 29 | Lossless JPEG |
| 30 | Target size mode |
| 31 | Target 1 KB or lower |
| 32 | Extreme compression |
| 33 | Auto quality |
| 34 | Progressive encoding |
| 35 | Modular mode |
| 36 | Custom flags |
| 37 | Threads control |
| 38 | Resampling options |
| 39 | Keep EXIF |
| 40 | Strip metadata |
| 41 | Rotate |
| 42 | Flip H |
| 43 | Flip V |
| 44 | Watermark text |
| 45 | Watermark position |
| 46 | Watermark opacity |
| 47 | Watermark color |
| 48 | Watermark size |
| 49 | Brightness |
| 50 | Contrast |
| 51 | Saturation |
| 52 | Scale percentage |
| 53 | Max width |
| 54 | Max height |
| 55 | Fit mode |
| 56 | Same folder output |
| 57 | Custom folder output |
| 58 | Subfolder preservation |
| 59 | Filename template |
| 60 | Overwrite protection |
| 61 | Delete source |
| 62 | Auto create folders |
| 63 | Start compression |
| 64 | Pause |
| 65 | Resume |
| 66 | Stop |
| 67 | Progress bar |
| 68 | ETA display |
| 69 | Current file |
| 70 | Elapsed time |
| 71 | File counter |
| 72 | Queue manager |
| 73 | Web preset |
| 74 | Sosmed preset |
| 75 | Cetak preset |
| 76 | Arsip preset |
| 77 | Kecil preset |
| 78 | Ekstrem preset |
| 79 | Ultra preset |
| 80 | Thumbnail preset |
| 81 | Screenshot preset |
| 82 | Foto preset |
| 83 | Custom preset |
| 84 | Save as preset |
| 85 | Load preset |
| 86 | Delete preset |
| 87 | Import/export preset |
| 88 | Size before |
| 89 | Size after |
| 90 | Compression ratio |
| 91 | Space saved |
| 92 | Time per file |
| 93 | Total time |
| 94 | Success count |
| 95 | Failure count |
| 96 | Stat cards |
| 97 | Quality metrics |
| 98 | Size prediction |
| 99 | Session history |
| 100 | Cross-session history |
| 101 | Clear history |
| 102 | History table |
| 103 | Auto-save history |
| 104 | Decompress JXL |
| 105 | Compare before/after |
| 106 | Editor |
| 107 | Crop tool |
| 108 | Rotate tool |
| 109 | Flip tool |
| 110 | Watermark tool |
| 111 | Filter tool |
| 112 | Watch folder |
| 113 | Duplicate finder |
| 114 | Contact sheet |
| 115 | Palette extractor |
| 116 | Histogram |
| 117 | Image info |
| 118 | Thumbnail generator |
| 119 | Benchmark |
| 120 | Open in explorer |
| 121 | Reveal in folder |
| 122 | Copy path |
| 123 | Desktop toast |
| 124 | In-app toast |
| 125 | Success notif |
| 126 | Error notif |
| 127 | Warning notif |
| 128 | Completion sound |
| 129 | Sound on export |
| 130 | Sound on success |
| 131 | Sound on error |
| 132 | Quality feedback |
| 133 | Recommendation toast |
| 134 | Export notif |
| 135 | Watch notif |
| 136 | Theme dark |
| 137 | Theme light |
| 138 | Language |
| 139 | Compact mode |
| 140 | Zen mode |
| 141 | Animation speed |
| 142 | Sound effects toggle |
| 143 | Desktop notif toggle |
| 144 | In-app notif toggle |
| 145 | Auto-save |
| 146 | Auto-detect tools |
| 147 | Confirm delete |
| 148 | Show advanced |
| 149 | Font size |
| 150 | Sidebar collapse |
| 151 | Keyboard shortcuts |
| 152 | Toast queue |
| 153 | Modal system |
| 154 | Smooth animations |
| 155 | Hover effects |
| 156 | Press effects |
| 157 | Loading states |
| 158 | Empty states |
| 159 | 2-pane layout |
| 160 | 3-pane layout |
| 161 | 1-pane layout |
| 162 | Folder tree browser |
| 163 | Complex preview tabs |
| 164 | Zoom preview |
| 165 | Batch ZIP export |
| 166 | Auto-update check |
| 167 | Platform detection |
| 168 | MIME type handling |
| 169 | Preview cache |
| 170 | send_file serving |
| 171 | Download results |
| 172 | Open folder tree |
| 173 | Bookmark folders |
| 174 | Import preset JSON |
| 175 | Export preset JSON |
| 176 | Setup wizard |
| 177 | Welcome flow |
| 178 | Feature discovery |
| 179 | Units B/KB/MB/GB/KiB/MiB/GiB |
| 180 | Extreme target 1KB |
| 181 | 4-phase extreme compression |
| 182 | Binary search quality |
| 183 | Modular fallback |
| 184 | Scale fallback |
| 185 | Dimension cap fallback |
| 186 | Tooltips on all settings |
| 187 | Quality explanation toast |
| 188 | Dark/light instant switch |
| 189 | Menu klik kanan |
| 190 | Nilai warna per bagian |
| 191 | Pipet warna |
| 192 | Buka lokasi hasil |
| 193 | Riwayat ekspor |
| 194 | Pilih banyak (Ctrl+klik) |
| 195 | Cari perintah (Ctrl+K) |
| 196 | Tutorial beranimasi |
| 197 | Sidebar sections |
| 198 | Version badge |
| 199 | Live feature count |

</details>

<details>
<summary><b>Rute API (96)</b></summary>

| Metode | Alamat | Fungsi | Baris |
|---|---|---|---|
| GET | `/` | `index` | 11468 |
| POST | `/api/adm2` | `api_adm2` | 4325 |
| POST | `/api/admin` | `api_admin` | 1492 |
| GET | `/api/asset/&lt;name>` | `api_asset` | 1353 |
| POST | `/api/auto` | `api_auto` | 1743 |
| POST | `/api/benchmark` | `api_benchmark` | 979 |
| POST | `/api/browse` | `api_browse` | 544 |
| POST | `/api/compare` | `api_compare` | 907 |
| POST | `/api/compress/pause` | `api_pause` | 869 |
| POST | `/api/compress/resume` | `api_resume` | 876 |
| POST | `/api/compress/start` | `api_start` | 782 |
| GET | `/api/compress/status` | `api_status` | 852 |
| POST | `/api/compress/stop` | `api_stop` | 882 |
| POST | `/api/contact-sheet` | `api_contact_sheet` | 997 |
| GET | `/api/contoh2/daftar` | `api_contoh_daftar` | 3977 |
| GET | `/api/contoh2/gambar` | `api_contoh_gambar` | 3982 |
| POST | `/api/contoh2/lab` | `api_contoh_lab` | 4035 |
| POST | `/api/contoh2/tambah` | `api_contoh_tambah` | 3994 |
| POST | `/api/dashboard` | `api_dashboard` | 1161 |
| POST | `/api/decompress` | `api_decompress` | 888 |
| POST | `/api/dialog` | `api_dialog` | 539 |
| GET | `/api/dl` | `api_dl` | 1523 |
| POST | `/api/editor/preview` | `api_editor_preview` | 954 |
| POST | `/api/editor/save` | `api_editor_save` | 965 |
| POST | `/api/example` | `api_example` | 1380 |
| POST | `/api/export/zip` | `api_export_zip` | 1140 |
| POST | `/api/export` | `api_export` | 1120 |
| GET | `/api/features` | `api_features` | 1292 |
| POST | `/api/files/clear` | `api_clear` | 693 |
| POST | `/api/files/duplicates` | `api_duplicates` | 723 |
| POST | `/api/files/remove` | `api_remove` | 698 |
| POST | `/api/files/sort` | `api_sort` | 708 |
| GET | `/api/files` | `api_files` | 704 |
| ROUTE | `/api/font` | `api_font` | 1476 |
| GET | `/api/gfont` | `api_gfont` | 1722 |
| POST | `/api/history/clear` | `api_history_clear` | 1273 |
| GET | `/api/history` | `api_history` | 1266 |
| ROUTE | `/api/image/&lt;token>` | `api_image` | 564 |
| GET | `/api/lang/&lt;code>` | `api_lang` | 1572 |
| GET | `/api/langs` | `api_langs` | 1568 |
| POST | `/api/live` | `api_live` | 1434 |
| POST | `/api/meta/all` | `api_meta_all` | 1704 |
| POST | `/api/meta` | `api_meta` | 1359 |
| POST | `/api/open` | `api_open` | 1278 |
| POST | `/api/paste` | `api_paste` | 735 |
| GET | `/api/pengumuman` | `api_pengumuman` | 4339 |
| POST | `/api/plugin/json` | `api_plugin_json` | 1540 |
| POST | `/api/plugin/rust` | `api_plugin_rust` | 1550 |
| POST | `/api/plugins` | `api_plugins` | 1462 |
| GET | `/api/presets` | `api_presets` | 1288 |
| POST | `/api/preview/detail` | `api_preview_detail` | 590 |
| POST | `/api/preview/load` | `api_preview_load` | 572 |
| GET | `/api/profiles` | `api_load_profiles` | 1252 |
| POST | `/api/profiles` | `api_save_profiles` | 1259 |
| POST | `/api/quality/feedback` | `api_quality_feedback` | 1029 |
| POST | `/api/reveal` | `api_reveal` | 1335 |
| POST | `/api/save/zip` | `api_save_zip` | 1320 |
| POST | `/api/scan` | `api_scan` | 633 |
| GET | `/api/settings/categories` | `api_settings_cat` | 1238 |
| POST | `/api/settings/categories` | `api_settings_cat_save` | 1245 |
| GET | `/api/settings` | `api_load_settings` | 1224 |
| POST | `/api/settings` | `api_save_settings` | 1231 |
| GET | `/api/snd/&lt;name>` | `api_snd` | 1512 |
| POST | `/api/social/add` | `api_social_add` | 1915 |
| GET | `/api/sound/&lt;name>` | `api_sound` | 1861 |
| POST | `/api/sound/add` | `api_sound_add` | 1867 |
| GET | `/api/sounds` | `api_sounds` | 1858 |
| GET | `/api/sys/daftar` | `api_sys_daftar` | 3309 |
| POST | `/api/sys/jalankan` | `api_sys_jalankan` | 3314 |
| GET | `/api/system` | `api_system` | 525 |
| GET | `/api/thumb` | `api_thumb` | 1528 |
| POST | `/api/tool` | `api_tool` | 1675 |
| GET | `/api/toolout` | `api_toolout` | 1691 |
| GET | `/api/tools` | `api_tools` | 1671 |
| GET | `/api/units` | `api_units` | 1296 |
| GET | `/api/update/check` | `api_update_check` | 534 |
| POST | `/api/upload` | `api_upload` | 673 |
| POST | `/api/watch/start` | `api_watch_start` | 1174 |
| GET | `/api/watch/status` | `api_watch_status` | 1217 |
| POST | `/api/watch/stop` | `api_watch_stop` | 1212 |
| POST | `/api/welcome/complete` | `api_welcome_complete` | 1309 |
| GET | `/api/welcome/status` | `api_welcome_status` | 1300 |
| GET | `/api/zx/akar` | `api_zx_akar` | 2177 |
| GET | `/api/zx/bagikan` | `api_zx_bagikan` | 2011 |
| GET | `/api/zx/berkas` | `api_zx_berkas` | 2208 |
| POST | `/api/zx/daya` | `api_zx_daya` | 2020 |
| POST | `/api/zx/efek` | `api_zx_efek` | 2138 |
| POST | `/api/zx/kode` | `api_zx_kode` | 2238 |
| GET | `/api/zx/meta` | `api_zx_meta` | 2049 |
| GET | `/api/zx/perintah/semua` | `api_zx_semua` | 1983 |
| POST | `/api/zx/perintah` | `api_zx_perintah` | 1978 |
| POST | `/api/zx/premium/massal` | `api_zx_massal` | 2265 |
| POST | `/api/zx/premium` | `api_zx_premium` | 2257 |
| GET | `/api/zx/social` | `api_zx_social` | 2044 |
| GET | `/api/zx/spek` | `api_zx_spek` | 2126 |
| POST | `/api/zx/zona` | `api_zx_zona` | 2219 |

</details>

<details>
<summary><b>Animasi CSS di aplikasi (85)</b></summary>

| Baris | Nama |
|---|---|
| 1099 | `up` |
| 4401 | `pulseDot` |
| 4461 | `pageIn` |
| 4468 | `cardIn` |
| 4561 | `rowIn` |
| 4680 | `pulse` |
| 4696 | `modalIn` |
| 4729 | `toastIn` |
| 4818 | `draw` |
| 4819 | `spin` |
| 5574 | `toastOut` |
| 6776 | `bob` |
| 6782 | `sweep` |
| 6865 | `di` |
| 6932 | `ink` |
| 7178 | `hop` |
| 7292 | `zxFade` |
| 7292 | `zxIn` |
| 7292 | `zxOut` |
| 7292 | `zxRow` |
| 7378 | `zxLine` |
| 7407 | `zxUp` |
| 7408 | `zwHuruf` |
| 7409 | `zwIsi` |
| 7410 | `zwBuka` |
| 7411 | `zwGambar` |
| 7412 | `zwTerbit` |
| 7413 | `zwPutar` |
| 7414 | `zwOmbak` |
| 7415 | `zwTerbang` |
| 7416 | `zwPindai` |
| 7417 | `zwMasuk` |
| 7418 | `zwMuat` |
| 7419 | `zwRiak` |
| 7423 | `zxDraw` |
| 7428 | `zxUse` |
| 7429 | `zxWig` |
| 7429 | `zxPop` |
| 7433 | `zxBg` |
| 7440 | `zxFlag` |
| 7590 | `zxGrow` |
| 7599 | `zxFloat` |
| 7599 | `zxBeat` |
| 7627 | `zin` |
| 7635 | `zout` |
| 7730 | `zlompat` |
| 7731 | `zputar` |
| 7732 | `zgoyang` |
| 7733 | `zbalik` |
| 7927 | `zku` |
| 7984 | `zmenu` |
| 8011 | `zbuka` |
| 8116 | `zbulat` |
| 8121 | `zitem` |
| 8186 | `zikon` |
| 8189 | `ztumbuh` |
| 8257 | `zgaris` |
| 8257 | `zdenyut` |
| 8259 | `zmuncul` |
| 8260 | `zkedip` |
| 8261 | `zgambar` |
| 8356 | `zvMasuk` |
| 8374 | `zvKilau` |
| 8375 | `zvTampil` |
| 8383 | `zvGaris` |
| 8401 | `zvNaik` |
| 8405 | `zvTurun` |
| 8416 | `zvDenyut` |
| 8778 | `dkDock` |
| 8779 | `dkIkon` |
| 8839 | `zdMuncul` |
| 8840 | `zdNaik` |
| 8841 | `zdGeser` |
| 8842 | `zdPutar` |
| 8843 | `zdGelombang` |
| 8844 | `zdPanah` |
| 8845 | `zdGambar` |
| 8846 | `zdGoyang` |
| 8847 | `zdPercik` |
| 11273 | `zbMasuk` |
| 11291 | `zbPindai` |
| 11292 | `zbGambar` |
| 11293 | `zmMuncul` |
| 11296 | `zmIsi` |
| 11297 | `zmPutar` |

</details>

<details>
<summary><b>Fungsi Python (396)</b></summary>

| Baris | Fungsi | Keterangan |
|---|---|---|
| 111 | `find_bin` | utilities |
| 123 | `probe_bin` |  |
| 134 | `notify` | Desktop notification. Returns True if sent. |
| 147 | `_hex_rgb` |  |
| 153 | `_watermark` |  |
| 170 | `_resize` |  |
| 182 | `parse_target_size` | Parse target size with unit. Returns bytes. |
| 216 | `_run_cjxl` |  |
| 233 | `_do_compress` |  |
| 285 | `_pad_jxl` | Besarkan file .jxl sampai tepat `target` byte lewat box kosong. Piksel tidak disentuh. |
| 313 | `compress_to_size` | Atur ukuran file tanpa menurunkan kualitas: selalu lossless, tanpa resize. |
| 343 | `_ukuran_pas` |  |
| 348 | `compress_one` | Normal compression with optional target size (binary search quality). |
| 356 | `compress_to_target` | Extreme compression to hit target size. |
| 415 | `decompress_one` |  |
| 443 | `iter_files` |  |
| 453 | `dialog_pick` |  |
| 489 | `__init__` |  |
| 510 | `_ok` |  |
| 511 | `_err` |  |
| 515 | `_cache_image` |  |
| 525 | `api_system` | system |
| 534 | `api_update_check` |  |
| 539 | `api_dialog` |  |
| 544 | `api_browse` |  |
| 564 | `api_image` | image serving |
| 572 | `api_preview_load` | preview |
| 590 | `api_preview_detail` |  |
| 633 | `api_scan` | files |
| 648 | `_jenis_isi` | Kenali jenis gambar dari byte awal, bukan dari nama file. |
| 659 | `_cek_gambar` | Kembalikan pesan galat, atau "" kalau file bisa dipakai. |
| 673 | `api_upload` |  |
| 693 | `api_clear` |  |
| 698 | `api_remove` |  |
| 704 | `api_files` |  |
| 708 | `api_sort` |  |
| 723 | `api_duplicates` |  |
| 735 | `api_paste` |  |
| 758 | `_parse_opts` | compression |
| 782 | `api_start` |  |
| 803 | `_worker_run` |  |
| 829 | `_record_history` |  |
| 852 | `api_status` |  |
| 869 | `api_pause` |  |
| 876 | `api_resume` |  |
| 882 | `api_stop` |  |
| 888 | `api_decompress` | decompress / compare / editor |
| 907 | `api_compare` |  |
| 933 | `_apply_editor` |  |
| 954 | `api_editor_preview` |  |
| 965 | `api_editor_save` |  |
| 979 | `api_benchmark` | benchmark / contact-sheet / quality |
| 997 | `api_contact_sheet` |  |
| 1029 | `api_quality_feedback` |  |
| 1054 | `_export_csv` | export |
| 1066 | `_export_json` |  |
| 1075 | `_export_html` |  |
| 1120 | `api_export` |  |
| 1140 | `api_export_zip` |  |
| 1161 | `api_dashboard` |  |
| 1174 | `api_watch_start` | watch |
| 1186 | `_watch_loop` |  |
| 1212 | `api_watch_stop` |  |
| 1217 | `api_watch_status` |  |
| 1224 | `api_load_settings` | settings / profiles / history |
| 1231 | `api_save_settings` |  |
| 1238 | `api_settings_cat` |  |
| 1245 | `api_settings_cat_save` |  |
| 1252 | `api_load_profiles` |  |
| 1259 | `api_save_profiles` |  |
| 1266 | `api_history` |  |
| 1273 | `api_history_clear` |  |
| 1278 | `api_open` |  |
| 1288 | `api_presets` |  |
| 1292 | `api_features` |  |
| 1296 | `api_units` |  |
| 1300 | `api_welcome_status` |  |
| 1309 | `api_welcome_complete` |  |
| 1320 | `api_save_zip` |  |
| 1335 | `api_reveal` |  |
| 1353 | `api_asset` |  |
| 1359 | `api_meta` |  |
| 1380 | `api_example` |  |
| 1409 | `_guard` |  |
| 1427 | `_track` |  |
| 1434 | `api_live` |  |
| 1462 | `api_plugins` |  |
| 1476 | `api_font` |  |
| 1492 | `api_admin` |  |
| 1508 | `_result` | tambahan v14 |
| 1512 | `api_snd` |  |
| 1523 | `api_dl` |  |
| 1528 | `api_thumb` |  |
| 1540 | `api_plugin_json` |  |
| 1550 | `api_plugin_rust` |  |
| 1568 | `api_langs` |  |
| 1572 | `api_lang` |  |
| 1583 | `_tools` | 100+ alat |
| 1586 | `add` |  |
| 1587 | `rgb` |  |
| 1588 | `mat` |  |
| 1589 | `ch` |  |
| 1590 | `pix` |  |
| 1591 | `noise` |  |
| 1592 | `vig` |  |
| 1622 | `ratio` |  |
| 1625 | `mask` |  |
| 1638 | `grid` |  |
| 1644 | `mirrorjoin` |  |
| 1647 | `cut` |  |
| 1665 | `_paste` |  |
| 1671 | `api_tools` |  |
| 1675 | `api_tool` |  |
| 1691 | `api_toolout` |  |
| 1704 | `api_meta_all` |  |
| 1722 | `api_gfont` |  |
| 1725 | `get` |  |
| 1743 | `api_auto` | asisten otomatis (aturan, bukan model AI) |
| 1759 | `_variants` | variasi alat (1000+) |
| 1761 | `add` |  |
| 1770 | `size` |  |
| 1783 | `_more_tools` |  |
| 1786 | `add` |  |
| 1795 | `hue` |  |
| 1800 | `temp` |  |
| 1808 | `fade` |  |
| 1812 | `rounded` |  |
| 1837 | `_sounds` |  |
| 1841 | `_chime` |  |
| 1858 | `api_sounds` |  |
| 1861 | `api_sound` |  |
| 1867 | `api_sound_add` |  |
| 1896 | `_fill_social` |  |
| 1915 | `api_social_add` |  |
| 1928 | `_zx_tools` | ZX: alat baru, metadata, perintah |
| 1931 | `add` |  |
| 1932 | `sketsa` |  |
| 1935 | `tilt` |  |
| 1938 | `glitch` |  |
| 1940 | `polaroid` |  |
| 1942 | `kolase` |  |
| 1946 | `palet` |  |
| 1949 | `banding` |  |
| 1952 | `histo` |  |
| 1969 | `ico` |  |
| 1978 | `api_zx_perintah` |  |
| 1983 | `api_zx_semua` |  |
| 1989 | `_daya_os` |  |
| 2002 | `_hidupkan_ulang` |  |
| 2011 | `api_zx_bagikan` | Sengaja tidak masuk REMOTE_OK: hanya bisa dipakai dari komputer ini |
| 2020 | `api_zx_daya` |  |
| 2044 | `api_zx_social` |  |
| 2049 | `api_zx_meta` |  |
| 2072 | `_zx_jxl` | ZX: alat JXL |
| 2075 | `jalan` |  |
| 2079 | `enc` |  |
| 2083 | `dec` |  |
| 2087 | `add` |  |
| 2091 | `kecil` |  |
| 2094 | `target` |  |
| 2103 | `psnr` |  |
| 2106 | `tabel` |  |
| 2113 | `selisih` |  |
| 2116 | `banding` |  |
| 2126 | `api_zx_spek` | ZX: spek perangkat |
| 2138 | `api_zx_efek` | ZX: 10.000 kombinasi efek |
| 2155 | `_zx_detail` | ZX: alat detail & metadata akar |
| 2158 | `add` |  |
| 2166 | `vinyet` |  |
| 2170 | `_lembar` |  |
| 2177 | `api_zx_akar` |  |
| 2208 | `api_zx_berkas` | ZX: berkas, 3000 zona, editor kode |
| 2219 | `api_zx_zona` |  |
| 2238 | `api_zx_kode` |  |
| 2257 | `api_zx_premium` |  |
| 2265 | `api_zx_massal` |  |
| 2297 | `fitur` | Daftarkan satu fitur. masukan = (kunci, label, awal, jenis). |
| 2299 | `bungkus` |  |
| 2310 | `_ukuran` | pembantu |
| 2318 | `_durasi` |  |
| 2327 | `_angka` |  |
| 2334 | `_folder` |  |
| 2341 | `_berkas` |  |
| 2348 | `_telusur` | Telusuri file tanpa mengikuti tautan simbolik, berhenti di batas. |
| 2365 | `_sha` |  |
| 2373 | `_riwayat` |  |
| 2380 | `_memori` | Total dan sisa RAM dalam byte, tanpa pustaka tambahan. |
| 2406 | `os_info` |  |
| 2412 | `cpu_info` |  |
| 2422 | `ram_info` |  |
| 2429 | `nama_komputer` |  |
| 2435 | `python_info` |  |
| 2441 | `path_env` |  |
| 2447 | `lama_aplikasi` |  |
| 2453 | `beban` |  |
| 2462 | `pengodean` |  |
| 2469 | `proses` |  |
| 2480 | `ruang_disk` |  |
| 2487 | `semua_drive` |  |
| 2500 | `ukuran_folder` |  |
| 2508 | `file_terbesar` |  |
| 2514 | `statistik_ekstensi` |  |
| 2524 | `file_lama` |  |
| 2532 | `folder_kosong` |  |
| 2544 | `file_kembar` |  |
| 2569 | `hitung_gambar` |  |
| 2579 | `perkiraan_muat` |  |
| 2590 | `_buka` |  |
| 2595 | `ringkas_gambar` |  |
| 2602 | `rasio_aspek` |  |
| 2613 | `ukuran_cetak` |  |
| 2622 | `entropi` |  |
| 2629 | `ketajaman` |  |
| 2639 | `jumlah_warna` |  |
| 2648 | `transparansi` |  |
| 2660 | `ukuran_mentah` |  |
| 2668 | `_dhash` |  |
| 2676 | `sidik` |  |
| 2681 | `kemiripan` |  |
| 2692 | `status_cjxl` |  |
| 2698 | `status_djxl` |  |
| 2704 | `jenis_jxl` |  |
| 2714 | `kotak_jxl` |  |
| 2736 | `q_ke_d` |  |
| 2749 | `susun_perintah` |  |
| 2757 | `calon_konversi` |  |
| 2768 | `total_hemat` |  |
| 2778 | `sesi_terbaik` |  |
| 2784 | `tabel_preset` |  |
| 2795 | `hash_teks` |  |
| 2801 | `b64_sandi` |  |
| 2806 | `b64_urai` |  |
| 2812 | `rapikan_json` |  |
| 2817 | `hitung_kata` |  |
| 2826 | `buat_uuid` |  |
| 2831 | `slug` |  |
| 2836 | `url_sandi` |  |
| 2841 | `ubah_huruf` |  |
| 2847 | `urut_baris` |  |
| 2860 | `sandi_acak` |  |
| 2867 | `frasa_sandi` |  |
| 2874 | `kekuatan` |  |
| 2884 | `hash_file` |  |
| 2890 | `cocok_hash` |  |
| 2896 | `hmac_teks` |  |
| 2901 | `pin_acak` |  |
| 2907 | `cek_ekstensi` |  |
| 2922 | `_gps` |  |
| 2928 | `cek_gps` |  |
| 2933 | `derajat` |  |
| 2941 | `salinan_bersih` |  |
| 2958 | `satuan_data` |  |
| 2964 | `panjang` |  |
| 2970 | `suhu` |  |
| 2976 | `basis` |  |
| 2982 | `romawi` |  |
| 2992 | `_bilang` |  |
| 3012 | `terbilang` |  |
| 3021 | `waktu_unduh` |  |
| 3027 | `px_cm` |  |
| 3033 | `warna` |  |
| 3045 | `kontras` |  |
| 3046 | `lum` |  |
| 3062 | `_tanggal` |  |
| 3074 | `_pasaran` |  |
| 3080 | `jam_indonesia` |  |
| 3086 | `selisih` |  |
| 3092 | `tambah_hari` |  |
| 3098 | `weton` |  |
| 3104 | `kalender` |  |
| 3109 | `unix` |  |
| 3116 | `nomor_minggu` |  |
| 3122 | `sisa_tahun` |  |
| 3131 | `kabisat` |  |
| 3138 | `perkiraan_selesai` |  |
| 3147 | `_ip_lokal` |  |
| 3157 | `ip_lokal` |  |
| 3162 | `cari_dns` |  |
| 3169 | `cek_port` |  |
| 3178 | `port_umum` |  |
| 3188 | `bedah_url` |  |
| 3195 | `subnet` |  |
| 3202 | `status_http` |  |
| 3209 | `tipe_mime` |  |
| 3217 | `tautan_hp` |  |
| 3224 | `daftar_rute` |  |
| 3236 | `ukuran_cache` |  |
| 3242 | `bersihkan_cache` |  |
| 3250 | `file_data` |  |
| 3255 | `cadangkan` |  |
| 3266 | `pustaka` |  |
| 3273 | `daftar_thread` |  |
| 3278 | `rapikan_memori` |  |
| 3283 | `periksa_kode` |  |
| 3290 | `statistik_kode` |  |
| 3299 | `file_sementara` |  |
| 3309 | `api_sys_daftar` |  |
| 3314 | `api_sys_jalankan` |  |
| 3347 | `contoh` |  |
| 3348 | `bungkus` |  |
| 3354 | `_rgbh` |  |
| 3358 | `_campur` |  |
| 3362 | `_tangga` | Warna pada posisi 0..1 sepanjang palet. |
| 3369 | `_lut` |  |
| 3373 | `_warnai` | Gambar abu-abu menjadi berwarna mengikuti palet. |
| 3380 | `_latar` |  |
| 3386 | `_bidang` | Hitung fn(x, y) -> 0..1 pada resolusi kecil lalu perbesar. |
| 3395 | `_petak` |  |
| 3403 | `kawung` | Nusantara |
| 3408 | `satu` |  |
| 3420 | `parang` |  |
| 3439 | `mega_mendung` |  |
| 3445 | `awan` |  |
| 3467 | `truntum` |  |
| 3472 | `bintang` |  |
| 3481 | `satu` |  |
| 3489 | `lurik` |  |
| 3503 | `songket` |  |
| 3509 | `satu` |  |
| 3525 | `terasering` |  |
| 3540 | `candi` |  |
| 3561 | `gunung` | Pemandangan |
| 3576 | `kota` |  |
| 3599 | `laut` |  |
| 3616 | `bintang_malam` |  |
| 3628 | `_lolos` | Matematika |
| 3640 | `mandelbrot` |  |
| 3647 | `julia` |  |
| 3654 | `kapal_api` |  |
| 3660 | `newton` |  |
| 3664 | `f` |  |
| 3678 | `interferensi` |  |
| 3685 | `plasma` |  |
| 3692 | `voronoi` |  |
| 3696 | `f` |  |
| 3703 | `phyllotaxis` |  |
| 3718 | `pohon` |  |
| 3723 | `cabang` |  |
| 3736 | `sierpinski` |  |
| 3740 | `segitiga` |  |
| 3753 | `pakis` |  |
| 3774 | `rule30` |  |
| 3790 | `kehidupan` |  |
| 3807 | `truchet` | Geometri |
| 3813 | `satu` |  |
| 3826 | `labirin` |  |
| 3856 | `terowongan` |  |
| 3868 | `bola` |  |
| 3885 | `mosaik` |  |
| 3903 | `uji_gradasi` | Uji kompresi |
| 3912 | `siemens` |  |
| 3924 | `zona` |  |
| 3931 | `teks_layar` |  |
| 3945 | `derau` |  |
| 3951 | `bagan_warna` |  |
| 3964 | `_buat_contoh` | API |
| 3977 | `api_contoh_daftar` |  |
| 3982 | `api_contoh_gambar` |  |
| 3994 | `api_contoh_tambah` |  |
| 4011 | `_psnr` |  |
| 4017 | `_sandikan` | Kembalikan (ukuran_byte, gambar_hasil_urai). |
| 4035 | `api_contoh_lab` |  |
| 4069 | `_catat_mulai` |  |
| 4076 | `_catat_selesai` |  |
| 4090 | `aksi` |  |
| 4091 | `bungkus` |  |
| 4097 | `_catat` |  |
| 4101 | `_dalam_dl` | Hanya nama file polos di dalam folder hasil; menolak jalur lain. |
| 4111 | `_adm_dasbor` |  |
| 4127 | `_adm_statistik` |  |
| 4134 | `_adm_log` |  |
| 4141 | `_adm_galat` |  |
| 4146 | `_adm_hasil` |  |
| 4154 | `_adm_hapus` |  |
| 4166 | `_adm_zip` |  |
| 4179 | `_adm_perawatan` |  |
| 4189 | `_adm_umumkan` |  |
| 4197 | `_adm_data` |  |
| 4207 | `_adm_simpan_data` |  |
| 4220 | `_adm_preset` |  |
| 4238 | `_adm_hapus_preset` |  |
| 4250 | `_adm_daftar_preset` |  |
| 4255 | `_adm_riwayat` |  |
| 4261 | `_adm_diagnosa` |  |
| 4262 | `uji` |  |
| 4269 | `tulis` |  |
| 4275 | `pillow` |  |
| 4293 | `_adm_laporan` |  |
| 4301 | `_adm_jejak` |  |
| 4306 | `_adm_reset` |  |
| 4314 | `_adm_kosong` |  |
| 4325 | `api_adm2` |  |
| 4339 | `api_pengumuman` |  |
| 11454 | `_zx_publik` | Saat diakses lewat internet, hanya halaman depan yang boleh dibuka |
| 11468 | `index` |  |
| 11501 | `_csp` |  |

</details>

<h2>Bahasa pemrograman</h2>

<img src="assets/bahasa.svg" alt="JavaScript 73,1%, Python 17,4%, CSS 6,7%, HTML 2,8%" width="100%">

<img src="assets/gelombang.svg" alt="" width="100%">

<h2>Kreator</h2>

<div align="center">

<img src="assets/logo.svg" alt="Logo GoJXL" width="140">

<a href="https://x.com/zensofst_"><img src="https://img.shields.io/badge/X-@zensofst__-000000?style=for-the-badge&logo=x"></a>
<a href="https://www.instagram.com/zensofst_"><img src="https://img.shields.io/badge/Instagram-@zensofst__-E4405F?style=for-the-badge&logo=instagram&logoColor=white"></a>
<a href="https://www.tiktok.com/@zensofst_"><img src="https://img.shields.io/badge/TikTok-@zensofst__-010101?style=for-the-badge&logo=tiktok"></a>
<a href="https://www.youtube.com/@zensofst_"><img src="https://img.shields.io/badge/YouTube-@zensofst__-FF0000?style=for-the-badge&logo=youtube&logoColor=white"></a>

**Dibuat di Indonesia dengan sepenuh hati oleh Zensofst_**

Lisensi MIT

</div>
