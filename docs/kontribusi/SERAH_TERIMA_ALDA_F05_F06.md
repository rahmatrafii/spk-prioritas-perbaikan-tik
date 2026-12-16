# Serah terima Alda · F-05 dan F-06

F-05 dan F-06 sudah masuk ke `main` melalui [commit `2c26526`](https://github.com/rahmatrafii/spk-prioritas-perbaikan-tik/commit/2c26526d37a06fd3e340801a0852d6b88f4fd3be). [Verifikasi integrasi](../verifikasi/VERIFIKASI_F01_F06.md) mencatat hasil hitung, pengujian transaksi, dan pemeriksaan CSV serta cetak. Dua penilaian contoh di bawah tetap dapat digunakan untuk demo. [Uji ulang F-04](../verifikasi/VERIFIKASI_F01_F06.md#uji-ulang-f-04) juga memeriksa hasil WP dari penilaian yang baru difinalkan setelah perbaikan lokal.

## Demo lokal

1. Siapkan database PostgreSQL uji khusus. Isi `DATABASE_URL` untuk database tersebut dan jalankan `cargo sqlx migrate run`. Migrasi F-05 adalah `20261214000000_create_hasil_wp.sql`.
2. Ikuti [panduan akun demo](../AKUN_DAN_AKSES.md#akun-demo). Perintah `buat-akun-demo` juga membuat dua penilaian final sintetis versi nomor `9001`. Jalankan `cargo leptos watch` dan masuk sebagai `demo-penilai`.
3. Buka **Dasbor → Hasil WP → Hitung Weighted Product**. Pilih versi `9001` dan tampilkan penilaian. Centang `PC-UJI-001` dan `PC-UJI-002`, lalu pilih **Jalankan perhitungan**. Catat ID dari halaman `/hasil-wp/{id}` yang dibuka setelah proses tersimpan.
4. Dari rincian itu, pilih **Unduh CSV** atau **Cetak laporan**. Di tampilan cetak, gunakan dialog cetak browser. Masuk sebagai Pimpinan untuk membuka lagi ID yang sama melalui riwayat.

Data sintetis ini hanya untuk demo dan verifikasi. Proses `#3` pada uji integrasi tersimpan di database sementara. Gunakan ID yang muncul pada langkah 3 di database demo masing-masing.

## Hitungan manual dan pembanding CSV

Dua kriteria contoh kecil berbobot `1, 1`, dengan benefit dan cost, memiliki bobot normal `0,5` masing-masing. Untuk A `(8, 2)`, `S = √(8/2) = 2` dan `V = 2/3`, peringkat 1. Untuk B `(4, 4)`, `S = √(4/4) = 1` dan `V = 1/3`, peringkat 2. Jumlah V adalah 1.

Versi `9001` milik seed Najwa memakai bobot asli `3, 2, 3` dengan urutan cost, cost, benefit. Bobot normalnya `0,375`, `0,25`, dan `0,375`. Dengan `S = kerusakan^(-3/8) × usia^(-2/8) × dampak^(3/8)`, berikut isi yang diharapkan pada rincian dan CSV untuk proses dua perangkat tersebut. [Serah terima data sintetis Najwa](UAT_NAJWA_F02_F04.md#serah-terima-data-sintetis-untuk-alda)

| Peringkat | Perangkat | Kerusakan | Usia | Dampak | S | V |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | `PC-UJI-001` | 1 | 2 | 4 | 1.414214 | 0.581346 |
| 2 | `PC-UJI-002` | 3 | 2 | 5 | 1.018441 | 0.418654 |

Layar dan CSV memakai enam angka desimal untuk S, V, dan bobot normal yang ditampilkan. Angka positif di luar rentang `0.000001 ≤ x < 1000000` memakai notasi ilmiah dengan enam angka setelah titik. PostgreSQL menyimpan skor sebagai `double precision`, serta bobot asli dan nilai skala sebagai `numeric`. CSV memakai titik desimal, pemisah koma, UTF-8 dengan BOM, CRLF, dan satu baris per perangkat sesuai urutan tabel. Setiap bidang dikutip, kutip ganda digandakan, dan teks yang dapat dikenali spreadsheet sebagai formula diawali apostrof. Kategori kosong di CSV tampil sebagai **Belum dikategorikan** di layar.

## Kontrak data untuk Rafi

| Tabel | Rujukan dan data |
| --- | --- |
| `proses_wp` | `id`, `versi_id`, nomor dan nama versi saat dihitung, `pelaksana_id`, nama pelaksana, dan `dihitung_pada` (`timestamptz`). Riwayat berisi transaksi yang berhasil disimpan. |
| `kriteria_proses_wp` | `proses_id`, `konfigurasi_id`, `kriteria_id`, `urutan`, kode, nama, jenis, bobot asli, dan bobot normal. |
| `hasil_wp` | `id`, `proses_id`, `penilaian_id`, `perangkat_id`, salinan kode dan nama perangkat, tanggal pemeriksaan, `s`, `v`, `peringkat`, dan `kategori` opsional. |
| `nilai_hasil_wp` | `proses_id`, `hasil_id`, `konfigurasi_id`, `skala_id`, serta salinan kode, label, dan nilai numerik skala. |

Mulai dari `proses_wp.id`. Gabungkan `hasil_wp` pada `proses_id`, lalu `nilai_hasil_wp` pada `(proses_id, hasil_id)`. Gabungkan `kriteria_proses_wp` pada `(proses_id, konfigurasi_id)`. Gunakan `urutan` untuk vektor fitur dan urutkan hasil menurut `peringkat, perangkat_id`. ID penilaian dan perangkat menghubungkan catatan asli untuk pemeriksaan narasumber. Nilai, skor, bobot, dan identitas yang ditampilkan berasal dari salinan saat proses disimpan. Versi aktif baru dan pengarsipan perangkat tidak mengubah salinan ini.

- **F-07** dapat memakai `hasil_wp.id` untuk menghubungkan aturan label ke satu hasil dan memakai `nilai_hasil_wp.nilai` sesuai urutan kriteria sebagai fitur. `hasil_wp.kategori` opsional menyediakan kategori yang ditampilkan laporan setelah aturan disepakati. Simpan versi aturan dan riwayat label di relasi F-07. Ambang, dataset, dan pelatihan masih menunggu F-07 dan data yang diizinkan.
- **F-10** dapat memakai `penilaian_id`, `perangkat_id`, dan `hasil_wp.id` untuk mencatat perbandingan dengan keputusan narasumber pada proses tertentu.
- **F-11** dapat membuka dua proses dari versi berbeda. Buat versi baru lewat modul kriteria, finalkan pemeriksaan pada versi baru, jalankan WP, lalu buka hasil lama dan baru melalui riwayat. Pemeriksaan model aktif membutuhkan F-09.

Kalkulasi ada di [`src/weighted_product.rs`](../../src/weighted_product.rs). Perhitungan memakai logaritma untuk produk dan penskalaan sebelum menjumlahkan S. Selisih relatif V hingga `10⁻¹²` dari skor terbesar di kelompok ditampilkan sebagai seri. Peringkat kompetisi mengikuti pola `1, 1, 3`, dengan ID perangkat menaik dalam satu kelompok seri. Kontrak data dan transaksi ada di [`src/server/wp/data.rs`](../../src/server/wp/data.rs), sedangkan rute dan representasi laporan ada di [`src/server/wp/mod.rs`](../../src/server/wp/mod.rs).

## Dua UAT individu Alda

| UAT | Aktor dan input | Langkah | Hasil yang diharapkan | Hasil aktual |
| --- | --- | --- | --- | --- |
| F-05 | Penilai. Dua penilaian final seed untuk `PC-UJI-001` dan `PC-UJI-002` pada versi `9001`. | Tampilkan versi `9001`, centang kedua perangkat, jalankan WP. Catat ID proses dan bandingkan bobot, nilai, S, V, dan peringkat dengan tabel di atas. | Satu proses tersimpan dengan dua perangkat, bobot normal `0,375 / 0,25 / 0,375`, dan urutan serta skor sesuai tabel. | Pembanding hitungan independen cocok. Alda dapat mencatat tanggal, ID proses, dan skor aktual setelah menjalankan UAT. |
| F-06 | Pimpinan. ID proses dari UAT F-05. | Masuk, buka proses itu, unduh CSV, lalu buka tampilan cetak. Cocokkan versi, nama, nilai, peringkat, dan skor. Coba buka `/hasil-wp/hitung`. | Rincian, CSV, dan laporan cetak merujuk proses yang sama. Akses hitung menghasilkan HTTP 403. | Menunggu pelaksanaan oleh Alda. Catat ID proses, jumlah baris CSV, hasil pencocokan, kondisi pratinjau, dan status rute hitung. |

Untuk regresi otomatis, arahkan `WP_TEST_DATABASE_URL` ke database uji yang sama dengan server lokal. Biarkan kata sandi akun demo di variabel lingkungan, pastikan `psql` tersedia, lalu jalankan di root repo.

```powershell
node scripts/uat-akun.mjs
node scripts/uat-wp.mjs
```

Skrip WP memakai versi dan perangkat sintetis, membuat data uji sementara, mensimulasikan kegagalan pada penyimpanan nilai, dan meninggalkan satu proses contoh jika jalur berhasil. Setelah tes HTTP, cek dengan Tab dan Spasi di halaman pilih perangkat. Buka rincian pada 375 px dan desktop, gulir kedua tabel dengan keyboard, lalu buka pratinjau cetak. Pastikan judul, versi, peringkat, bobot, dan nilai terbaca serta navigasi dan ekspor tidak muncul di isi cetak.

## Verifikasi awal dan penggunaan AI

- Hitungan independen dengan Node.js menghasilkan V `2/3` dan `1/3` pada contoh dua kriteria, serta skor versi `9001` sesuai tabel. Pemeriksaan sintaks kedua skrip Node.js dan `git diff --check` lulus.
- Pada sesi awal, Cargo, PostgreSQL, dan `psql` belum tersedia. Pemeriksaan lanjutan pada `main` mencakup migrasi, unit test, Clippy, build pengembangan, uji HTTP, rollback, dan Chrome. Semuanya lulus untuk fungsi WP dan ekspor. Pemeriksaan format Rust masih gagal di tiga berkas WP.
- Codex membantu membaca PRD dan serah terima, mengimplementasikan WP serta laporan, menyusun pengujian, dan meninjau pola akses, integritas transaksi, dan hitungan. Contoh prompt ada di [PROMPT_ALDA_F05_F06.md](PROMPT_ALDA_F05_F06.md). Pemeriksaan manusia pada sesi ini belum tercatat. Alda menjalankan dua UAT di atas dan mengisi hasil aktualnya.
- Panduan yang diterapkan meliputi brainstorming untuk rancangan alur, Ponytail untuk memakai kembali pola SSR dan izin yang ada, UI UX Pro Max untuk label serta fokus, dan Modern Web Guidance untuk formulir dan tabel yang bisa digulir dengan keyboard. Panduan dibaca dari sumber publik karena salinan lokal tidak tersedia. [Brainstorming](https://github.com/obra/superpowers/tree/v7.0.2/skills/brainstorming) · [Ponytail](https://github.com/DietrichGebert/ponytail/tree/v5.3.3/skills/ponytail) · [UI UX Pro Max](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill) · [Modern Web Guidance](https://github.com/GoogleChrome/modern-web-guidance/blob/main/skills/modern-web-guidance/guides/ui-atoms/responsive-table.md)
