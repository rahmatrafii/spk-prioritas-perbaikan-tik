# Arsitektur SPK Lab TIK

Satu aplikasi Rust melayani halaman Leptos SSR dan fungsi server melalui Axum. Browser memuat CSS dan WebAssembly untuk tampilan dan interaksi. Axum mengakses PostgreSQL melalui SQLx. Detail kebutuhan dan skema data ada di [PRD](PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md).

| Lokasi | Tanggung jawab |
| --- | --- |
| [`src/main.rs`](../src/main.rs) | Inisialisasi server Axum, koneksi database, dan rute Leptos. |
| [`src/app.rs`](../src/app.rs), [`src/lib.rs`](../src/lib.rs), dan [`style/`](../style/) | Tampilan bersama untuk SSR dan browser, hidrasi, dan CSS. |
| [`src/server/`](../src/server/) | Akses database, sesi, pemeriksaan peran, operasi perangkat serta laporan WP. |
| [`src/server/ui.rs`](../src/server/ui.rs), [`src/icons.rs`](../src/icons.rs) dan [`src/server/ui.js`](../src/server/ui.js) | Navigasi sesuai izin, ikon SVG lokal, pengendalian kirim ganda dan menu layar kecil. Formulir SSR tetap dapat dikirim tanpa JavaScript. Skrip pendukung diizinkan lewat hash SHA-256 pada CSP. |
| [`src/server/dashboard.rs`](../src/server/dashboard.rs) | Ringkasan, aktivitas tujuh hari dalam WIB, prioritas dan riwayat WP serta status model. Semua panel memakai satu transaksi baca agar angka konsisten. |
| [`src/server/learning/`](../src/server/learning/) | Penerbitan dataset, pemuatan model, prediksi, evaluasi, dan pembandingan manual dengan pemeriksaan sesi dan izin. |
| [`migrations/`](../migrations/) | Migrasi PostgreSQL. Migrasi pertama menyiapkan tiga peran aplikasi. |
| [`experiments/`](../experiments/) | Tempat program pelatihan lokal SmartCore dan Burn. Aplikasi web memuat artefak model untuk prediksi. |

## Batas data dan perhitungan

- Jaga modul Weighted Product sebagai perhitungan Rust yang bisa diuji dengan input langsung. Simpan versi kriteria, alternatif yang dipakai, dan hasil setiap proses di PostgreSQL.
- Gunakan versi kriteria yang sama untuk semua penilaian dalam satu proses WP. Cocokkan versi, urutan fitur, dan skala sebelum model aktif dipakai untuk prediksi.
- Periksa sesi dan peran di fungsi server sebelum membaca atau mengubah data operasional. Terapkan pembatasan sesuai matriks akses PRD.

## Alur data F-07–F-10

1. Satu versi kriteria dapat mempunyai beberapa aturan. `proses_wp.aturan_id` menunjuk aturan yang dipakai laporan. `label_hasil_wp` menyimpan pasangan hasil dan aturan sehingga aturan baru tidak menghapus label sebelumnya. Perhitungan WP berikutnya mengambil aturan terbaru pada versi yang sama dalam transaksi WP.
2. `dataset_ml` menyimpan salinan terurut nilai dan label per proses dan aturan. ID hasil menghubungkan setiap baris dengan nilai, perangkat dan penilaian asal. Pelatihan memakai nilai kriteria saja sebagai fitur.
3. CLI Rust menulis satu `pelatihan` dan empat `eksperimen_ml` dalam satu transaksi. Parameter, daftar ID latih dan uji, metrik, serta artefak model tersimpan di PostgreSQL. [Salinan privat lokal](../experiments/README.md) dibuat sesudah transaksi berhasil. Server menggunakan PostgreSQL sehingga tidak memerlukan berkas salinan.
4. `model_klasifikasi` menyimpan pilihan Admin dan alasannya. Hanya satu pilihan dapat aktif. Prediksi memeriksa versi aktif, aturan terbaru, ID model dari formulir, urutan fitur, dan skala. Paket web mengaktifkan pustaka inferensi di SSR saja. Dependensi pelatihan Burn tetap di paket CLI.
5. `pembanding_narasumber` menyimpan satu keputusan per dataset dan hasil WP. Perubahan terlihat pada semua eksperimen dataset terkait. Data ini tidak ikut membentuk target pelatihan.

## Pengembangan dan deployment

Gunakan PostgreSQL dari Docker Compose saat pengembangan lokal. Target deployment adalah satu container Docker di Vercel Hobby yang berisi binary Axum dan aset Leptos. GitHub menyimpan sumber kode. Neon Free menyediakan PostgreSQL melalui `DATABASE_URL` yang disimpan sebagai variabel lingkungan. Jalankan migrasi SQLx untuk database tujuan. [Setup lokal](../README.md) · [Keputusan deployment](PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md#12-arsitektur-dan-deployment)
