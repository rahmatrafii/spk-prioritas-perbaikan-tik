# F-11 · Demo perubahan kriteria

**15 Desember 2026 · Lulus uji teknis lokal, kedua skenario pada simulasi 60 komputer.** Admin mengubah konfigurasi, Penilai menghitung ulang Weighted Product (WP), lalu Pimpinan membuka hasilnya. [Kriteria penerimaan dan alur demo](../PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md#13-uji-penerimaan-dan-skenario-demo)

| Skenario terpisah dari versi 1 | Uji otomatis pada 60 unit | Arsip dua uji pada 81 unit | Hasil |
| --- | ---: | ---: | --- |
| Ubah bobot asli C1 dari 30 ke 40 | 10,935 detik | 9,674 dan 9,656 detik | Bobot normal C1 menjadi 0,363636. Peringkat 2 dan 3 bertukar. |
| Tambah C6 bertipe benefit, bobot 10, skala 1–2 | 13,518 detik | 9,974 dan 9,897 detik | C6 wajib diisi. Setelah lengkap, WP menghitung enam kriteria. |

Playwright menjalankan Chrome 159 di Windows pada kode `77048fe`. Pengukuran dimulai saat membuka laporan pembanding dan berakhir setelah memeriksa riwayat, prediksi, dan laporan baru. Akun sudah masuk dan laporan awal sudah disiapkan. **Durasi presentasi tim dalam batas 10 menit belum diukur.**

## Panduan latihan 10 menit

Gunakan salinan terpisah dari [simulasi 60 perangkat](VERIFIKASI_F06_F10.md#simulasi-60-perangkat). Siapkan sesi Admin, Penilai, dan Pimpinan di profil browser terpisah. Pada versi 1, jalankan WP untuk tiga perangkat di bawah sebagai pembanding. C4 kini menghitung jumlah komponen bermasalah. Gunakan tiga perangkat yang sama setiap kali mengulang WP karena skor V bergantung pada seluruh peserta perhitungan.

| Perangkat simulasi | C1 | C2 | C3 | C4 | C5 | C6 khusus skenario tambah |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| SIM-DB-02 | 2 | 2 | 2 | 2 | 2 | 1 |
| SIM-DB-04 | 3 | 3 | 3 | 3 | 1 | 1 |
| SIM-DB-10 | 3 | 3 | 1 | 1 | 2 | 2 |

1. **Menit 0–1 · Admin.** Buka **Hasil WP** untuk tiga perangkat tadi. Tunjukkan urutan awal SIM-DB-04, SIM-DB-02, SIM-DB-10.
2. **Menit 1–3 · Admin.** Pilih **Kriteria dan skala → Buat draf versi → Salin versi 1**. Beri nama draf. Pilih satu skenario di atas. Simpan perubahan, lalu pilih **Aktifkan versi → Ya, aktifkan versi**. C6 hanya contoh pengujian dengan nama *Indikator uji F-11*.
3. **Menit 3–6 · Penilai.** Buka **Penilaian** dan pastikan versi baru aktif. Buat satu draf per perangkat, isi semua nilai untuk versi baru, lalu pilih **Finalisasi**. Pada skenario C6, coba kosongkan C6 sekali untuk menunjukkan validasi, kemudian lengkapi.
4. **Menit 6–8 · Penilai.** Buka **Hasil WP → Hitung Weighted Product**. Pilih versi baru, klik **Tampilkan penilaian**, centang ketiga perangkat, lalu **Jalankan perhitungan**.
5. **Menit 8–10 · Pimpinan.** Buka hasil lama dan baru. Tunjukkan perbedaan peringkat, lalu buka **Prediksi prioritas**. Jelaskan alasan model versi 1 tidak dipakai untuk versi 2.

## Hasil yang bisa dicocokkan

| Perangkat | Awal · peringkat dan V | Bobot C1 berubah · peringkat dan V | C6 ditambah · peringkat dan V |
| --- | --- | --- | --- |
| SIM-DB-04 | 1 · 0,438029 | 1 · 0,432638 | 1 · 0,420372 |
| SIM-DB-02 | 2 · 0,283738 | 3 · 0,280980 | 3 · 0,283265 |
| SIM-DB-10 | 3 · 0,278232 | 2 · 0,286383 | 2 · 0,296362 |

- **Perhitungan.** Nilai setiap kriteria, bobot normal, skor S dan V serta urutan cocok dengan pemeriksaan program terpisah hingga enam desimal. Ketiga contoh mempertahankan skor numerik yang sama pada kedua cakupan.
- **Validasi.** C6 kosong menghasilkan HTTP 422. Lima pilihan sebelumnya tetap terisi. Setelah C6 diisi, ketiga penilaian berhasil difinalkan.
- **Riwayat.** Nilai final lama tetap dapat dibuka. Ekspor CSV sebelum dan sesudah perubahan identik untuk laporan 60 perangkat dan laporan tiga perangkat versi 1. Keduanya diperiksa dengan SHA-256.
- **Kategori dan prediksi.** Versi 2 menampilkan *Belum dikategorikan* karena belum memiliki aturan label. Formulir prediksi versi 1 yang dikirim setelah aktivasi ditolak dengan HTTP 409. Dasbor dan halaman prediksi ketiga peran menyatakan belum ada model yang cocok. Pelatihan ulang di luar cakupan F-11.
- **Isolasi.** Setiap putaran memakai salinan PostgreSQL baru tanpa sesi login lama. Semua salinan sudah dihapus. Database simulasi aktif tetap memakai versi 1, 60 penilaian, 60 hasil WP dan model eksperimen 4.

Bukti pengujian untuk 60 unit tersimpan di `UAS/laporan/F11-60-20261215/` pada folder `bobot` dan `kriteria`. Bukti versi sebelumnya tetap di `UAS/laporan/F11-20261215/` sebagai arsip. Data uji hanya untuk demonstrasi teknis.

**Penggunaan AI.** OpenAI Codex membantu mengotomatiskan uji browser, memeriksa hasil dan menyusun panduan ini. Contoh permintaan pengguna untuk pengujian F-11 adalah “oke kalo gitu kerjakan nomer 1 dulu”. Setiap anggota tetap menjalankan UAT individunya sendiri.
