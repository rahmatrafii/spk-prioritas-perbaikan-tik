# Acuan UI/UX SPK Lab TIK

Aplikasi membantu Penilai mencatat kondisi perangkat dan membantu Pimpinan memahami urutan perbaikan. Admin mengatur akun serta konfigurasi penilaian. Gunakan PRD saat menentukan isi halaman dan aksi yang tersedia. [Daftar halaman](PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md#6-halaman-aplikasi) · [Matriks akses](PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md#3-aktor-dan-akses)

## Kondisi awal dan prioritas

Saat setup, halaman awal terbaca pada lebar 375 px dan navigasi kembali dari halaman 404 berjalan tanpa muat ulang penuh di Chrome. Pengguna masih memerlukan halaman masuk dan navigasi sesuai peran untuk mencapai fitur operasional. Kerjakan alur F-01 lebih dahulu, lalu uji dengan akun untuk ketiga peran.

## Alur utama

| Alur | Acuan tampilan dan interaksi |
| --- | --- |
| Masuk dan dasbor | Tampilkan label identitas akun dan kata sandi. Dukung pengisian otomatis dan penempelan kata sandi. Beri pesan yang jelas bila masuk gagal. Dasbor menampilkan aksi yang tersedia bagi peran pengguna. |
| Perangkat dan penilaian | Tampilkan kode perangkat, lokasi, dan versi kriteria. Letakkan petunjuk skala dan pesan validasi di dekat kolom terkait. Pertahankan nilai penilaian yang sudah diisi saat pengguna memperbaiki kesalahan. Bedakan aksi Simpan draf dan Finalisasi. |
| Hasil WP dan laporan | Utamakan peringkat dan identitas perangkat. Sediakan rincian bobot, nilai, skor S, skor V, dan versi kriteria yang dipakai. Kaitkan aksi ekspor dengan proses WP yang sedang dilihat. |
| Prediksi dan evaluasi | Tampilkan kategori dan versi model untuk prediksi yang berhasil. Sediakan pesan saat belum ada model yang cocok. Halaman evaluasi memperlihatkan split, metrik per kelas, dan hasil pembanding narasumber. |

## Prinsip tampilan dan pemeriksaan

- Gunakan label berbahasa Indonesia yang konsisten, seperti Masuk, Penilaian, dan Hasil WP. Utamakan satu aksi utama per halaman.
- Gunakan pola jarak, ukuran teks, dan tampilan status yang sama antarhalaman. Tampilkan label teks untuk status seperti Draf, Final, dan tingkat prioritas agar maknanya tetap jelas tanpa bergantung pada warna.
- Cek urutan Tab, indikator fokus, dan keterbacaan pada layar kecil. Uji keadaan kosong, proses sedang berjalan, kegagalan, serta akses ditolak sesuai fungsi halaman.
