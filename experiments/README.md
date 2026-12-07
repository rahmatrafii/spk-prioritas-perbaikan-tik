# Eksperimen klasifikasi

Program pelatihan akan dibuat sebagai paket Cargo terpisah di direktori ini ketika F-07 dan F-08 dikerjakan. SmartCore digunakan untuk Decision Tree dan Burn untuk jaringan saraf Backpropagation. Dengan pemisahan ini, build web tidak menarik dependensi pelatihan ke browser.

| Lokasi | Isi |
| --- | --- |
| `data/` | Dataset lokal dari penilaian nyata yang diizinkan dan dilengkapi jejak sumber. |
| `artifacts/` | Pembagian latih dan uji, metrik, serta model yang dihasilkan. |

Kedua direktori data diabaikan Git. Gunakan fitur dalam urutan versi kriteria yang disepakati. Setiap split memakai baris uji yang sama untuk kedua model. Catat seed, versi dataset, versi aturan label, dan prapemrosesan. Gunakan kriteria penerimaan F-07 sampai F-10 di [PRD](../docs/PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md) sebagai acuan.
