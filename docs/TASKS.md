# Daftar pekerjaan SPK Lab TIK

Centang tugas setelah hasilnya dapat didemokan dan pemeriksaannya dicatat. Gunakan ID kebutuhan pada commit atau PR dan simpan kontribusi atas nama masing-masing anggota di GitHub. [Kriteria penerimaan PRD](PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md#5-kebutuhan-fungsional-dan-kriteria-penerimaan) · [Acuan UI](DESIGN.md) · [Arsitektur](ARCHITECTURE.md)

## Redesign antarmuka

**Selesai secara lokal pada 15 Desember 2026.** [Bukti untuk 26 tampilan](verifikasi/VERIFIKASI_REDESIGN.md) · [Panduan visual](DESIGN.md) · [PRD](PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md)

- [x] **Persiapan.** Petakan gambar referensi ke dasbor SPK Lab TIK, warna, tipografi, komponen, dan tampilan layar kecil.
- [x] **1. Navigasi dan dasbor.** Mulai dari tampilan Admin. Terapkan menu sesuai peran, bilah atas dan tata letak responsif. Periksa juga versi Penilai dan Pimpinan sebelum menerapkan pola ke halaman lain.
- [x] **2. Isi dasbor.** Sambungkan kartu, grafik, peringkat dan riwayat ke data yang boleh dibaca pengguna. Cocokkan setiap angka dengan halaman sumber. Uji tanpa data, tanpa aturan dan tanpa model aktif.
- [x] **3. Masuk dan operasional · F-01–F-04.** Selaraskan halaman awal, masuk, akun, inventaris, kriteria dan penilaian. Pastikan draf dan nilai yang valid tetap tersedia saat terjadi kesalahan.
- [x] **4. Hasil dan prediksi · F-05–F-10.** Selaraskan laporan, label, dataset, evaluasi dan prediksi. Periksa peringkat seri, skor S dan V, cetak, CSV dan pembatasan model lama.
- [x] **5. Uji akhir.** Bandingkan tangkapan layar dengan referensi pada 1280 px. Uji juga 768 dan 375 px, zoom 200%, keyboard, menu, fokus, kondisi gagal dan akses ditolak. Jalankan ulang pengujian F-01–F-10 sebelum latihan F-11.

Pada setiap tahap, periksa kontras teks biasa minimal 4,5 banding 1 dan batas kontrol penting minimal 3 banding 1. Pastikan halaman tidak bergulir mendatar dan tabel lebar dapat digulir dengan keyboard. Catat hasil pengujian baru secara terpisah dari bukti uji tampilan lama.

## Pembagian tugas

| Anggota | Tanggung jawab | Hasil yang diserahkan |
| --- | --- | --- |
| Arya | F-01 · Akun dan akses | Login, logout, sesi, dan matriks tiga peran sudah masuk `main`. |
| Najwa | F-02–F-04 · Inventaris, kriteria, dan penilaian | Penilaian final lengkap yang terhubung ke perangkat dan versi kriteria. |
| Alda | F-05–F-06 · Weighted Product dan laporan | Proses WP tersimpan dengan peringkat, rincian, dan ekspor laporan. |
| Rafi | F-07–F-12 · Dataset, eksperimen, prediksi, evaluasi, demo, dan impor jika diperlukan | Dataset dan evaluasi yang dapat ditelusuri, model aktif, demo, serta koordinasi data lapangan, deployment, dan pengumpulan. |

[Verifikasi integrasi F-01–F-06 pada 14–15 Desember 2026](verifikasi/VERIFIKASI_F01_F06.md) mencatat hasil uji lokal dan langkah reproduksi. [Uji F-11](verifikasi/VERIFIKASI_F11.md) mencakup perubahan bobot dan penambahan kriteria hingga pemeriksaan hasil lama dan status model.

## Arya · F-01 selesai

- [x] **F-01 — Akun dan akses.** Admin dapat mengelola akun. Ketiga peran dapat masuk dan keluar, serta hanya dapat mengakses fitur sesuai izin. Dua UAT lokal lulus. [Commit Arya `2de86bd`](https://github.com/rahmatrafii/spk-prioritas-perbaikan-tik/commit/2de86bd169f93eac3b20b264649c715d1517cc32) · [Panduan akun dan akses](AKUN_DAN_AKSES.md)

## Najwa · F-02–F-04

- [x] **F-02 — Lokasi dan perangkat.** Admin dapat menambah dan mengubah lab serta ruang kelas. Admin dan Penilai dapat menambah, mengubah, mencari, memfilter, mengarsipkan perangkat, dan membuka riwayat sesuai izin. Lima skenario uji lulus pada PostgreSQL terpisah. [Bukti dan cara uji F-02](verifikasi/VERIFIKASI_F01_F06.md#uji-ulang-f-02)
- [x] **F-03 — Kriteria, skala, dan bobot.** Admin dapat membuat, menyalin, mengubah dan menghapus draf tanpa rujukan. Aktivasi memeriksa kriteria, jenis benefit/cost, bobot dan skala. Penilai dan Pimpinan melihat konfigurasi aktif. Empat skenario lulus dan riwayat versi lama tetap tersedia. [Bukti dan cara uji F-03](verifikasi/VERIFIKASI_F01_F06.md#uji-ulang-f-03)
- [x] **F-04 — Draf dan finalisasi penilaian.** Admin dan Penilai menyimpan, membuka dan melengkapi draf sesuai versi aslinya. Finalisasi memvalidasi dan mengunci pilihan terakhir dalam satu transaksi. Delapan skenario lulus dan hasil WP sesuai nilai final. [Bukti dan cara uji F-04](verifikasi/VERIFIKASI_F01_F06.md#uji-ulang-f-04)

**Untuk Alda.** Siapkan contoh minimal dua penilaian final lengkap untuk perangkat berbeda dalam satu versi kriteria. Sertakan ID penilaian dan perangkat, versi, nilai per kriteria, jenis benefit/cost, dan bobot yang dirujuk.

## Alda · F-05–F-06

- [x] **F-05 — Hitung dan simpan Weighted Product.** Admin dan Penilai berhasil menghitung WP dari penilaian final yang sudah diverifikasi. Bobot, S, V, urutan, peringkat seri, serta rujukan ke versi dan input sesuai. Versi campuran dan perangkat ganda ditolak. Simulasi kegagalan simpan membatalkan seluruh transaksi.
- [x] **F-06 — Riwayat, rincian, dan ekspor.** Ketiga peran dapat membuka kembali laporan dan mengunduh CSV. Versi, perangkat, nilai, S, V, peringkat dan kategori cocok. Tampilan cetak menyembunyikan navigasi dan tombol ekspor.
- [x] **Tindak lanjut tampilan F-06.** S dan V tetap utuh pada 375 dan 1280 px. Gulir tabel dengan keyboard dan tampilan cetak sudah diperiksa di Chrome.

**Untuk Rafi.** Pastikan proses WP yang tersimpan menautkan setiap hasil ke sumber penilaian dan versi kriteria. Jejak tersebut dipakai saat membentuk label, membandingkan hasil dengan narasumber, dan membuka kembali hasil lama saat demo.

[Serah terima F-05 dan F-06, demo, dan UAT Alda](kontribusi/SERAH_TERIMA_ALDA_F05_F06.md)

## Rafi · Data lapangan dan F-07–F-12

- [x] **Simulasi F-02–F-09.** [60 komputer](verifikasi/VERIFIKASI_F06_F10.md#simulasi-60-perangkat), masing-masing 20 di Lab Network, Lab Multimedia dan Lab Basis Data. C4 menghitung jumlah komponen bermasalah. WP, empat eksperimen dan prediksi sudah diuji ulang.

- [ ] **Data lapangan.** Konfirmasi izin dan sumber data bersama narasumber. Catat keputusan wawancara tentang 5–6 kriteria, skala, jenis benefit/cost, bobot, dan aturan kategori sebelum memasukkan aturan ke aplikasi. Catat cakupan dan kondisi 60 perangkat.
- [x] **F-07 — Mekanisme label dan dataset.** Admin dapat menyimpan aturan berversi dengan batas S dan dasar keputusan. Penerbitan memeriksa sumber, izin, kelengkapan, perangkat unik, dan keterwakilan kelas. Label tertaut ke proses dan aturan.
- [x] **F-08 — Program eksperimen.** Decision Tree dan Backpropagation menghasilkan empat eksperimen pada pembagian 70:30 dan 80:20. Daftar latih dan uji, seed, versi, prapemrosesan, confusion matrix, akurasi, macro-F1 dan metrik per kelas bisa diperiksa.
- [x] **F-09 — Mode prediksi.** Admin mengaktifkan model beserta alasan pilihan. Ketiga peran dapat mencoba prediksi sesuai skala. Akses tanpa sesi, nilai tidak sah, dan model yang tidak cocok ditolak.
- [x] **F-10 — Pencatatan pembanding.** Admin dapat mencatat keputusan per perangkat dan alasan selisih. Halaman evaluasi membandingkan keputusan dengan WP dan prediksi, menghitung perangkat unik dan menunjukkan kemajuan menuju 10 pembanding.
- [ ] **Validasi lapangan F-07–F-09.** Jika tersedia data perangkat yang layak diperingkat, periksa kesesuaian metode ambang S. Terbitkan dataset nyata, jalankan empat eksperimen, pilih model berdasarkan hasil aktual dan uji ulang dengan ketiga peran. [Hasil uji teknis](verifikasi/VERIFIKASI_F06_F10.md) · [Panduan pelatihan](../experiments/README.md)
- [x] **F-02, F-04–F-06.** Tujuh kejadian Lab Basis Data sudah tampil di inventaris. Pengguna menyetujui tiga penilaian final dan perhitungan WP pada 16 Desember 2026. Hasil Neon, lokal, dan ekspor telah diperiksa.
- [ ] **F-04.** Lengkapi empat kejadian lainnya apabila hasil pemeriksaan sudah tersedia.
- [x] **Status F-10 dicatat.** Validasi langsung tidak dapat dilakukan saat kunjungan awal. Penilaian lanjutan pada 16 Desember belum memiliki sepuluh keputusan independen dari narasumber. [Catatan verifikasi](verifikasi/VERIFIKASI_F06_F10.md#status-validasi-langsung-f-10)
- [x] **F-11 — Uji teknis perubahan kriteria.** Kedua skenario lulus dua kali di Chrome. Penilaian baru, WP, riwayat, ekspor, serta status model sudah diperiksa untuk perubahan bobot C1 dan penambahan C6. [Hasil dan panduan latihan](verifikasi/VERIFIKASI_F11.md)
- [ ] **Latihan tim F-11.** Ukur waktu presentasi langsung dengan target 10 menit, termasuk penjelasan hasil dan status model.
- [ ] **F-12 — Impor jika dibutuhkan.** Tinjau format dan volume data teknisi, lalu catat keputusan perlu atau tidaknya impor. Jika diterapkan, tampilkan pratinjau dan tandai baris duplikat, kode perangkat yang tidak dikenal, serta nilai di luar skala sebelum menyimpan.

## Integrasi dan pengumpulan · Rafi

- [x] Setup Rust, Leptos SSR, Axum, dan PostgreSQL lokal. Migrasi peran, build rilis, dan navigasi Chrome telah diuji saat setup.
- [ ] Uji deployment Vercel Hobby dan Neon Free. Verifikasi halaman HTTPS, aset browser, dan respons HTTP 204 dari `/healthz` setelah aplikasi mengakses database tujuan. Ulangi uji alur login, penilaian, WP, laporan, dan prediksi setelah modul terkait terintegrasi.
- [ ] Siapkan laporan kelompok, bukti lapangan, paket demo, dan tautan pengumpulan. Periksa riwayat commit, catatan verifikasi, jurnal, dan deklarasi penggunaan AI. [Ketentuan pengumpulan PRD](PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md#14-urutan-pengerjaan-dan-kelengkapan-pengumpulan)

Setiap anggota tetap menyiapkan lampiran individunya, termasuk perhitungan WP manual untuk tiga alternatif nyata, catatan split dan seed, serta dua skenario UAT yang ditulis dan dijalankan sendiri.
