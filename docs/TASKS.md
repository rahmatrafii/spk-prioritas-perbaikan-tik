# Daftar pekerjaan SPK Lab TIK

Gunakan kriteria penerimaan pada [PRD](PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md#5-kebutuhan-fungsional-dan-kriteria-penerimaan) untuk menentukan kapan satu tugas selesai. Di setiap perubahan, catat ID kebutuhan dan pemeriksaan yang dijalankan.

## Fondasi

- [x] Setup Rust, Leptos SSR, Axum, dan PostgreSQL lokal. Migrasi peran, build rilis, dan navigasi Chrome telah diuji saat setup.
- [ ] Uji deployment awal dengan Vercel Hobby dan Neon Free. Periksa halaman HTTPS, aset browser, dan respons `/healthz` dari database tujuan.
- [ ] Konfirmasi kriteria, skala, bobot, dan sumber data dengan narasumber. Siapkan jalur memperoleh minimal 60 penilaian perangkat nyata.

## Fitur aplikasi

- [x] **F-01** Implementasikan login, logout, sesi, serta pembatasan peran. Dua UAT lokal lulus. [Panduan akun dan akses](AKUN_DAN_AKSES.md)
- [ ] **F-02–F-04** Implementasikan data perangkat, konfigurasi kriteria per versi, dan penilaian draf serta final.
- [ ] **F-05–F-06** Hitung Weighted Product dan tampilkan peringkat, rincian perhitungan, serta ekspor CSV.
- [ ] **F-07–F-10** Siapkan label dan dataset, evaluasi kedua model pada dua split, bandingkan keputusan narasumber, lalu aktifkan prediksi.
- [ ] **F-11** Latih demo perubahan kriteria atau bobot dan cek hasil lama tetap bisa dibuka.
- [ ] **F-12** Tinjau kebutuhan impor setelah melihat format data dari teknisi.
