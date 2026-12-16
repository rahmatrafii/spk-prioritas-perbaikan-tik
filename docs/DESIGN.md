# Panduan desain SPK Lab TIK

**Diterapkan secara lokal pada 15 Desember 2026** · [Verifikasi 26 tampilan](verifikasi/VERIFIKASI_REDESIGN.md)

[Acuan visual utama](aset/referensi-desain.jpg) · [Halaman dan kebutuhan](PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md#6-halaman-aplikasi) · [Rencana pengerjaan](TASKS.md#redesign-antarmuka)

Gunakan tampilan dasbor monokrom pada gambar. Pengguna perlu langsung melihat **perangkat yang diprioritaskan dan hasil Weighted Product (WP) yang mendasarinya**.

<details>
<summary>Lihat gambar referensi</summary>

![Dasbor dengan menu kiri, tiga kartu ringkasan, grafik, daftar dan tabel riwayat](aset/referensi-desain.jpg)

</details>

## 1. Apa yang berubah

[Dasbor](../src/server/dashboard.rs) menampilkan prioritas, riwayat WP dan status model sesuai peran. [Navigasi](../src/server/ui.rs) dipakai bersama pada seluruh modul. [Tata letak](../style/main.css) menggunakan ruang lebar untuk dasbor dan laporan serta membatasi lebar formulir agar mudah dibaca.

Pada referensi, menu aktif dan kartu hitam pertama langsung menarik perhatian. Gunakan pola itu untuk menandai posisi pengguna dan angka utama. Perbesar teks kecil agar kode perangkat dan skor mudah dibaca. Abaikan bingkai browser, promosi, data toko, dan kontrol yang belum memiliki fungsi.

## 2. Susunan dasbor

Sketsa desktop untuk Admin. Teks dalam kurung siku menandai data yang akan ditampilkan.

```text
 SPK Lab TIK           Cari kode perangkat            [Inisial] [Nama] [Peran] Keluar

 ■ Dasbor              Selamat datang, [Nama]
   Lokasi & perangkat  Ringkasan kondisi perangkat dan hasil perhitungan terbaru
   Kriteria dan skala
   Penilaian           ┌──────────────────┐ ┌──────────────────┐ ┌──────────────────┐
   Hasil WP            │ Perangkat aktif  │ │ Penilaian final  │ │ WP terbaru       │
   Prediksi prioritas  │ [Jumlah]         │ │ [Jumlah]         │ │ [ID proses]      │
   Evaluasi model      │ Semua lokasi     │ │ [Versi aktif]    │ │ [Tanggal]        │
   Kelola akun         └──────────────────┘ └──────────────────┘ └──────────────────┘
                       ┌────────────────────────────┐ ┌─────────────────────────────┐
                       │ Aktivitas WP               │ │ Prioritas perbaikan         │
                       │ [Grafik per hari]          │ │ [Peringkat, kode, kategori] │
                       │ [Periode dan legenda]      │ │ Lihat hasil lengkap         │
                       └────────────────────────────┘ └─────────────────────────────┘
 ┌──────────────────┐  ┌────────────────────────────────────────────────────────────┐
 │ Model prediksi   │  │ Riwayat WP                                     Lihat semua │
 │ [Status model]   │  │ Proses   Waktu   Versi   Jumlah perangkat   Laporan        │
 │ Lihat evaluasi   │  │ [Data dari setiap proses]                   Buka           │
 └──────────────────┘  └────────────────────────────────────────────────────────────┘
```

### Navigasi sesuai peran

| Peran | Menu dan tindakan |
| --- | --- |
| Semua peran | Dasbor, Kriteria dan skala, Hasil WP, Prediksi prioritas, Evaluasi model. Tampilkan profil dan **Keluar** di kanan atas. |
| Admin dan Penilai | Tambahkan Lokasi dan perangkat, Penilaian, pencarian kode perangkat dan aksi Hitung WP. Pencarian mengarah ke filter inventaris yang sudah ada. |
| Khusus Admin | Tampilkan Kelola akun, pengaturan lokasi dan kriteria, penerbitan dataset, aktivasi model dan pencatatan pembanding. |
| Pimpinan | Di kiri atas tampilkan judul halaman. Isi tiga kartu dengan jumlah perangkat pada proses terakhir, versi yang digunakan dan ID proses terakhir. Arahkan ke laporan dan ekspor. |

Gunakan nama, inisial dan peran dari sesi. Pertahankan tanda menu aktif pada halaman rincian. Hilangkan lonceng, pintasan pencarian dan menu tambahan sampai fungsinya tersedia. Ikuti [matriks akses](PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md#3-aktor-dan-akses) pada setiap halaman.

### Isi panel dan sumber data

- **Tiga kartu.** Kartu pertama hitam, dua berikutnya putih. Untuk Admin dan Penilai, hitung perangkat berstatus aktif dan jumlah penilaian final pada versi aktif. Bedakan jumlah penilaian dari jumlah perangkat unik. Tampilkan tanggal dan versi pada hasil terbaru meskipun versinya sudah berganti.
- **Grafik kiri.** Grafik garis menunjukkan jumlah proses WP per hari selama tujuh hari terakhir (WIB). Gunakan garis ungu utuh untuk periode ini dan biru putus-putus untuk tujuh hari sebelumnya bila tersedia. Sertakan legenda, satuan dan tabel angka. Jika riwayat masih singkat, tampilkan ringkasan jumlah dan tanggal.
- **Daftar kanan.** Tampilkan peringkat 1–3 dari proses WP terbaru, termasuk perangkat dengan peringkat seri. Tulis kode, nama perangkat dan kategori yang tersimpan. Gunakan “Belum berlabel” bila aturan belum ada. Tautkan ke proses yang sama.
- **Tabel bawah.** Tampilkan lima proses terbaru, urut dari yang paling baru. **Buka** menuju rincian untuk cetak atau ekspor CSV. **Lihat semua** menuju riwayat lengkap.
- **Panel hitam di kiri bawah.** Tampilkan model yang cocok dengan versi kriteria dan aturan saat ini, atau “Belum ada model yang cocok”. Beri tautan ke evaluasi. Pada layar pendek, panel mengikuti menu agar tidak menutupnya.

Ringkasan, grafik dan status model dibaca dalam satu transaksi dengan izin pengguna aktif. Jangan mengisi angka, tren, kategori atau keputusan narasumber dengan data rekaan.

## 3. Warna dan ukuran

Tiga warna dasar diambil dari gambar. Tipografi, warna pendukung dan ukuran berikut menjadi acuan web SPK Lab TIK.

| Nilai dasar | Fungsi | Penerapan |
| --- | --- | --- |
| `#FAFAFA` dan `#FFFFFF` | Latar dan permukaan | Area kerja abu sangat muda, menu samping, formulir dan panel putih |
| `#131313` dan `#FFFFFF` | Penekanan | Teks utama hitam. Menu aktif, tombol utama dan kartu pertama hitam dengan teks putih |
| `#606068` dan `#D4D4D8` | Teks pendukung | Keterangan abu gelap di panel putih, abu terang di kartu hitam |
| `#E8E8EB` dan `#85858E` | Garis | Pemisah tabel halus, batas masukan lebih tegas |
| `#6741C7` dan `#225ABD` | Data dan fokus | Garis grafik ungu dan biru, fokus biru pada latar terang |
| `#166344` di `#E7F6EE` | Berhasil | Final, Aktif |
| `#874A0B` di `#FFF2DB` | Perlu tindakan | Draf, Belum lengkap |
| `#A82A32` di `#FDECEE` | Kesalahan | Nilai tidak valid, Gagal menyimpan |

- **Huruf.** Utamakan sans-serif sistem yang sudah tersedia. Judul halaman 28–32 px, angka utama 28 px, judul panel 18 px, isi dan masukan 16 px, tabel serta keterangan 14 px. Gunakan bobot 400, 500 dan 600. Pada tabel, ratakan angka ke kanan dengan lebar digit seragam.
- **Ruang.** Gunakan kelipatan 4 px. Jarak antarkomponen 8–12 px, antarpanel 20 px dan ruang dalam panel 20–24 px. Sudut panel 12 px, tombol dan masukan 8 px. Hindari bayangan tebal.
- **Kontrol.** Ikon garis 18–20 px dengan label. Target sentuh minimal 44 × 44 px. Aksi utama hitam, aksi kedua putih bergaris. Saat disorot, gunakan abu muda pada menu biasa. Fokus keyboard berupa garis 3 px berjarak 2 px, biru pada latar terang dan putih pada latar gelap.

[Ikon Lucide](../src/icons.rs) dipasang sebagai SVG lokal pada menu, tombol aksi, pencarian dan kartu. Gunakan ikon yang sama untuk tindakan yang sama. Ikon pendamping teks memakai `aria-hidden`. Kontrol yang hanya berisi ikon seperti **Keluar** dan **Tutup menu** memiliki nama aksesibel. [Lisensi ikon](licenses/lucide.txt).

Gunakan bahasa Indonesia dan satu aksi utama per halaman. Setiap masukan memiliki label yang tetap terlihat. Tulis status dengan kata yang jelas agar warna hanya menjadi petunjuk tambahan.

## 4. Tata letak responsif dan halaman lain

| Lebar layar | Tata letak |
| --- | --- |
| ≥ 1024 px | Menu samping putih 232 px. Area utama fleksibel dengan tepi 24–32 px. Tiga kartu sejajar, dua panel sama lebar, tabel selebar konten. |
| 768–1023 px | Menu dibuka dari tombol **Menu**. Pertahankan tiga kartu bila label terbaca. Susun grafik dan daftar secara vertikal bila ruang sempit. |
| < 768 px | Satu kolom dengan tepi 16 px. Urutan konten berupa judul, kartu, daftar prioritas, grafik dan riwayat. Batasi gulir mendatar pada tabel lebar. |

Menu layar kecil dapat ditutup dengan tombol **Tutup** atau Escape. Kembalikan fokus ke pemicu dan pertahankan urutan Tab sesuai tampilan. Pada ponsel, letakkan pencarian perangkat di bawah bilah atas agar nama dan tombol menu tetap terbaca.

| Halaman | Pedoman |
| --- | --- |
| Awal, Masuk dan 404 | Identitas SPK Lab TIK, panel tunggal maksimal 420 px tanpa menu internal. Pertahankan isi otomatis dan tempel kata sandi. |
| Akun, perangkat dan kriteria · F-01–F-03 | Letakkan judul dan aksi utama di atas daftar. Dekatkan filter dengan tabel. Pisahkan aksi arsip dan nonaktifkan dari ubah. Bedakan versi draf dan aktif. |
| Penilaian · F-04 | Formulir maksimal 640 px. Tampilkan perangkat, versi dan petunjuk skala. Pisahkan **Simpan draf** dan **Finalisasi**. Jelaskan bahwa finalisasi mengunci nilai. |
| Hasil WP dan label · F-05–F-07 | Dahulukan peringkat dan identitas perangkat. Tampilkan S dan V utuh, rincian bobot, versi dan aturan label. Sembunyikan navigasi dan tombol saat mencetak. |
| Evaluasi dan prediksi · F-08–F-10 | Pertahankan empat eksperimen, metrik per kelas dan pembandingan per perangkat. Prediksi hanya meminta nilai kriteria. Tampilkan kategori dan versi model di atas formulir. Bila model tidak cocok, jelaskan penyebabnya dan arahkan ke evaluasi. |

## 5. Kondisi yang perlu dirancang

| Kondisi | Respons antarmuka |
| --- | --- |
| Belum ada hasil WP | Tampilkan “Belum ada perhitungan WP”. Tawarkan **Hitung WP** kepada Admin dan Penilai bila syaratnya terpenuhi. Untuk Pimpinan, jelaskan kapan hasil akan muncul. |
| Sedang menyimpan | Tampilkan “Menyimpan…” dan cegah pengiriman ganda sampai ada respons. |
| Data gagal dimuat | Tampilkan pesan pada panel terkait dan **Coba lagi**. Jangan mengganti kegagalan dengan angka nol. |
| Isian salah | Pertahankan nilai yang valid. Jelaskan koreksi di dekat kolom dan arahkan fokus ke kesalahan pertama. |
| Akses ditolak atau sesi habis | Tawarkan **Kembali ke dasbor** atau **Masuk** sesuai kondisi tanpa menampilkan data terlarang. |

[Urutan pengerjaan dan pemeriksaan](TASKS.md#redesign-antarmuka) · [Verifikasi F-01–F-06](verifikasi/VERIFIKASI_F01_F06.md) · [Verifikasi F-06–F-10](verifikasi/VERIFIKASI_F06_F10.md)
