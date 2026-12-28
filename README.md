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

## Apa itu GoJXL?

GoJXL adalah aplikasi untuk mengompres, membuka kembali, dan membandingkan gambar **JPEG XL (`.jxl`)**. Jalan sebagai jendela desktop atau di browser, dengan tampilan ala sistem operasi: bilah menu, jendela, dock, dan panel yang bisa diubah ukurannya.

**Daftar isi:** [Tampilan](#tampilan) · [Alur](#alur-kerja) · [Fitur](#fitur) · [Perintah](#perintah-bahasa-indonesia) · [Preset](#preset) · [Pasang](#pasang-dan-jalankan) · [Kode](#bahasa-pemrograman) · [Media sosial](#kreator)

## Tampilan

<img src="assets/layar-pembuka.png" alt="Layar pembuka" width="100%">

<p align="center"><sub>Layar pembuka</sub></p>

<img src="assets/layar-sumber.png" alt="Sumber: pilih file, daftar, dan pratinjau" width="100%">

<p align="center"><sub>Sumber: pilih file, daftar, dan pratinjau</sub></p>

<img src="assets/layar-hasil.png" alt="Hasil: ukuran sebelum dan sesudah, rasio, waktu, ekspor" width="100%">

<p align="center"><sub>Hasil: ukuran sebelum dan sesudah, rasio, waktu, ekspor</sub></p>

## Alur kerja

<img src="assets/alur.svg" alt="Pilih gambar, cek isi file, atur preset, encode, hasil" width="100%">

```mermaid
flowchart LR
  A[Antarmuka HTML/CSS/JS] -->|/api| B[Flask]
  B --> C[cjxl]
  B --> D[djxl]
  B --> E[Pillow]
  A --> F[perintah_id.py]
```

## Fitur

| Bidang | Isi |
|---|---|
| Input | Pilih file, folder, tempel clipboard, seret-lepas, cari duplikat. JPG, PNG, WebP, BMP, TIFF, GIF, JXL |
| Kompresi | Preset, kualitas, effort, skala, lebar maksimum, lossless, target ukuran file, jeda/lanjut/stop |
| Decode | JXL kembali ke gambar biasa |
| Analisis | Pratinjau, info, EXIF, histogram, palet, bandingkan, benchmark |
| Ekspor | CSV, JSON, laporan HTML, ZIP semua JXL, contact sheet |
| Otomatisasi | Pantau folder (watch), mode otomatis, profil, riwayat |
| Tampilan | 100 tema warna, gaya OS (macOS, Fedora, Ubuntu, Mint, Arch, dll.), Google Fonts, 1–6 panel |
| Bahasa | Daftar 110 bahasa dunia dan 110 bahasa daerah (terjemahan antarmuka belum tersedia untuk semuanya) |
| Alat | Halaman Alat berisi ribuan entri, termasuk 100 alat sistem |
| Suara | Nada bawaan dan suara buatan kreator lain yang bisa ditambahkan |
| Ponsel | Mode `--hp` dengan PIN |

## Perintah bahasa Indonesia

<img src="assets/perintah.svg" alt="Contoh perintah bahasa Indonesia" width="100%">

`perintah_id.py` mengenali **99.803 entri perintah** hasil kombinasi kata kerja, parameter, preset, dan saklar. Rangkai beberapa perintah dengan `lalu`, `kemudian`, atau `;`.

| Ketik | Hasil |
|---|---|
| `buka hasil` | Pindah ke halaman Hasil |
| `preset web` | Pakai preset Web |
| `gaya fedora` | Ganti gaya tampilan |
| `bayangan 70` | Atur bayangan jendela |

## Preset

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

## Pasang dan jalankan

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

## Struktur proyek

```text
ZenJXL2.py        server Flask + antarmuka
perintah_id.py    mesin perintah
tema100.json      100 tema
lang_en.json      bahasa Inggris
lang_jv.json      bahasa Jawa
social.json       akun kreator
assets/           logo, animasi SVG, tangkapan layar
```

## Bahasa pemrograman

<img src="assets/bahasa.svg" alt="JavaScript 73,1%, Python 17,4%, CSS 6,7%, HTML 2,8%" width="100%">

<img src="assets/gelombang.svg" alt="" width="100%">

## Kreator

<div align="center">

<img src="assets/logo.svg" alt="Logo GoJXL" width="140">

<a href="https://x.com/zensofst_"><img src="https://img.shields.io/badge/X-@zensofst__-000000?style=for-the-badge&logo=x"></a>
<a href="https://www.instagram.com/zensofst_"><img src="https://img.shields.io/badge/Instagram-@zensofst__-E4405F?style=for-the-badge&logo=instagram&logoColor=white"></a>
<a href="https://www.tiktok.com/@zensofst_"><img src="https://img.shields.io/badge/TikTok-@zensofst__-010101?style=for-the-badge&logo=tiktok"></a>
<a href="https://www.youtube.com/@zensofst_"><img src="https://img.shields.io/badge/YouTube-@zensofst__-FF0000?style=for-the-badge&logo=youtube&logoColor=white"></a>

**Dibuat di Indonesia dengan sepenuh hati oleh Zensofst_**

Lisensi MIT

</div>
