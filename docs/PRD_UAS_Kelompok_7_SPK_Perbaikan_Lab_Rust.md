# PRD UAS Sistem Informasi Kelompok 7

**Judul proyek**

Sistem Pendukung Keputusan dan Prediksi Prioritas Perbaikan Perangkat TIK di Laboratorium dan Ruang Kelas Berbasis Web Menggunakan Weighted Product dan Model Klasifikasi

- **Status dokumen** — Persetujuan atas [lima kriteria dan bobot kelompok](#71-penetapan-kriteria) dilaporkan pada 15 Desember 2026. [Batas prioritas](#73-aturan-label) sudah diuji pada simulasi. Alasan pembobotan, cakupan data dan validasi lapangan masih perlu dilengkapi.
- **Tanggal** — 5 Desember 2026
- **Bahasa dan framework utama** — Rust dengan Leptos

## 1. Ringkasan produk

Teknisi atau pengelola sarana perlu menentukan perangkat TIK mana yang perlu ditangani lebih dahulu saat beberapa perangkat laboratorium atau ruang kelas mengalami gangguan. Sistem mencatat hasil pemeriksaan, menghitung prioritas dengan Weighted Product (WP), dan menampilkan alasan pemeringkatan melalui kriteria, bobot, nilai alternatif, serta hasil vektor S dan V. Pimpinan dapat meninjau hasil dan mengekspor laporan.

Sistem juga menyediakan mode prediksi untuk satu perangkat. Setelah login, pengguna mengisi nilai kriteria, lalu model memberi kategori prioritas tanpa meminta pengguna memasukkan bobot. Kategori tersebut dipelajari dari label hasil WP. Keputusan perbaikan tetap berada pada pengelola fasilitas.

| Aspek | Keputusan proyek |
| --- | --- |
| Lokasi utama | Inventaris 16 Desember 2026 meliputi Basis Data, Network dan Programming di UIN Maulana Malik Ibrahim Malang, 20 PC per lab. Multimedia ada pada simulasi 15 Desember. |
| Batas cakupan | Satu komputer beserta periferalnya dihitung sebagai satu alternatif. Konfirmasi identitas, kondisi dan izin penggunaan data per unit dengan pengelola. |
| Data | Satu baris dataset eksperimen mewakili satu penilaian perangkat nyata dengan satu versi kriteria. Target minimum 60 alternatif. |
| Implementasi | Leptos untuk web full-stack Rust, dengan Axum di sisi server. Perhitungan WP, pelatihan dua model, dan prediksi menggunakan Rust. |
| Pengisian | Mekanisme entri mengikuti format yang tersedia dari teknisi. Sistem memiliki formulir penilaian, dengan opsi impor jika sumber datanya terstruktur dan membutuhkannya. |
| Akses | Alamat web publik. Halaman dan fungsi operasional, termasuk mode prediksi, mensyaratkan login. |
| Keputusan dari narasumber | Alur pemeriksaan dan pengajuan sudah tercatat. Lengkapi catatan narasumber tentang alasan pembobotan, skala, jenis benefit/cost dan batas kategori prioritas. |

## 2. Tujuan dan ruang lingkup

1. Peserta dapat mengubah konfigurasi penilaian dan menjalankan ulang WP melalui antarmuka web.
2. Petugas dapat membandingkan prioritas antarperangkat dan menelusuri hasil hingga nilai kriteria yang digunakan.
3. Pengguna dapat memperoleh kategori prioritas untuk satu penilaian dengan mengisi nilai kriteria.
4. Kelompok dapat mereproduksi eksperimen dua model pada dua pembagian data dan membandingkan sistem dengan penilaian narasumber.
5. Kelompok dapat mendemokan perubahan satu bobot atau penambahan satu kriteria dalam 10 menit.

| Prioritas | Cakupan |
| --- | --- |
| Wajib UAS | Login tiga peran, data perangkat, CRUD kriteria dan bobot, skala penilaian, entri nilai, WP dengan S dan V, peringkat, ekspor laporan, dua model klasifikasi, mode prediksi, serta evaluasi eksperimen. |
| Pendukung pelaksanaan | Pengelompokan perangkat menurut lab atau ruang kelas, filter daftar, versi konfigurasi, dokumentasi setup, dan paket demo lokal. |
| Bergantung pada sumber data | Impor tabel dengan pratinjau dan validasi jika teknisi menyediakan format terstruktur dan volume data membuat impor layak. |
| Di luar lingkup UAS | Pemesanan suku cadang, jadwal teknisi, pembayaran, pemantauan perangkat otomatis, dan aplikasi seluler native. |

## 3. Aktor dan akses

| Aksi | Admin | Penilai | Pimpinan |
| --- | --- | --- | --- |
| Kelola akun dan tugas peran | Ya | Tidak | Tidak |
| Kelola lokasi, kriteria, bobot, dan skala | Ya | Lihat konfigurasi aktif | Lihat konfigurasi aktif |
| Kelola perangkat dan masukkan penilaian | Ya | Ya | Lihat hasil |
| Finalisasi penilaian dan jalankan WP | Ya | Ya | Lihat hasil |
| Lihat riwayat peringkat dan evaluasi | Ya | Ya | Ya |
| Ekspor laporan | Ya | Ya | Ya |
| Uji satu prediksi berbasis nilai kriteria | Ya, setelah login | Ya, setelah login | Ya, setelah login |

**Narasumber** adalah teknisi atau pengelola sarana yang menjelaskan proses penilaian, membantu menyepakati kriteria, dan memberi keputusan pembanding minimal 10 alternatif. Akun aplikasi diberikan jika ia juga berpartisipasi sebagai penilai atau pimpinan. Pengguna tanpa sesi aktif diarahkan ke halaman masuk saat membuka modul aplikasi.

## 4. Alur utama

```mermaid
flowchart TD
    A["Konfigurasi kriteria dan bobot"] --> B["Penilaian perangkat"]
    B --> C["Hitung S dan V, lalu urutkan"]
    C --> D["Tetapkan kategori berdasarkan WP"]
    D --> E["Latih dan bandingkan dua model"]
    E --> F["Aktifkan model untuk prediksi"]
```

- **Admin** menyiapkan lab atau ruang kelas, akun, dan versi kriteria. Versi dapat diaktifkan jika semua bobot, jenis, dan skala valid.
- **Penilai** memilih perangkat, mengisi nilai, memeriksa isian, dan memfinalkan penilaian. Setelah memilih kumpulan alternatif dengan versi yang sama, ia menjalankan WP.
- **Pimpinan** meninjau urutan, membuka rincian skor dan versi, lalu mengekspor laporan dari satu proses WP.
- **Kelompok** menggunakan penilaian nyata dan hasil WP untuk menyiapkan dataset, menjalankan eksperimen, membandingkan hasil, dan menerbitkan satu model.
- **Pengguna yang sudah login** mengisi nilai kriteria di mode prediksi. Sistem menampilkan satu kategori prioritas dan versi model yang dipakai.

## 5. Kebutuhan fungsional dan kriteria penerimaan

| ID | Kebutuhan | Kriteria penerimaan |
| --- | --- | --- |
| F-01 | Login, logout, dan pembatasan tiga peran | Akun dengan peran yang benar dapat menggunakan fitur yang diizinkan. Halaman terlindungi mengarahkan pengguna tanpa sesi ke login. Permintaan langsung ke fungsi server, termasuk prediksi, ditolak jika sesi atau perannya tidak sah. |
| F-02 | Kelola perangkat dan lokasi | Perangkat dapat dicari berdasarkan kode, lab, atau ruang kelas. Kode perangkat unik sesuai aturan inventaris. Perangkat yang sudah memiliki riwayat dapat diarsipkan. |
| F-03 | Kelola kriteria, skala, jenis benefit/cost, dan bobot | Admin dapat menambah, melihat, mengubah, dan menghapus draf yang belum dirujuk. Perubahan konfigurasi yang sudah dipakai menghasilkan versi baru. Aktivasi memeriksa bobot positif dan skala yang valid. |
| F-04 | Catat nilai tiap perangkat | Form dibuat dari kriteria pada versi yang dipilih. Penilaian bisa disimpan sebagai draf. Finalisasi hanya berhasil ketika seluruh nilai yang diperlukan valid dan terisi. |
| F-05 | Hitung WP untuk satu kumpulan penilaian | Penilai dapat memilih minimal dua alternatif lengkap dari satu versi kriteria. Sistem menampilkan bobot normal, S, V, dan urutan. Riwayat mencatat waktu, versi, dan alternatif yang dipakai. |
| F-06 | Tampilkan dan ekspor laporan WP | Tampilan rincian menunjukkan versi, nilai, S, V, peringkat, dan kategori jika tersedia. CSV bisa dibuka dan isinya cocok dengan hasil di layar. Halaman laporan memiliki tampilan siap cetak. |
| F-07 | Tetapkan label dari hasil WP | Data eksperimen memiliki nilai kriteria dan label yang bisa ditelusuri ke proses WP serta aturan label yang dipakai. Ketika aturan label belum ditetapkan, dataset pelatihan belum dapat diterbitkan. |
| F-08 | Latih dan bandingkan dua model | Eksperimen membandingkan Decision Tree dan jaringan saraf Backpropagation pada 70:30 dan 80:20. Pembagian, seed, versi data, dan metrik bisa diperiksa kembali. |
| F-09 | Prediksi untuk akun yang sudah login | Form dan fungsi prediksi mensyaratkan sesi aktif. Form menggunakan skala yang cocok dengan model aktif. Prediksi mengembalikan kategori untuk input valid. Jika model yang cocok belum tersedia, sistem menampilkan statusnya. |
| F-10 | Bandingkan dengan penilaian narasumber | Evaluasi mencatat minimal 10 alternatif, keputusan manual narasumber, hasil sistem yang dibandingkan, dan ringkasan kesepakatan atau selisih. |
| F-11 | Tangani perubahan saat demo | Admin dapat mengubah bobot atau menambah kriteria lewat UI. Sistem membuat versi baru, menerima penilaian yang diperlukan, dan menghitung ulang WP pada sampel demo. Hasil lama tetap dapat dibuka. |
| F-12 | Impor terstruktur jika dibutuhkan | Format dipilih setelah meninjau sumber teknisi. Pratinjau melaporkan baris duplikat, kode tidak dikenal, atau nilai di luar skala sebelum data disimpan. |

## 6. Halaman aplikasi

| Halaman | Isi utama | Aksi utama |
| --- | --- | --- |
| Masuk | Identitas akun dan kata sandi | Masuk, tampilkan pesan validasi yang sesuai |
| Dasbor | Ringkasan perangkat, penilaian, dan proses WP terbaru sesuai peran | Buka inventaris, mulai penilaian, atau buka hasil |
| Lokasi dan perangkat | Daftar, kode inventaris, lab atau ruang kelas, status, dan riwayat | Cari, filter, tambah, ubah, atau arsipkan perangkat |
| Kriteria dan skala | Versi, jenis benefit/cost, bobot, serta definisi setiap pilihan nilai | Buat versi, ubah draf, tinjau, aktifkan |
| Penilaian | Identitas perangkat, tanggal dan referensi sumber bila tersedia, serta form nilai | Simpan draf atau finalisasi |
| Hasil WP | Pilihan proses atau kumpulan alternatif, tabel peringkat, dan rincian perhitungan | Jalankan, lihat rincian S dan V, ekspor |
| Evaluasi | Empat hasil eksperimen, versi dataset, metrik per kelas, dan pembandingan manual | Filter eksperimen dan lihat perbandingan |
| Mode prediksi | Halaman terlindungi dengan form kriteria, petunjuk skala, dan kategori hasil | Prediksi setelah login dan mulai pengisian baru |
| Kelola akun | Daftar akun, status, dan peran | Tambah, ubah, atau nonaktifkan akun |

## 7. Aturan bisnis dan Weighted Product

### 7.1 Penetapan kriteria

**Hasil wawancara.** Menurut [catatan wawancara, halaman 1–2](<../UAS/wawancara/Data Hasil Wawancara & Rancangan Web Sistem Informasi Lab.pdf>), teknisi memeriksa perangkat satu per satu. Perbaikan ringan dapat langsung dilakukan bila komponen tersedia. Kemudahan servis berbeda menurut tipe perangkat. Perbaikan berat atau kebutuhan pengadaan diajukan melalui Kepala Lab. Perbaikan ringan tidak selalu tercatat, sehingga riwayat yang kosong belum membuktikan bahwa perangkat jarang bermasalah.

**Keputusan F-03–F-05, 15 Desember 2026.** Tim mengganti C4 dari ketersediaan komponen cadangan menjadi jumlah komponen bermasalah karena stok aktual belum tercatat. Wawancara menjelaskan alur penggantian komponen. Definisi C4 yang baru dan skalanya merupakan pilihan tim untuk simulasi, masih perlu dikonfirmasi kepada narasumber. C1 dan C5 mengacu pada proses pemeriksaan dan servis, C2 dan C3 pada kebutuhan praktikum. Usulan awal bobot dibantu AI. Pembagian bobot tetap berjumlah **100%**.

| Kode dan kriteria | Bobot | Jenis | 1 | 2 | 3 |
| --- | ---: | --- | --- | --- | --- |
| C1 · Tingkat kerusakan | 30% | Benefit | Gangguan ringan, fungsi utama tetap berjalan | Fungsi utama hanya berjalan sebagian atau tidak stabil | Fungsi utama tidak dapat digunakan |
| C2 · Dampak pada praktikum | 25% | Benefit | Tugas tetap berjalan tanpa penyesuaian | Tugas dapat selesai dengan pindah unit, berbagi perangkat, atau memakai laptop pribadi | Ada tugas yang tidak dapat diselesaikan karena gangguan ini |
| C3 · Frekuensi penggunaan terjadwal | 20% | Benefit | 0–1 hari per minggu | 2–3 hari per minggu | 4–7 hari per minggu |
| C4 · Jumlah komponen bermasalah | 15% | Benefit | 1 komponen | 2 komponen | 3 komponen atau lebih |
| C5 · Kesulitan teknis perbaikan | 10% | Cost | Dapat ditangani dengan prosedur rutin | Perlu pembongkaran atau pengujian khusus yang bisa dilakukan di lab | Memerlukan alat atau keahlian dari luar lab |

**Cara menilai.** C1 mengukur tingkat gangguan fungsi utama. C2 mengukur akibatnya bagi kegiatan belajar setelah memperhitungkan pengganti. Untuk C3, pakai minggu kuliah normal yang sama dan jadwal kebutuhan unit sebelum gangguan. C5 menilai kesulitan pekerjaan teknis.

**Penerapan lapangan, 16 Desember 2026.** Pengguna mengonfirmasi tujuh kejadian di Lab Basis Data dan menyetujui tiga penilaian lengkap. Rekap jadwal praktikum mencatat 13 sesi dalam lima hari. Kelompok mengacu pada hari aktif lab untuk tiap unit, sehingga C3 = 3 pada ketiga penilaian. [Bukti F-02 dan hasil F-04–F-06](verifikasi/VERIFIKASI_F06_F10.md#impor-inventaris-labtrack-f-02) mencatat cakupan dan hasilnya.

**C2.** Menurut keterangan pengguna, peserta diminta memakai laptop pribadi saat komputer lab atau komponennya bermasalah. Beri skor 2 jika perpindahan itu memungkinkan peserta menyelesaikan tugas. Beri skor 3 jika ada tugas yang tetap terhenti karena kebutuhan praktikum tidak dapat dipenuhi.

**C4.** Hitung komponen berbeda yang terbukti bermasalah pada satu komputer, termasuk periferal yang terpasang. Dua gejala pada satu mouse dihitung sekali. Mouse dan keyboard yang keduanya bermasalah dihitung dua. Catat nama komponen pada referensi pemeriksaan. Unit normal tetap di inventaris dan dikeluarkan dari pemeringkatan perbaikan. Jika jumlahnya belum diketahui, biarkan penilaian sebagai draf. Skor stok lama tidak dapat dikonversi menjadi jumlah kerusakan.

**Arah prioritas.** Nilai lebih besar pada C1–C4 menaikkan prioritas, sedangkan nilai lebih besar pada C5 menurunkannya. Tinjau bersama pengelola kasus yang menghentikan praktikum dan risiko C1 serta C4 memberi bobot berlebihan pada gangguan yang sama.

**Dokumentasi UAS.** Sesuai [soal UAS](<../UAS/soal/gambar 2.png>), catat sumber dan tanggal keputusan narasumber, alasan tiap bobot serta ketentuan skala dan jenis kriteria. Bobot berdasarkan NIM hanya berlaku untuk tugas individu. Gunakan [daftar data lapangan](PERSIAPAN_LANJUTAN.md#1-minta-konfirmasi-pak-kosim) dan biarkan nilai yang belum diketahui tetap kosong dalam draf.

### 7.2 Pemrosesan

1. Setiap proses WP memakai alternatif yang lengkap dalam satu versi kriteria dan skala. Satu perangkat muncul satu kali per proses.
2. Simpan bobot asli yang ditentukan narasumber. Normalisasikan nilai bobot dengan membaginya dengan jumlah semua bobot, kemudian gunakan eksponen positif untuk benefit dan negatif untuk cost.
3. Untuk setiap alternatif, vektor **S** adalah hasil kali nilai tiap kriteria yang dipangkatkan dengan bobot bertanda. Vektor **V** adalah nilai S alternatif dibagi total S dari kumpulan yang sama.
4. Urutkan berdasarkan V menurun. Jika skor setara, tampilkan keduanya sebagai seri dengan urutan tampilan yang stabil. Kelompok menyepakati kebijakan seri bila peringkat dipakai untuk menentukan kategori.
5. Nilai yang masuk ke perhitungan harus numerik, positif, dan sesuai skala. Observasi yang secara alami dapat bernilai nol, seperti jumlah gangguan, dipetakan melalui skala yang disepakati sebelum masuk WP.
6. Simpan hasil bersama sumber penilaian dan versi kriteria. Gunakan presisi penuh saat menghitung dan lakukan pembulatan hanya pada tampilan atau ekspor sesuai kebutuhan.

### 7.3 Aturan label

**Aturan uji F-07, 15 Desember 2026.** Gunakan skor S untuk label dan V untuk peringkat. Skor S satu perangkat tetap sama saat perangkat lain ditambahkan selama input dan konfigurasi tetap. Batas ini ditetapkan untuk simulasi dengan bantuan AI atas permintaan kelompok. Validasi lapangan dengan narasumber masih terbuka.

| Prioritas | Skor S | Tindakan yang disarankan |
| --- | --- | --- |
| Rendah | 0 < S < 1,2922 | Masukkan ke jadwal pemeliharaan rutin. |
| Sedang | 1,2922 ≤ S < 1,8637 | Jadwalkan perbaikan dalam waktu dekat dan siapkan pengganti bila perlu. |
| Tinggi | S ≥ 1,8637 | Segera koordinasikan perbaikan, pengadaan atau perangkat pengganti. |

**Dasar batas.** Untuk [konfigurasi kelompok](#71-penetapan-kriteria), rumusnya `S = C1^0,30 × C2^0,25 × C3^0,20 × C4^0,15 × C5^(-0,10)`. Skala 1–3 memberi minimum `3^(-0,10) ≈ 0,895958` dan maksimum `3^0,90 ≈ 2,687875`. Karena WP mengalikan faktor, bagi rentang logaritma S menjadi tiga bagian sama lebar. Tiap bagian memiliki rasio batas atas terhadap batas bawah yang sama sebelum pembulatan. Dua batas internal adalah `Smin × (Smax/Smin)^(k/3)` untuk k = 1 dan 2. Bulatkan **batas** ke empat desimal dan bandingkan dengan **S tanpa pembulatan**. Nilai tepat di batas masuk kategori yang lebih tinggi.

**Acuan dan adaptasi.** Bachriwindi dkk. (2019, A1, §3.2) menjadi acuan WP. Almais dkk. (2023, IEEE Access, Tabel 6) memberi contoh pembagian tiga kelas dan perbandingan dengan penilaian ahli. Batas 0 dan 2 pada artikel itu berlaku untuk PC1. Pembagian rentang logaritma S adalah pilihan proyek. Tinjau ulang aturan saat versi bobot, arah atau skala berubah.

**Isian Admin untuk simulasi.** Di *Hasil WP → Label dan dataset*, nilai 0 adalah batas awal yang disyaratkan formulir. Skor S yang sah selalu positif.

```text
0 = Rendah
1.2922 = Sedang
1.8637 = Tinggi
```

**Uji teknis.** Batas empat desimal mempertahankan label semua 243 kombinasi skala. Dengan C4 baru, Excel dan Rust memberikan label yang sama untuk [60 komputer simulasi](verifikasi/VERIFIKASI_F06_F10.md#simulasi-60-perangkat). Ada 16 prioritas rendah, 24 sedang dan 20 tinggi. Pada `SIM-DB-10`, dampak praktikum maksimum masih menghasilkan kelas Sedang. Tinjau kebutuhan pengganti bersama narasumber dan bandingkan hasil dengan minimal 10 keputusan manual independen pada perangkat nyata.

## 8. Dataset, pelatihan, dan evaluasi

### 8.1 Rencana mendapatkan data nyata

| Urutan | Lokasi dan tindakan | Syarat sebelum dipilih |
| --- | --- | --- |
| 1. Cakupan | Periksa 60 PC dari LabTrack di Basis Data, Network dan Programming. | Cocokkan kode, lokasi, sumber data dan izin penggunaan. |
| 2. Pemeriksaan | Cocokkan catatan teknisi dengan kondisi terbaru, termasuk nama serta jumlah komponen berbeda yang bermasalah. | Setiap penilaian memiliki tanggal, sumber dan lima nilai yang dapat diverifikasi. |
| 3. Kelengkapan | Pisahkan komputer normal dan unit yang belum dapat diperiksa. | Laporkan kekurangan jika jumlah kasus yang layak diperingkat kurang dari 60. Konfirmasikan penanganannya dengan dosen. |

Satu alternatif mewakili satu komputer. Jumlah dalam inventaris lab hanya membantu menyusun rencana. Identitas, kondisi dan sumber pemeriksaan tiap unit tetap perlu dicatat.

Setelah menerima contoh sumber dari teknisi, pilih alur berikut:

- **Catatan berupa spreadsheet.** Tinjau kode perangkat, lokasi, tanggal pemeriksaan, dan kolom yang tersedia. Gunakan impor CSV bila pemetaan ke format aplikasi jelas dan bermanfaat. Hubungkan nilai yang perlu dikonfirmasi ke sumber awal.
- **Catatan berupa formulir, PDF, atau pemeriksaan langsung.** Gunakan formulir aplikasi dan catat referensi sumber serta tanggal pemeriksaan. Minta izin teknisi untuk melengkapi nilai yang belum tercatat melalui observasi.
- **Data masih kurang.** Catat jumlah penilaian lengkap per lab. Tindak lanjuti unit yang belum diperiksa tanpa mengisi skor dari asumsi.

### 8.2 Spesifikasi dataset dan eksperimen

| Bagian | Ketentuan dalam produk dan eksperimen |
| --- | --- |
| Data sumber | Minimal 60 alternatif dari catatan perangkat atau pengamatan langsung yang diizinkan dan mempunyai nilai yang lengkap. Simpan penanda sumber, lokasi, tanggal, serta kode perangkat internal. Catat nilai yang masih perlu dikonfirmasi. |
| Fitur model | Nilai tiap kriteria sesuai urutan versi model. Identitas perangkat, skor S, skor V, peringkat, dan label tidak dipakai sebagai fitur. S dan V digunakan pada tahap pembentukan atau penelusuran label. |
| Pembagian | Jalankan 70:30 dan 80:20. Pada setiap skenario, kedua model memakai daftar latih dan uji yang sama. Gunakan pembagian per kelas bila jumlah anggota kelas mencukupi. Hindari perangkat yang sama muncul pada bagian latih dan uji bila dataset berisi penilaian berulang. |
| Prapemrosesan | Catat urutan fitur, pemetaan kategori, dan prosedur penskalaan jika dipakai. Parameter prapemrosesan dipelajari dari data latih kemudian diterapkan dengan cara yang sama pada data uji dan mode prediksi. |
| Model 1 | Decision Tree, dengan kedalaman maksimum dan aturan penghentian yang dicatat untuk mengendalikan kompleksitas. |
| Model 2 | Jaringan saraf sederhana yang dilatih dengan Backpropagation, dengan konfigurasi arsitektur, epoch, seed, dan prapemrosesan yang dicatat. |
| Hasil uji | Empat hasil eksperimen, masing-masing dilengkapi confusion matrix, akurasi, precision, recall, dan F1 per kelas. Tampilkan jumlah sampel per kelas agar kelas yang kurang terwakili terlihat. |
| Pemilihan model | Gunakan macro-F1 sebagai usulan ukuran utama dan recall kelas tinggi sebagai pertimbangan tambahan. Tetapkan cara memilih model sebelum melihat hasil uji. Catat alasan pemilihan di laporan berdasarkan hasil aktual. |
| Pembanding narasumber | Minta keputusan manual pada minimal 10 alternatif. Gunakan skala kategori yang sama dengan sistem jika sesuai dengan keputusan narasumber. Catat mana yang cocok dan mana yang berbeda beserta alasan yang berhasil dikonfirmasi. |
| Versi model | Paket model menyimpan versi konfigurasi, versi aturan label, urutan fitur, prapemrosesan, pemetaan kelas, dan sumber eksperimen. Web memeriksa kecocokan sebelum memuatnya sebagai model aktif. |

Setiap komponen yang dipersonalisasi memakai `random_state` dari tiga digit terakhir NIM. Digit terakhir genap memakai split **70:30**, sedangkan digit terakhir ganjil memakai **80:20**. Implementasi Rust mencatat angka seed ini dan menyimpan pembagian yang dihasilkan agar dapat direproduksi.

## 9. Kebutuhan nonfungsional

| ID | Bidang | Target awal yang dapat diuji |
| --- | --- | --- |
| NF-01 | Keamanan | Gunakan HTTPS dan simpan kata sandi sebagai hash. Periksa sesi dan peran di setiap fungsi server yang menangani data atau prediksi. Lindungi kredensial deployment dan data kontak narasumber. |
| NF-02 | Kinerja | Pada lingkungan demo setelah aplikasi aktif, sekurangnya 9 dari 10 percobaan untuk perhitungan WP atas 60 alternatif dan 9 dari 10 percobaan prediksi masing-masing selesai dalam 2 detik. Catat perangkat atau layanan saat pengukuran. Target ini merupakan usulan tim. |
| NF-03 | Ketersediaan | Tautan publik, login, dan prediksi setelah login dapat diuji dari perangkat lain sebelum pengumpulan. Tim juga memiliki langkah menjalankan versi lokal dan salinan data yang diizinkan. |
| NF-04 | Kemudahan pakai | Form memberi label kriteria dan petunjuk skala. Penilai dapat memahami isian yang bermasalah dari pesan di dekat kolomnya. Satu pengguna uji dapat menuntaskan alur penilaian dan prediksi dengan petunjuk di layar. |
| NF-05 | Integritas | Penilaian final dan hasil WP lama dapat dilacak ke konfigurasi dan input awal. Jika penyimpanan hasil WP gagal, proses tidak meninggalkan sebagian hasil sebagai laporan yang siap digunakan. |
| NF-06 | Reproduksibilitas | Anggota lain dapat menjalankan proyek dari README dan memperoleh pembagian data yang sama untuk versi input dan seed yang sama. Simpan versi compiler dan dependensi dalam konfigurasi proyek. |

## 10. Rancangan data untuk ERD 3NF

| Entitas | Data utama | Hubungan dan aturan |
| --- | --- | --- |
| `peran` | Kode dan nama peran | Satu peran dapat digunakan banyak akun. |
| `pengguna` | Identitas akun, hash kata sandi, status | Mengacu ke `peran`. Pengguna dapat membuat penilaian atau memulai proses WP. |
| `lokasi` | Kode dan nama ruang, jenis lab atau kelas | Satu lokasi memiliki banyak perangkat. |
| `perangkat` | Kode inventaris, jenis, status | Mengacu ke `lokasi`. Satu perangkat dapat memiliki beberapa penilaian historis. |
| `versi_kriteria` | Versi, status, waktu berlaku | Menaungi satu set konfigurasi. |
| `kriteria` | Kode dan identitas kriteria | Identitas stabil yang dirujuk oleh konfigurasi setiap versi. |
| `konfigurasi_kriteria` | Nama tampil, jenis, bobot, urutan | Mengacu ke satu `versi_kriteria` dan satu `kriteria`. Kombinasi keduanya unik. |
| `skala_penilaian` | ID konfigurasi kriteria, kode pilihan, deskripsi, nilai numerik | Setiap konfigurasi dapat memiliki beberapa pilihan skala. Kunci skala adalah pasangan ID konfigurasi kriteria dan kode pilihan. |
| `penilaian` | Tanggal, status, referensi bukti | Mengacu ke `perangkat`, `pengguna`, dan `versi_kriteria`. |
| `nilai_penilaian` | ID penilaian, ID konfigurasi kriteria, dan kode pilihan | Satu pilihan per pasangan penilaian dan konfigurasi kriteria. Pasangan ID konfigurasi dan kode pilihan mengacu ke skala yang sah. |
| `aturan_label` | Identitas versi aturan, metode, dan parameter kategorisasi | Mengacu ke `versi_kriteria`. Setiap perubahan kebijakan dapat ditelusuri. |
| `proses_wp` | Waktu hitung, identitas pelaksana, status | Mengacu ke `versi_kriteria`. |
| `hasil_wp` | S, V, dan peringkat | Mengacu ke `proses_wp` dan `penilaian`. Kombinasi keduanya unik. |
| `label_hasil_wp` | Kategori untuk satu hasil WP | Mengacu ke `hasil_wp` dan `aturan_label`. Satu kategori per hasil dan versi aturan. |
| `eksperimen_ml` | Versi dataset, split, seed, jenis model, dan referensi hasil uji | Mengacu ke `aturan_label`. Setiap percobaan punya identitas yang dapat dirujuk. |
| `model_klasifikasi` | Identitas model, referensi artefak, dan status publikasi | Mengacu ke `eksperimen_ml`. Versi kriteria dapat ditelusuri melalui aturan label eksperimen. |

Tabel **skala penilaian** menyimpan definisi skala, sedangkan **nilai penilaian** menyimpan pilihan pada suatu pemeriksaan. Periksa bahwa skala yang dipilih berasal dari konfigurasi dan versi yang sama dengan penilaiannya. Nama lokasi dan definisi skala disimpan pada tabel sumber agar perubahan dapat dikelola tanpa menduplikasi data referensi.

## 11. Masukan untuk Diagram Konteks, DFD Level 1, dan use case

**Diagram Konteks.** Pusat diagram adalah SPK Prioritas Perbaikan Perangkat TIK. Admin mengirim data akun dan konfigurasi lalu menerima status pengelolaan. Penilai mengirim data perangkat dan nilai pemeriksaan lalu menerima hasil WP. Pimpinan meminta laporan dan menerima hasil serta ekspor. Ketiga aktor dapat menggunakan mode prediksi setelah login.

| Proses DFD Level 1 | Masukan dan keluaran | Penyimpanan yang terlibat |
| --- | --- | --- |
| 1.0 Kelola akses | Kredensial dan perubahan akun menghasilkan sesi serta status akses | Akun dan peran |
| 2.0 Kelola konfigurasi | Kriteria, bobot, dan skala menghasilkan versi penilaian | Kriteria, versi, dan skala |
| 3.0 Catat penilaian | Data perangkat dan nilai hasil pemeriksaan menghasilkan penilaian final | Inventaris, penilaian, dan nilai |
| 4.0 Hitung prioritas | Pilihan alternatif lengkap menghasilkan S, V, peringkat, serta label jika aturan tersedia | Penilaian, konfigurasi, dan hasil WP |
| 5.0 Sajikan laporan | Permintaan hasil menghasilkan rincian, ekspor, dan evaluasi | Hasil WP dan catatan eksperimen |
| 6.0 Latih dan jalankan model | Dataset berlabel menghasilkan model teruji. Input mode pengguna menghasilkan kategori. | Penilaian berlabel dan artefak model |

**Use case.** Hubungkan setiap aktor dengan aksi pada matriks akses bagian 3. Use case utama adalah `Kelola kriteria dan bobot`, `Nilai perangkat`, `Hitung WP`, `Lihat peringkat`, `Ekspor laporan`, dan `Prediksi prioritas`. Narasumber menjadi aktor di diagram aplikasi hanya bila berinteraksi langsung dengan sistem. Susun diagram final sesuai alur yang disepakati tim.

## 12. Arsitektur dan deployment

| Komponen | Pilihan awal | Tanggung jawab |
| --- | --- | --- |
| Antarmuka | Leptos SSR, Leptos Router, dan CSS | Merender halaman di server, mengaktifkan interaksi di browser, dan menyediakan formulir untuk tiga peran |
| Server | Rust, integrasi Leptos dengan Axum, dan Leptos server functions | Menangani sesi, memeriksa hak akses, memvalidasi input, dan menjalankan operasi aplikasi |
| Data | PostgreSQL dan SQLx. Neon Free untuk deployment. | Migrasi, transaksi, serta kueri kriteria, penilaian, dan hasil |
| Weighted Product | Modul Rust khusus | Memvalidasi fitur numerik, menormalkan bobot, menghitung S dan V, serta mengurutkan alternatif |
| Eksperimen | Program Rust yang berjalan lokal | Membentuk dataset dari penilaian yang terverifikasi, membagi data, melatih, menguji, dan menyimpan artefak |
| Model | SmartCore untuk Decision Tree dan Burn untuk Backpropagation | Menjalankan dua pendekatan klasifikasi dan menghasilkan keluaran untuk perbandingan |
| Mode prediksi | Aplikasi Rust memuat satu artefak model yang telah dipilih | Mengecek versi, memproses input, lalu mengembalikan kategori |
| Deployment | Vercel Hobby dengan Container Runtime | Jalankan `cargo leptos build --release`, lalu kemas binary Axum dan aset Leptos dalam satu container Docker. |
| Repositori | GitHub | Simpan kode dan kontribusi anggota. Hubungkan repositori ke Vercel untuk deployment. |

Target biaya hosting adalah Rp0 selama penggunaan mengikuti ketentuan dan kuota Vercel Hobby serta Neon Free. Container Runtime Vercel masih beta. [Vercel Hobby](https://vercel.com/docs/plans/hobby) · [Vercel Container Runtime](https://vercel.com/docs/functions/runtimes/container) · [Neon Free](https://neon.com/pricing)

Uji deployment sejak versi awal. Preview dinyatakan lulus jika halaman dapat dibuka melalui HTTPS, aset CSS dan WebAssembly termuat, serta `/healthz` mengembalikan HTTP 204 setelah mengakses PostgreSQL di Neon. Uji login dan akses sesuai peran pada alamat publik sebelum pengumpulan.

Simpan konfigurasi lingkungan di variabel lingkungan dan buat contoh konfigurasi tanpa kredensial. Jalankan migrasi database secara terkendali. Pemeriksaan sesi untuk rute antarmuka melengkapi pemeriksaan akses pada fungsi server. Modul perhitungan, akses database, dan pemuatan model berjalan di server. Cantumkan langkah menjalankan proyek dengan `cargo leptos watch`, membangun rilis, melatih model, memasukkan data, dan mencoba akun demo di README. Siapkan akun demo untuk dosen dan berikan kredensial lewat jalur pengumpulan yang sesuai. Gunakan Git untuk menyimpan perubahan dan kontribusi anggota.

## 13. Uji penerimaan dan skenario demo

| Pengujian produk | Hasil yang diharapkan |
| --- | --- |
| Hak akses lintas peran | Pimpinan dapat membuka dan mengekspor hasil. Perubahan kriteria hanya dapat dilakukan melalui akun admin. |
| Link prediksi tanpa sesi | Membuka tautan prediksi saat belum masuk mengarahkan pengguna ke halaman login. Pemanggilan langsung ke fungsi prediksi tanpa sesi ditolak. |
| Penilaian belum lengkap | Penilai dapat menyimpan draf dan mendapat petunjuk pada nilai yang kosong saat finalisasi. |
| Kecocokan WP | Tim membandingkan S, V, dan urutan aplikasi dengan sampel perhitungan tangan yang dikerjakan anggota. Selisih dicatat dan ditelusuri. |
| Evaluasi klasifikasi | Kedua model dievaluasi pada kedua split, dengan hasil per kelas dan jejak input eksperimen. |
| Form mode prediksi | Nilai lengkap dan valid menghasilkan kategori. Input yang tidak sesuai skala menghasilkan pesan yang bisa ditindaklanjuti. |
| Perubahan kriteria | Setelah versi baru dibuat, penilaian lama dan hasil lama tetap dapat dibuka. Prediksi hanya menggunakan pasangan formulir dan model yang versinya cocok. |
| Ekspor | Data yang diekspor cocok dengan proses WP yang dipilih, termasuk informasi versi dan peringkat. |

**Alur latihan demo 10 menit.** Mulai dengan membuka proses WP lama. Admin membuat versi baru dan mengubah bobot atau menambah kriteria beserta skalanya. Penilai mengisi nilai yang diperlukan untuk beberapa perangkat sampel yang tersedia, menjalankan WP ulang, lalu menunjukkan hasil baru dan hasil lama. Tampilkan status model aktif setelah versi berubah. Model untuk versi baru bisa diterbitkan setelah ada data versi tersebut dan evaluasinya tersedia. Sepakati dengan dosen jika demo juga diharapkan mencakup pelatihan ulang saat itu.

Bagian ini adalah kriteria uji produk. Setiap anggota tetap menulis dan menjalankan dua skenario UAT individualnya sendiri sesuai instruksi UAS.

## 14. Urutan pengerjaan dan kelengkapan pengumpulan

| Tahap | Hasil yang perlu tersedia |
| --- | --- |
| 1. Validasi kebutuhan dan data | Izin akses ketiga lab, contoh format data, narasumber nyata, kriteria yang disepakati dan sumber penilaian untuk setiap komputer |
| 2. Bangun alur inti | Migrasi, login dan akses, data perangkat, konfigurasi versi, penilaian, WP, dan ekspor |
| 3. Kerjakan eksperimen | Dataset berlabel, dua model pada kedua split, pembandingan minimal 10 keputusan narasumber, dan satu model aktif untuk mode prediksi |
| 4. Uji dan siapkan pengumpulan | Tautan atau setup lokal, uji 10 menit, laporan, diagram, lampiran, serta akses repositori |

**Pembagian modul untuk empat anggota.** Usulan pembagian adalah akun dan deployment, perangkat dan penilaian, konfigurasi dan WP, serta eksperimen dan prediksi. Masing-masing anggota mencatat kontribusinya dengan akun Git sendiri. Ekspor dan pengujian integrasi dibagi sesuai beban kerja aktual.

- **Aplikasi dan repositori.** Proyek ini menargetkan tautan publik, dengan login untuk semua fitur operasional. Setup lokal dipakai untuk pengembangan dan cadangan demo. Repositori memuat minimal 10 commit yang tersebar selama dua minggu dan kontribusi tercatat atas nama masing-masing anggota. Periksa tanggal commit pertama. Jika waktu yang tersedia sebelum pengumpulan lebih pendek, konfirmasikan penerapan syarat waktunya kepada dosen.
- **Laporan kelompok.** Susun laporan 12–15 halaman yang memuat analisis kebutuhan, Diagram Konteks, DFD Level 1, ERD 3NF, use case, contoh WP manual, perbandingan model dan hasil evaluasi. Kutip artikel acuan dan jelaskan bagian yang diadaptasi dan diubah. Gunakan artikel WP sebagai acuan metode pemeringkatan dan SASSD sebagai acuan alur pemodelan.
- **Bukti lapangan.** Siapkan nama dan kontak narasumber, foto kunjungan, serta surat keterangan atau tanda tangan narasumber. Kelompok melakukan wawancara minimal satu narasumber nyata dan mencatat alasan penetapan kriteria, skala, jenis, dan bobot.
- **Lampiran individu.** Setiap anggota menghitung WP dengan tangan untuk 3 alternatif nyata memakai bobot dari NIM, mencatat split dan seed personal, memiliki satu fitur dengan jejak commit atas nama sendiri, dan menulis serta menjalankan 2 UAT. Perhitungan tangan diberi tanggal dan difoto atau dipindai.
- **Bukti proses.** Kelompok menulis jurnal harian singkat 3–5 baris per hari dan menjawab pertanyaan refleksi berdasarkan pekerjaan yang benar-benar dilakukan. Deklarasikan penggunaan AI sesuai instruksi soal dengan alat, tujuan, dan contoh prompt.
- **Pengumpulan.** Menurut pesan dosen, laporan dan lampiran diserahkan cetak, dan alamat sistem dikirim melalui Google Classroom pada 14–16 Desember 2026.

## 15. Keputusan yang masih terbuka

| Keputusan | Pihak yang menetapkan | Dampak |
| --- | --- | --- |
| Ruang yang dapat diakses, jenis perangkat, dan izin data | Kelompok dan pengelola lab atau sarana | Mengonfirmasi kelayakan lokasi utama atau kebutuhan memakai lokasi cadangan |
| Definisi kriteria, skala, jenis, dan bobot | Narasumber dan kelompok | Menentukan formulir, perhitungan WP, dan fitur model |
| Arti serta aturan kategori | Narasumber dan kelompok | Menentukan label eksperimen, hasil prediksi, dan pembanding manual |
| Format sumber dari teknisi | Narasumber dan penilai | Menentukan apakah entri memakai formulir saja atau perlu impor terstruktur |
| Alamat publik untuk pengumpulan | Kelompok | Ditetapkan setelah deployment Vercel dan uji penerimaan lulus |

## Acuan

- [Project-Sistem Informasi-new.pdf](https://chatgpt.com/library?file_id=libfile_1cbc22dc470c8191bf6ca04dcee0fb68&account_id=personal), soal UAS, pembagian tugas, dan rubrik.
- [Leptos Getting Started](https://book.leptos.dev/getting_started/index.html), [Leptos Server Functions](https://book.leptos.dev/server/25_server_functions.html), dan [Leptos SSR Deployment](https://book.leptos.dev/deployment/ssr.html) untuk stack web Rust. [SQLx untuk database](https://docs.rs/sqlx/latest/sqlx/database/index.html) untuk akses PostgreSQL.
- [SmartCore Decision Tree](https://docs.rs/smartcore/latest/smartcore/tree/decision_tree_classifier/) dan [Burn Training](https://burn.dev/books/burn/basic-workflow/training.html) sebagai rujukan teknis dua implementasi model.
- [Laboratorium Basis Data Teknik Informatika UIN Malang](https://informatika.uin-malang.ac.id/id/category/laboratory-of-database/), [Laboratorium Pengajaran UIN Malang](https://mit.uin-malang.ac.id/laboratorium-pengajaran/), dan [Inventaris Alat Laboratorium FST](https://saintek.uin-malang.ac.id/inventaris-alat-laboratorium/) untuk penelusuran lokasi utama dan cakupan fasilitas.
- [Profil SMK PGRI 3 Malang di BNSP](https://bnsp.go.id/lsp/smk-pgri-3-malang) sebagai rujukan lokasi sekolah cadangan.
