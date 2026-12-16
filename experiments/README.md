# Eksperimen klasifikasi

F-07–F-10 memakai Rust dengan SmartCore dan Burn. Jalankan perintah dari akar repositori. Gunakan `DATABASE_URL` yang sama dengan aplikasi dan jalankan migrasi SQLx sebelum memulai. Pelatihan memerlukan akses langsung ke database dan dijalankan lokal oleh anggota tim yang berwenang.

## Menyiapkan data

1. Dokumentasikan izin serta keputusan narasumber. Pastikan satu versi berisi 5–6 kriteria beserta bobot, jenis dan skala. Siapkan minimal 60 perangkat berbeda dengan penilaian final dan referensi sumber. Periksa juga tanggal, lokasi dan identitas perangkat.
2. Jalankan WP sekali untuk kumpulan tersebut. Sebagai Admin, buka **Hasil WP → rincian proses → Label dan dataset**. Gunakan mekanisme ini jika narasumber menyepakati ambang S. Jika metodenya berbeda, sesuaikan penerjemahan aturan terlebih dahulu.
3. Tulis satu baris `batas bawah = nama kategori` untuk setiap kelas. Batas pertama 0 mencakup seluruh rentang S positif di bawah batas kedua. Tulis batas selanjutnya dalam urutan naik, dengan titik atau koma desimal. Nilai S persis pada batas masuk ke kelas di baris itu. Sistem memakai S sebelum pembulatan. Catat dasar keputusan tanpa informasi kontak pribadi.
4. Tinjau kategori pada laporan dan CSV. Setiap kategori perlu terwakili. Kembali ke halaman label, konfirmasikan izin, terbitkan dataset privat dan catat ID yang muncul. Penerbitan menyimpan salinan untuk pelatihan dalam PostgreSQL. Laporan berikutnya pada versi yang sama memakai aturan terbaru.

## Menjalankan pelatihan

Sebelum melihat hasil, sepakati dasar pemilihan model bersama tim. PRD mengusulkan macro-F1 dan recall kategori tinggi jika kategori itu digunakan. Untuk komponen individu, seed berasal dari tiga digit terakhir NIM. Simpan digit awal nol pada catatan pribadi. CLI menyimpan nilai bilangan bulat 0–999.

```powershell
$dataset = Read-Host 'ID dataset yang sudah diterbitkan'
$seed = Read-Host 'Tiga digit terakhir NIM'
cargo run --locked --manifest-path experiments/Cargo.toml --bin latih -- $dataset $seed
```

Program menghitung **kedua split** 70:30 dan 80:20. Untuk catatan individu, gunakan 70:30 jika digit terakhir genap atau 80:20 jika ganjil. Setiap pasangan model memakai daftar latih dan uji identik. Pengacakan menggunakan seed dan pembagian per kelas selama jumlah contoh memungkinkan. Satu-satunya contoh sebuah kelas tetap di data latih. Perhatikan jumlah uji per kelas sebelum menarik kesimpulan.

| Algoritme | Pengaturan teknis awal |
| --- | --- |
| Decision Tree | SmartCore, Gini, kedalaman maksimum 6, minimal 2 contoh per daun, nilai kriteria asli |
| Backpropagation | Burn, satu lapisan tersembunyi 12 unit tanh, softmax, cross-entropy, SGD satu batch, laju 0,15, 200 epoch. Min–maks dihitung dari data latih dan digunakan kembali untuk inferensi. Rentang konstan memakai pembagi 1. |

ID perangkat, skor S dan V, peringkat, serta label dikeluarkan dari fitur. Urutan ID konfigurasi dan pemetaan kelas disimpan bersama model. PostgreSQL menyimpan empat eksperimen sekaligus. Setiap eksekusi membuat salinan tersendiri di `experiments/artifacts/pelatihan-<id>-<waktu>/` berisi dataset, `sumber.json`, model dan evaluasi setiap eksperimen. Direktori `data/` dan `artifacts/` diabaikan Git. Lindungi juga akses ke database dan cadangannya.

## Meninjau dan memilih

- Buka **Evaluasi model**. Filter menurut dataset. Periksa jumlah sampel, akurasi, macro-F1, precision, recall, F1, confusion matrix, pembagian data dan parameter untuk setiap eksperimen. Baris matriks memuat kelas WP dan kolom memuat prediksi. Penyebut nol menghasilkan nilai 0.
- Admin mengisi alasan pemilihan lalu mengaktifkan satu eksperimen. Perubahan versi kriteria atau aturan membuat model lama tidak dapat dipakai sampai model yang cocok dipilih. Ketiga peran bisa membuka **Prediksi prioritas** dan memilih satu kondisi per kriteria. Prediksi tidak menulis ulang penilaian maupun WP.
- Admin memasukkan keputusan asli untuk minimal 10 perangkat di **Pembandingan narasumber** pada rincian eksperimen. Gunakan referensi sumber singkat dan tulis alasan selisih hanya jika dikonfirmasi. Memilih perangkat yang sudah dicatat memperbarui satu keputusan untuk seluruh eksperimen pada dataset itu. Kecocokan dengan narasumber dihitung terpisah dari akurasi pada data uji.

[Pemeriksaan teknis dan batas hasil](../docs/verifikasi/VERIFIKASI_F06_F10.md) · [Spesifikasi PRD](../docs/PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md)
