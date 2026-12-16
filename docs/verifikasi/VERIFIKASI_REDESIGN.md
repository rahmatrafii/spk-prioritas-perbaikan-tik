# Verifikasi antarmuka SPK Lab TIK

**15 Desember 2026 · 26 tampilan diuji secara lokal di Chrome**

[Acuan desain](../DESIGN.md) · [Referensi visual](../aset/referensi-desain.jpg) · [PRD](../PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md) · [Tahapan](../TASKS.md#redesign-antarmuka)

Dasbor mengikuti tata letak referensi. Menu aktif dan kartu pertama berwarna hitam. Grafik, prioritas perangkat dan riwayat WP menggantikan informasi toko. Tombol dan menu memakai [ikon SVG lokal](../../src/icons.rs). Hak akses tetap diperiksa di server.

## Cakupan

| Nomor | Bagian | Tampilan |
| --- | --- | --- |
| 01–04 | Akses dan navigasi | Awal, masuk, halaman tidak ditemukan, dasbor |
| 05–07 | F-01 | Daftar, tambah dan ubah akun |
| 08–13 | F-02 | Daftar lokasi dan perangkat, tambah dan ubah lokasi, tambah dan ubah perangkat, riwayat perangkat |
| 14–17 | F-03 | Daftar versi, rincian versi, tambah dan ubah kriteria beserta skalanya |
| 18 | F-04 | Penilaian, termasuk draf dan finalisasi dalam halaman yang sama |
| 19–23 | F-05–F-07 | Riwayat WP, hitung WP, laporan, cetak, label dan dataset |
| 24–26 | F-08–F-10 | Evaluasi, rincian eksperimen dengan pembanding, prediksi prioritas |

Variasi peran, keadaan kosong dan hasil validasi dihitung sebagai bagian dari halaman terkait. Nomor mengikuti urutan pratinjau.

## Hasil pemeriksaan

| Pemeriksaan | Bukti |
| --- | --- |
| Tata letak | Pada 320, 375, 640, 768 dan 1280 px, seluruh halaman memiliki satu judul utama dan tidak bergulir mendatar. Hasil sama pada zoom Chrome 200% di jendela 1280 × 900. Tabel lebar dapat digulir di dalam panel. |
| Navigasi | Admin mendapat 8 menu, Penilai 7 dan Pimpinan 5. Pencarian kode membuka inventaris yang sudah tersaring. Tombol tutup dan Escape mengembalikan fokus ke Menu. Menu yang terbuka ditutup saat beralih ke desktop. |
| Dasbor | Dalam satu skenario, angka 64 perangkat aktif, 60 penilaian final dan proses #6 cocok dengan basis data sementara. Semua 30 perangkat dengan peringkat pertama yang sama dapat dijangkau lewat keyboard. Tabel harian memuat 3 proses pekan berjalan dan 1 pada periode pembanding. |
| Kondisi khusus | Diuji saat belum ada WP, saat hanya ada satu hari aktivitas dan saat belum ada model yang cocok. Kegagalan baca menampilkan **Coba lagi** tanpa angka palsu. Pimpinan menerima 403 saat membuka akun. Tanpa sesi, pengguna diarahkan ke halaman masuk. |
| Formulir | Pengiriman kedua dibatalkan selama formulir sibuk. Draf, validasi, finalisasi, prediksi dengan keyboard, tombol Kembali dan pengisian perangkat berikutnya diuji. Pengiriman dasar tetap memakai formulir HTML. |
| WP | Skor S dan V, urutan, label, riwayat dan CSV diperiksa. Pada media cetak Chrome, menu dan tombol hilang, sedangkan tabel skor tetap tampil. Contoh laporan dibuat dalam PDF A4. |
| Model | Dua algoritme pada pembagian 70/30 dan 80/20, tiga peran, sepuluh pembanding sintetis dan penolakan model lama sesudah perubahan aturan maupun versi kriteria lulus uji. |
| Kontras | Terhadap putih, rasio teks utama 18,58 banding 1, teks pendukung 6,23 banding 1, batas masukan formulir 3,66 banding 1 dan fokus biru 6,43 banding 1. |

## Cara mengulang

1. Gunakan PostgreSQL sementara, migrasi lengkap, akun demo dan server lokal sesuai [petunjuk proyek](../../README.md). Panduan uji integrasi ada di [F-01–F-06](VERIFIKASI_F01_F06.md) dan [F-06–F-10](VERIFIKASI_F06_F10.md).
2. Jalankan `node scripts/uat-ui.mjs http://127.0.0.1:3000` dengan alamat server lokal yang dipakai dan variabel kata sandi demo. Skrip ini memeriksa menu, tautan aktif, ikon dan ringkasan per peran.
3. Jalankan kembali skrip `uat-akun`, `uat-inventaris`, `uat-kriteria`, `uat-penilaian`, `uat-wp`, `uat-ml` dan `uat-model` sesuai petunjuk masing-masing. Untuk uji perubahan versi, gunakan dataset uji baru dengan opsi `--ganti-versi`.
4. Periksa tampilan di browser pada ukuran di atas. Gunakan Tab, Enter, Escape dan tombol panah, lalu periksa laporan dengan Ctrl+P. Berkas pratinjau lokal ada di `target/ui-qa/pratinjau/` dan tidak ikut Git.

Pemeriksaan kode yang lulus mencakup format Rust, Clippy untuk SSR dan hidrasi WASM dengan peringatan sebagai kesalahan, build Leptos, 8 tes aplikasi serta 7 tes eksperimen.

## Batas pengujian dan penggunaan AI

Seluruh pengujian menggunakan akun demo dan data sintetis. Tanggal beberapa proses uji diatur untuk memeriksa dua periode grafik. Tangkapan layar mewakili beberapa tahap pengujian. Hasil model, label dan keputusan uji tidak boleh dipakai sebagai bukti wawancara atau penelitian. Peramban lain, ponsel fisik, cetak fisik dan akses publik belum diuji dalam tahap ini.

Codex membantu menerapkan tampilan berdasarkan gambar dan panduan proyek, menulis uji navigasi, menjalankan pengujian lokal dan menyusun catatan ini. Pengujian mandiri anggota kelompok dan latihan demo F-11 tetap perlu dilakukan.
