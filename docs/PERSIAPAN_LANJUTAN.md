# Persiapan lanjutan UAS SPK Lab TIK

**16 Desember 2026 · Kelompok 7**

F-01–F-11 sudah lulus uji teknis lokal dengan data sintetis. [Redesign 26 tampilan](verifikasi/VERIFIKASI_REDESIGN.md) sudah diuji di Chrome. Berikutnya, periksa akses dari perangkat lain dan ukur waktu presentasi tim.

Tindak lanjut data Pak Kosim dan pengujian alamat aplikasi tetap bisa berjalan bersamaan. Menurut pengumuman Classroom, kirim alamat sistem paling lambat **16 Desember 2026**. Laporan dan lampiran diserahkan dalam bentuk cetak.

## 1. Minta konfirmasi Pak Kosim

- [x] **F-02.** Inventaris LabTrack berisi 60 PC, masing-masing 20 di Basis Data, Network, dan Programming. Tujuh kejadian cocok dengan perangkat yang dikonfirmasi pengguna.
- [x] **F-04–F-06.** Tiga penilaian final sudah masuk [hasil WP lapangan](https://spk-prioritas-perbaikan-tik.vercel.app/hasil-wp/2).
- [ ] Periksa empat catatan yang tersisa. Pastikan dampak praktikum, komponen bermasalah, dan penanganan pada PC kedua yang layarnya hitam, unit dengan gangguan port, serta dua unit dalam pemeliharaan.
- [x] **F-03.** Tim memilih [C4 jumlah komponen bermasalah](PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md#71-penetapan-kriteria), benefit 15%. Satu komponen mendapat skor 1, dua mendapat 2, tiga atau lebih mendapat 3.
- [ ] **F-03.** Konfirmasi C4 baru, alasan tiap bobot, skala 1–3 dan jenis benefit/cost kepada Pak Kosim. Sertakan tanggal dan sumber keputusan.
- [x] **F-07.** Cocokkan [batas skor S](PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md#73-aturan-label) dan label semua 60 skenario di Excel dengan Rust.
- [ ] **F-07.** Validasi batas bersama Pak Kosim. Periksa khusus kasus ketika praktikum terhenti tetapi skor S masuk kategori sedang.
- [x] **Status F-10 dicatat.** Validasi langsung tidak dapat dilakukan pada kunjungan awal. Tujuh kejadian 16 Desember dan tiga hasil penilaian belum memenuhi kebutuhan sepuluh keputusan prioritas independen. [Catatan verifikasi](verifikasi/VERIFIKASI_F06_F10.md#status-validasi-langsung-f-10)

## 2. Kerjakan sambil menunggu

- [x] **Redesign web.** Menu tiga peran, dasbor, formulir, laporan dan prediksi sudah mengikuti [panduan visual](DESIGN.md).
- [x] **Simulasi F-04–F-07.** Tiga lab masing-masing berisi 20 komputer. Seluruh 300 nilai, skor WP, peringkat dan label sudah diperiksa. [Hasil simulasi](verifikasi/VERIFIKASI_F06_F10.md#simulasi-60-perangkat)
- [x] **Simulasi F-08–F-09.** Latih Decision Tree dan Backpropagation dengan pembagian 70:30 dan 80:20. Aktifkan Backpropagation 80:20 di server uji dan periksa prediksi dengan ketiga peran.
- [ ] **Akses aplikasi.** Uji tautan dari perangkat lain dengan akun Admin, Penilai dan Pimpinan. Siapkan versi lokal untuk cadangan demo.
- [ ] **Riwayat kontribusi.** Periksa kontribusi setiap anggota di `main`. Commit pertama bertanggal 7 Desember 2026. Konfirmasikan syarat sebaran dua minggu kepada dosen.
- [x] **F-11.** Uji perubahan bobot dan penambahan kriteria di Chrome. [Pengujian ulang pada salinan 60 komputer](verifikasi/VERIFIKASI_F11.md)
- [ ] **Latihan tim.** Gunakan [panduan demo 10 menit](verifikasi/VERIFIKASI_F11.md#panduan-latihan-10-menit) dan catat durasi presentasi langsung.

## 3. Setelah data tersedia

- [ ] **F-12 opsional.** Periksa format data. Gunakan formulir yang ada atau buat impor CSV jika diperlukan.
- [ ] **F-07–F-09.** Jika tersedia data perangkat yang layak diperingkat, periksa kelengkapannya, hitung WP dan terbitkan dataset berlabel. Bandingkan Decision Tree dan Backpropagation pada pembagian 70:30 dan 80:20. Pilih model beserta alasannya dan uji ulang prediksi.

## 4. Lengkapi berkas pengumpulan

- [ ] **Kelompok.** Susun laporan 12–15 halaman berisi kebutuhan, Diagram Konteks, DFD Level 1, ERD 3NF, diagram use case, acuan artikel, contoh WP dan evaluasi model. Lengkapi jurnal, refleksi dan deklarasi AI.
- [ ] **Setiap anggota.** Hitung WP dengan tulisan tangan untuk 3 perangkat nyata, beri tanggal dan pindai. Gunakan bobot, pembagian data dan seed sesuai NIM. Sertakan bukti kontribusi Git serta 2 skenario uji penerimaan yang ditulis dan dijalankan sendiri.

## Pemeriksaan repositori pada 16 Desember 2026

- Format Rust, Clippy untuk SSR, WebAssembly dan paket eksperimen, 8 tes aplikasi, 7 tes eksperimen, serta build rilis Leptos lulus.
- **F-02.** Kesembilan migrasi berhasil pada PostgreSQL 17 kosong. Migrasi LabTrack mempertahankan perangkat dan catatan yang sudah ada, serta mendukung baca dan tulis metadata JSONB. Server rilis mengembalikan HTTP 204 untuk `/healthz` dan mengarahkan akses inventaris tanpa sesi ke halaman masuk.
- **Penggunaan AI.** OpenAI Codex membantu menata folder, memeriksa tautan dan daftar berkas publik, serta menjalankan verifikasi rilis. Instruksi pengguna adalah “rapikan struktur folder dan hapus file tidak penting setelah itu push ke github perubahan dan kode yang penting untuk uas”.

[Daftar tugas](TASKS.md) · [Hasil uji teknis](verifikasi/VERIFIKASI_F06_F10.md) · [Panduan pelatihan](../experiments/README.md)
