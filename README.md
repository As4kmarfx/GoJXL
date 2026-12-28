<div align="center">

<!-- Language Switcher -->
<a href="README.md"><kbd>🇮🇩 Indonesia</kbd></a> &nbsp;·&nbsp;
<a href="README.en.md"><kbd>🇬🇧 English</kbd></a> &nbsp;·&nbsp;
<a href="README.jv.md"><kbd>🟦 Basa Jawa</kbd></a>

<br><br>

<!-- Animated Hero SVG (upload ke assets/gojxl-hero.svg) -->
<img src="assets/gojxl-hero.svg" alt="GoJXL Animated Banner" width="100%" />

<h1>GoJXL</h1>

<p><b>Encoder &amp; Decoder JPEG XL (JXL) berbahasa Indonesia — Web GUI + Desktop Hybrid.</b><br/>
Ngobrol pakai bahasa Indonesia, kompres gambar pakai standar JPEG XL modern.</p>

<!-- Custom Badges (palet konsisten: slate #1e293b, indigo #6366f1, amber #f59e0b) -->
<p>
  <img src="https://img.shields.io/badge/Python-3.11+-1e293b?style=for-the-badge&logo=python&logoColor=f59e0b" />
  <img src="https://img.shields.io/badge/Flask-Web%20%2B%20Desktop-6366f1?style=for-the-badge&logo=flask&logoColor=white" />
  <img src="https://img.shields.io/badge/JPEG%20XL-libjxl-f59e0b?style=for-the-badge&logo=image&logoColor=1e293b" />
  <img src="https://img.shields.io/badge/License-MIT-1e293b?style=for-the-badge" />
</p>
<p>
  <a href="https://gojxl.onrender.com"><img src="https://img.shields.io/badge/LIVE%20DEMO-Render-6366f1?style=for-the-badge&logo=render&logoColor=white" /></a>
  <img src="https://img.shields.io/badge/Bahasa-ID%20%7C%20EN%20%7C%20JV-f59e0b?style=for-the-badge" />
  <img src="https://img.shields.io/badge/Perintah-100.000%2B%20Parser-1e293b?style=for-the-badge" />
</p>

</div>

---

## 📌 Apa itu GoJXL?

**GoJXL** adalah aplikasi hibrida (Web Flask + wrapper Desktop via `flaskwebgui`) untuk mengonversi, mendekode, dan menganalisis gambar **JPEG XL (`.jxl`)**. 

Berbeda dari GUI encoder biasa, GoJXL punya **mesin perintah bahasa Indonesia** (`perintah_id.py`) berisi lebih dari **100.000 variasi perintah** hasil kombinasi kata kerja, parameter, preset, dan saklar — jadi kamu bisa mengatur encoding, tema UI, hingga pipeline HDR tanpa hafal flag CLI yang rumit.

> Cocok buat yang pengin ngompres gambar sekecil mungkin tanpa ribet ngetik `cjxl input.png output.jxl -d 1.0 -e 7 --epf=2 ...` panjang-panjang.

---

## 🖥️ Pratinjau Antarmuka (GUI & Alur Kerja)

### Simulasi Tampilan Terminal / Panel Perintah

```text
┌──────────────────────────────────────────────────────────────────────┐
│  GoJXL Web  ·  v2.0  ·  [ source ]  [ results ]  [ settings ]       │
├──────────────────────────────────────────────────────────────────────┤
│  Command Bar:                                                        │
│  > gaya fedora lalu bayangan 70 lalu buka pengaturan                 │
│                                                                      │
│  Parsed:                                                             │
│  ├─ [tema]   OS preset   -> fedora                                   │
│  ├─ [atur]   shadow      -> 70                                       │
│  └─ [nav]    halaman     -> settings                                 │
├──────────────────────────────────────────────────────────────────────┤
│  Pipeline Panel:                                                     │
│  [ Input: foto.png ] ──▶ [ cjxl / encoder ] ──▶ [ foto.jxl ]         │
│  Kualitas: 90  ·  Effort: 7  ·  Metrik: SSIMULACRA2 / Butteraugli    │
└──────────────────────────────────────────────────────────────────────┘
