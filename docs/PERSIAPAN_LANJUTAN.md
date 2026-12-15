# Persiapan lanjutan UAS SPK Lab TIK

**15 Desember 2026 · Kelompok 7**

F-01–F-10 sudah lulus uji teknis lokal dengan data sintetis. [Redesign 26 tampilan](VERIFIKASI_REDESIGN.md) sudah diuji di Chrome. Berikutnya, periksa akses dari perangkat lain dan latih demo F-11.

Tindak lanjut data Pak Kosim dan pengujian alamat aplikasi tetap bisa berjalan bersamaan. Menurut pengumuman Classroom, kirim alamat sistem paling lambat **16 Desember 2026**. Laporan dan lampiran diserahkan dalam bentuk cetak.

## 1. Minta konfirmasi Pak Kosim

- [ ] Minta izin untuk mencatat **minimal 60 perangkat berbeda**. Catat kode, jenis, lokasi, tanggal pemeriksaan dan sumber per unit. Bila catatan kurang, minta izin memeriksa perangkat langsung.
- [ ] Untuk tiap unit, catat **fungsi yang terganggu**, **dampak pada praktikum dan alternatif pengganti**, **jumlah hari penggunaan terjadwal per minggu**, **komponen yang dibutuhkan beserta stoknya**, dan **pekerjaan teknis yang diperlukan**. Tandai data yang belum diketahui untuk ditindaklanjuti.
- [x] **F-03.** Persetujuan [lima kriteria dan bobot kelompok](PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md#71-penetapan-kriteria) sudah dicatat pada 15 Desember 2026.
- [ ] **F-03.** Lengkapi catatan Pak Kosim tentang alasan tiap bobot, skala 1–3 dan jenis *benefit/cost*. Sertakan tanggal dan sumber keputusan.
- [x] **F-07.** Tetapkan [batas skor S untuk simulasi](PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md#73-aturan-label) dan cocokkan label 81 skenario di Excel dengan Rust.
- [ ] **F-07.** Validasi batas bersama Pak Kosim. Periksa khusus kasus ketika praktikum terhenti tetapi skor S masuk kategori sedang.
- [x] **Persiapan F-10.** Rekap 20 respons checklist menjadi 18 nomor awal. Siapkan 10 calon kasus, daftar cadangan, [lembar pembandingan lokal](../experiments/data/outputs/f10-kosim-20261215/Pembandingan-F10.xlsx) dan [draf pesan WhatsApp](../experiments/data/outputs/f10-kosim-20261215/Pesan-WA-Pak-Kosim.txt). Kedua berkas disimpan di luar Git. Usulan kategori dari status teknis hanya untuk peninjauan internal.
- [ ] **Validasi F-10.** Minta keputusan prioritas untuk **minimal 10 perangkat** dari kumpulan yang sama. Konfirmasikan cakupan perangkat normal karena skala C1 dimulai dari gangguan ringan. Ganti kasus yang tidak dapat dinilai. Lengkapi nama dan kontak narasumber, foto kunjungan, serta surat keterangan atau tanda tangan.

## 2. Kerjakan sambil menunggu

- [x] **Redesign web.** Menu tiga peran, dasbor, formulir, laporan dan prediksi sudah mengikuti [panduan visual](DESIGN.md).
- [x] **Simulasi F-04–F-07.** Masukkan 81 perangkat dari empat lab ke database uji terpisah. Cocokkan 405 nilai, peringkat dan label WP dengan Excel. [Lihat hasil simulasi](VERIFIKASI_F06_F10.md#simulasi-81-perangkat).
- [x] **Simulasi F-08–F-09.** Latih Decision Tree dan Backpropagation dengan pembagian 70:30 dan 80:20. Aktifkan Backpropagation 80:20 di server uji dan periksa prediksi dengan ketiga peran.
- [ ] **Akses aplikasi.** Uji tautan dari perangkat lain dengan akun Admin, Penilai dan Pimpinan. Siapkan versi lokal untuk cadangan demo.
- [ ] **GitHub.** Tinjau dan unggah perubahan lokal tanpa data privat. Riwayat lokal memuat 10 commit pada 7–14 Desember. Konfirmasikan syarat sebaran dua minggu kepada dosen.
- [ ] **F-11.** Latih demo 10 menit. Ubah bobot atau tambah kriteria, isi ulang penilaian, hitung ulang Weighted Product (WP), bandingkan hasil lama dan baru, lalu cek status model.

## 3. Setelah data tersedia

- [ ] **F-12 opsional.** Periksa format data. Gunakan formulir yang ada atau buat impor CSV jika diperlukan.
- [ ] **F-07–F-10.** Periksa kelengkapan data, hitung WP dan terbitkan dataset berlabel. Bandingkan Decision Tree dan Backpropagation pada pembagian 70:30 dan 80:20. Catat selisih dengan keputusan Pak Kosim, pilih model beserta alasannya dan uji ulang prediksi.

## 4. Lengkapi berkas pengumpulan

- [ ] **Kelompok.** Susun laporan 12–15 halaman berisi kebutuhan, Diagram Konteks, DFD Level 1, ERD 3NF, diagram use case, acuan artikel, contoh WP dan evaluasi model. Lengkapi jurnal, refleksi dan deklarasi AI.
- [ ] **Setiap anggota.** Hitung WP dengan tulisan tangan untuk 3 perangkat nyata, beri tanggal dan pindai. Gunakan bobot, pembagian data dan seed sesuai NIM. Sertakan bukti kontribusi Git serta 2 skenario uji penerimaan yang ditulis dan dijalankan sendiri.

[Daftar tugas](TASKS.md) · [Hasil uji teknis](VERIFIKASI_F06_F10.md) · [Panduan pelatihan](../experiments/README.md)
