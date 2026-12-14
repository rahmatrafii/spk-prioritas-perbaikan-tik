# Daftar pekerjaan SPK Lab TIK

Centang tugas setelah hasilnya dapat didemokan dan pemeriksaannya dicatat. Gunakan ID kebutuhan pada commit atau PR dan simpan kontribusi atas nama masing-masing anggota di GitHub. [Kriteria penerimaan PRD](PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md#5-kebutuhan-fungsional-dan-kriteria-penerimaan) · [Acuan UI](DESIGN.md) · [Arsitektur](ARCHITECTURE.md)

## Pembagian tugas

| Anggota | Tanggung jawab | Hasil yang diserahkan |
| --- | --- | --- |
| Arya | F-01 · Akun dan akses | Login, logout, sesi, dan matriks tiga peran sudah masuk `main`. |
| Najwa | F-02–F-04 · Inventaris, kriteria, dan penilaian | Penilaian final lengkap yang terhubung ke perangkat dan versi kriteria. |
| Alda | F-05–F-06 · Weighted Product dan laporan | Proses WP tersimpan dengan peringkat, rincian, dan ekspor laporan. |
| Rafi | F-07–F-12 · Dataset, eksperimen, prediksi, evaluasi, demo, dan impor jika diperlukan | Dataset dan evaluasi yang dapat ditelusuri, model aktif, demo, serta koordinasi data lapangan, deployment, dan pengumpulan. |

## Arya · F-01 selesai

- [x] **F-01 — Akun dan akses.** Admin dapat mengelola akun. Ketiga peran dapat masuk dan keluar, serta hanya dapat mengakses fitur sesuai izin. Dua UAT lokal lulus. [Commit Arya `2de86bd`](https://github.com/rahmatrafii/spk-prioritas-perbaikan-tik/commit/2de86bd169f93eac3b20b264649c715d1517cc32) · [Panduan akun dan akses](AKUN_DAN_AKSES.md)

## Najwa · F-02–F-04

- [ ] **F-02 — Lokasi dan perangkat.** Admin mengelola lokasi lab dan ruang kelas. Admin dan Penilai dapat menambah, mengubah, mencari perangkat berdasarkan kode, memfilter lokasi, serta mengarsipkan perangkat yang punya riwayat. Uji penolakan kode duplikat dan pastikan pengarsipan mempertahankan riwayat.
- [ ] **F-03 — Kriteria, skala, dan bobot.** Admin dapat menambah, melihat, mengubah, dan menghapus draf yang belum dirujuk. Draf memuat kriteria, jenis benefit/cost, bobot, dan pilihan skala. Perubahan konfigurasi yang sudah dipakai dibuat sebagai versi baru. Penilai dan Pimpinan dapat melihat konfigurasi aktif. Uji penolakan aktivasi saat bobot tidak positif atau skala tidak valid, serta pastikan versi lama dapat ditelusuri dari penilaian historis.
- [ ] **F-04 — Draf dan finalisasi penilaian.** Admin dan Penilai mengisi formulir berdasarkan versi kriteria yang dipilih. Draf dapat disimpan dan dibuka kembali. Finalisasi memerlukan semua nilai yang wajib, sah, dan sesuai skala pada versi tersebut. Uji draf belum lengkap, penolakan nilai di luar skala, dan finalisasi yang berhasil.

**Untuk Alda.** Siapkan contoh minimal dua penilaian final lengkap untuk perangkat berbeda dalam satu versi kriteria. Sertakan ID penilaian dan perangkat, versi, nilai per kriteria, jenis benefit/cost, dan bobot yang dirujuk.

## Alda · F-05–F-06

- [ ] **F-05 — Hitung dan simpan Weighted Product.** Admin dan Penilai memilih minimal dua penilaian final dari perangkat berbeda dalam satu versi kriteria. Hitung bobot normal, S, V, dan peringkat dalam modul Rust yang bisa diuji tanpa database. Simpan waktu, versi, sumber penilaian, dan hasil dalam satu transaksi. Cocokkan S, V, dan urutan dengan hitungan manual. Uji perangkat duplikat, versi campuran, dan hasil seri.
- [ ] **F-06 — Riwayat, rincian, dan ekspor.** Ketiga peran dapat membuka proses WP yang tersimpan, melihat versi, nilai, S, V, peringkat, dan kategori jika tersedia. Sediakan tampilan cetak dan CSV untuk proses yang dipilih. Buka CSV dan cocokkan versi, jumlah baris, urutan, serta nilai dengan layar.

**Untuk Rafi.** Pastikan proses WP yang tersimpan menautkan setiap hasil ke sumber penilaian dan versi kriteria. Jejak tersebut dipakai saat membentuk label, membandingkan hasil dengan narasumber, dan membuka kembali hasil lama saat demo.

[Serah terima F-05 dan F-06, demo, dan UAT Alda](SERAH_TERIMA_ALDA_F05_F06.md)

## Rafi · Data lapangan dan F-07–F-12

- [ ] **Data lapangan.** Konfirmasi izin dan sumber data bersama narasumber. Catat keputusan wawancara tentang 5–6 kriteria, skala, jenis benefit/cost, bobot, dan aturan kategori sebelum memasukkan aturan ke aplikasi. Siapkan minimal 60 penilaian perangkat nyata yang lengkap dan minimal 10 keputusan manual narasumber untuk pembandingan.
- [ ] **F-07 — Aturan label dan dataset.** Terapkan aturan kategori yang disepakati. Setiap label harus dapat ditelusuri ke proses WP dan versi aturan. Uji nilai di batas kategori serta penolakan penerbitan dataset ketika aturan belum ditetapkan. Gunakan nilai kriteria sebagai fitur model dan simpan data privat di luar Git.
- [ ] **F-08 — Latih dan bandingkan model.** Evaluasi Decision Tree dan jaringan saraf Backpropagation pada split 70:30 dan 80:20. Untuk setiap split, pakai pembagian yang sama bagi kedua model. Simpan versi dataset, seed, dan prapemrosesan. Tampilkan empat hasil dengan confusion matrix dan akurasi, serta precision, recall, dan F1 per kelas. Catat alasan memilih model untuk F-09.
- [ ] **F-09 — Mode prediksi.** Ketiga peran yang sudah login dapat mengisi nilai dengan skala yang cocok dengan model aktif. Tampilkan kategori dan versi model untuk input valid, serta status bila model yang cocok belum tersedia. Uji penolakan akses tanpa sesi pada halaman dan fungsi server, input di luar skala, serta ketidakcocokan versi.
- [ ] **F-10 — Pembandingan narasumber.** Bandingkan hasil sistem dengan keputusan manual untuk minimal 10 alternatif. Catat keputusan per alternatif, jumlah yang cocok, dan alasan selisih yang berhasil dikonfirmasi.
- [ ] **F-11 — Demo perubahan kriteria.** Dalam latihan 10 menit, ubah bobot atau tambah kriteria lewat UI Admin, isi ulang nilai yang diperlukan pada versi baru, dan jalankan ulang WP. Buka hasil lama dan baru, lalu periksa status kecocokan model.
- [ ] **F-12 — Impor jika dibutuhkan.** Tinjau format dan volume data teknisi, lalu catat keputusan perlu atau tidaknya impor. Jika diterapkan, tampilkan pratinjau dan tandai baris duplikat, kode perangkat yang tidak dikenal, serta nilai di luar skala sebelum menyimpan.

## Integrasi dan pengumpulan · Rafi

- [x] Setup Rust, Leptos SSR, Axum, dan PostgreSQL lokal. Migrasi peran, build rilis, dan navigasi Chrome telah diuji saat setup.
- [ ] Uji deployment Vercel Hobby dan Neon Free. Verifikasi halaman HTTPS, aset browser, dan respons HTTP 204 dari `/healthz` setelah aplikasi mengakses database tujuan. Ulangi uji alur login, penilaian, WP, laporan, dan prediksi setelah modul terkait terintegrasi.
- [ ] Siapkan laporan kelompok, bukti lapangan, paket demo, dan tautan pengumpulan. Periksa riwayat commit, catatan verifikasi, jurnal, dan deklarasi penggunaan AI. [Ketentuan pengumpulan PRD](PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md#14-urutan-pengerjaan-dan-kelengkapan-pengumpulan)

Setiap anggota tetap menyiapkan lampiran individunya, termasuk perhitungan WP manual untuk tiga alternatif nyata, catatan split dan seed, serta dua skenario UAT yang ditulis dan dijalankan sendiri.
