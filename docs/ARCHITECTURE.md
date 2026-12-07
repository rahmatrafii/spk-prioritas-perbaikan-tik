# Arsitektur SPK Lab TIK

Satu aplikasi Rust melayani halaman Leptos SSR dan fungsi server melalui Axum. Browser memuat CSS dan WebAssembly untuk tampilan dan interaksi. Axum mengakses PostgreSQL melalui SQLx. Detail kebutuhan dan skema data ada di [PRD](PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md).

| Lokasi | Tanggung jawab |
| --- | --- |
| [`src/main.rs`](../src/main.rs) | Inisialisasi server Axum, koneksi database, dan rute Leptos. |
| [`src/app.rs`](../src/app.rs), [`src/lib.rs`](../src/lib.rs), dan [`style/`](../style/) | Tampilan bersama untuk SSR dan browser, hidrasi, dan CSS. |
| [`src/server/`](../src/server/) | Kode yang berjalan di server, termasuk akses database. Sesi, pemeriksaan peran, dan pemuatan model masuk ke bagian ini saat diimplementasikan. |
| [`migrations/`](../migrations/) | Migrasi PostgreSQL. Migrasi pertama menyiapkan tiga peran aplikasi. |
| [`experiments/`](../experiments/) | Tempat program pelatihan lokal SmartCore dan Burn. Aplikasi web memuat artefak model untuk prediksi. |

## Batas data dan perhitungan

- Jaga modul Weighted Product sebagai perhitungan Rust yang bisa diuji dengan input langsung. Simpan versi kriteria, alternatif yang dipakai, dan hasil setiap proses di PostgreSQL.
- Gunakan versi kriteria yang sama untuk semua penilaian dalam satu proses WP. Cocokkan versi, urutan fitur, dan skala sebelum model aktif dipakai untuk prediksi.
- Periksa sesi dan peran di fungsi server sebelum membaca atau mengubah data operasional. Terapkan pembatasan sesuai matriks akses PRD.

## Pengembangan dan deployment

Gunakan PostgreSQL dari Docker Compose saat pengembangan lokal. Target deployment adalah satu container Docker di Vercel Hobby yang berisi binary Axum dan aset Leptos. GitHub menyimpan sumber kode. Neon Free menyediakan PostgreSQL melalui `DATABASE_URL` yang disimpan sebagai variabel lingkungan. Jalankan migrasi SQLx untuk database tujuan. [Setup lokal](../README.md) · [Keputusan deployment](PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md#12-arsitektur-dan-deployment)
