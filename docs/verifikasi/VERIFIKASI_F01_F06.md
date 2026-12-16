# Verifikasi integrasi F-01–F-06

**14 Desember 2026 · [main `2c26526`](https://github.com/rahmatrafii/spk-prioritas-perbaikan-tik/commit/2c26526d37a06fd3e340801a0852d6b88f4fd3be) · [Kriteria penerimaan](../PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md#5-kebutuhan-fungsional-dan-kriteria-penerimaan)**

**Pembaruan lokal 15 Desember 2026.** [Uji ulang F-04](#uji-ulang-f-04) membuktikan bahwa WP menerima pilihan terbaru saat finalisasi. Cocokkan penilaian yang difinalkan dengan kode lama terhadap catatan sumber sebelum dipakai. Perbaikan ini tidak mengubah riwayat lama.

| Fitur | Hasil lokal | Bukti |
| --- | --- | --- |
| F-01 · Arya | Lulus pada modul yang tersedia | Tiga peran bisa masuk dan keluar. Halaman tanpa sesi mengarah ke Masuk. Aksi tanpa sesi mendapat 401 dan peran tanpa izin mendapat 403. Tambah akun, penolakan duplikat, perubahan peran, penonaktifan, dan pencabutan sesi lulus. |
| F-02 · Najwa | Lulus setelah perbaikan lokal | Pada commit awal, form Penilai dan aksi ubah belum lengkap. [Uji ulang F-02](#uji-ulang-f-02) mencakup hak akses, pencarian, validasi, pengubahan dan arsip. |
| F-03 · Najwa | Lulus setelah perbaikan lokal | [Uji ulang F-03](#uji-ulang-f-03) mencakup pengelolaan draf, akses tiga peran, validasi saat aktivasi dan keutuhan riwayat. |
| F-04 · Najwa | Lulus setelah perbaikan lokal | [Delapan skenario](#uji-ulang-f-04) mencakup tanggal, pilihan draf, finalisasi, hak akses, validasi versi dan transaksi bersamaan. Hasil WP sesuai pilihan terakhir di Chrome. |
| F-05 · Alda | Lulus untuk input yang sudah diperiksa | Hasil sesuai hitungan pembanding. Uji seri, perangkat ganda, versi campuran, masukan tidak sah dan pembatalan transaksi lulus. |
| F-06 · Alda | Lulus fungsi laporan | Ketiga peran membuka riwayat, rincian, cetak, dan CSV. Isi laporan lama tetap sama setelah pengarsipan dan pergantian versi. Keterbacaan angka pada 375 px perlu diperbaiki. |

## Temuan awal dan cara menguji ulang

### 1. F-04 · Temuan awal pada `2c26526`

1. Masuk sebagai Penilai. Buat draf untuk `PC-UJI-002` pada versi `9001`, pilih nilai `1, 2, 4` dan simpan. Saat halaman dimuat ulang, ketiga kolom menampilkan **Belum dipilih** meski nilai tersimpan.
2. Pilih `5, 2, 4` lalu tekan **Finalisasi** langsung. Penilaian #7 menjadi final dengan nilai lama `1, 2, 4`. Pada uji lain, menyimpan tiga pilihan kosong juga mempertahankan nilai sebelumnya.
3. Hitung bersama penilaian #1 untuk `PC-UJI-001`. Bandingkan dengan percobaan yang menekan **Simpan draf** setelah mengubah nilai, baru menekan **Finalisasi**.

| Proses uji | Nilai tersimpan untuk PC-UJI-002 | V PC-UJI-001 | V PC-UJI-002 | Hasil |
| --- | --- | ---: | ---: | --- |
| #15 · Langsung finalisasi | 1, 2, 4 | 0.500000 | 0.500000 | Seri |
| #16 · Simpan perubahan lalu finalisasi | 5, 2, 4 | 0.646466 | 0.353534 | PC-UJI-001 di atas PC-UJI-002 |

[Form draf](https://github.com/rahmatrafii/spk-prioritas-perbaikan-tik/blob/2c26526d37a06fd3e340801a0852d6b88f4fd3be/src/server/operations.rs#L675-L717) tidak memuat kembali pilihan tersimpan. Tombol finalisasi berada pada form lain. [Penyimpanan](https://github.com/rahmatrafii/spk-prioritas-perbaikan-tik/blob/2c26526d37a06fd3e340801a0852d6b88f4fd3be/src/server/operations.rs#L788-L845) melewati nilai kosong dan [finalisasi](https://github.com/rahmatrafii/spk-prioritas-perbaikan-tik/blob/2c26526d37a06fd3e340801a0852d6b88f4fd3be/src/server/operations.rs#L848-L899) menghitung jumlah isian di database. Muat kembali nilai pilihan, kirim pilihan terkini bersama aksi finalisasi, dan validasi serta simpan dalam satu transaksi. Hubungkan label dengan kolomnya dan tampilkan kesalahan di dekat nilai yang kosong. Saat ini respons 422 mengganti seluruh form dengan satu pesan umum.

**Uji dua permintaan bersamaan.** Pada database uji, penundaan tiga detik saat menulis nilai draf memberi waktu untuk finalisasi. Keduanya mengembalikan 303. Sesudah status final, ID skala berubah dari 31 ke 35. Kunci baris penilaian saat membaca status di kedua transaksi dan periksa kembali status sebelum menulis. Uji ulang harus membuktikan bahwa draf terlambat tidak dapat mengubah nilai final.

**Identitas dan hak ubah.** Daftar penilaian tidak menampilkan tanggal, lokasi, atau referensi, sehingga pemeriksaan berulang untuk perangkat yang sama sulit dibedakan. Admin juga melihat tombol simpan pada draf Penilai, tetapi mendapat 403 saat menyimpan. Tampilkan identitas pemeriksaan dan jadikan draf milik pengguna lain hanya-baca sesuai izin server.

### 2. F-03 · Temuan awal pada `2c26526`

- Di [halaman kriteria](https://github.com/rahmatrafii/spk-prioritas-perbaikan-tik/blob/2c26526d37a06fd3e340801a0852d6b88f4fd3be/src/server/operations.rs#L431-L568), Admin hanya dapat mengisi nama versi dan mengaktifkan draf. Setiap versi baru berisi tiga kriteria tetap berbobot 3, 2, 3. Sediakan rincian, pengubahan dan penghapusan draf yang belum dirujuk, termasuk jenis, urutan, bobot, dan skala. Pertahankan versi lama saat membuat perubahan.
- Penilai dan Pimpinan melihat nama draf, tetapi tidak dapat membaca isi konfigurasi aktif. Tampilkan rincian aktif untuk kedua peran dan batasi daftar draf ke Admin.
- Dalam uji dengan data yang disiapkan langsung di database, [aktivasi](https://github.com/rahmatrafii/spk-prioritas-perbaikan-tik/blob/2c26526d37a06fd3e340801a0852d6b88f4fd3be/src/server/operations.rs#L584-L609) menolak skala dengan satu pilihan (422), tetapi menerima versi tanpa kriteria, bobot `NaN`, dan skala `NaN` (303). Tolak versi kosong dan angka yang tidak positif atau tidak terhingga. Versi aktif sebelumnya harus tetap berlaku setelah penolakan.

### 3. F-02 · Temuan awal pada `2c26526`

- [Form tambah perangkat](https://github.com/rahmatrafii/spk-prioritas-perbaikan-tik/blob/2c26526d37a06fd3e340801a0852d6b88f4fd3be/src/server/operations.rs#L322-L346) hanya terlihat bagi Admin, walaupun [server](https://github.com/rahmatrafii/spk-prioritas-perbaikan-tik/blob/2c26526d37a06fd3e340801a0852d6b88f4fd3be/src/server/operations.rs#L384-L409) menerima penambahan oleh Penilai. Pisahkan izin form perangkat dari izin lokasi. Lengkapi aksi ubah perangkat untuk Admin dan Penilai. Daftar saat ini hanya menyediakan **Arsipkan**.
- Filter lab menghasilkan baris yang benar, tetapi pilihan kembali menampilkan **Semua lokasi**. Pertahankan lokasi terpilih. Nama perangkat yang hanya berisi spasi menghasilkan 500. Validasi setelah membuang spasi, lalu tampilkan pesan yang bisa ditindaklanjuti.
- Setelah perangkat diarsipkan, pengiriman form lama masih membuat draf baru. [Pembuatan draf](https://github.com/rahmatrafii/spk-prioritas-perbaikan-tik/blob/2c26526d37a06fd3e340801a0852d6b88f4fd3be/src/server/operations.rs#L739-L771) perlu memeriksa status perangkat seperti daftar di layar. Pertahankan akses ke riwayat lama.

Ketiga temuan inventaris di atas sudah diperbaiki secara lokal. Di luar F-02, [dasbor](../../src/server/auth/web.rs#L149-L174) menampilkan tautan sesuai peran. Ringkasan perangkat, penilaian, dan proses WP terbaru yang diminta [PRD bagian 6](../PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md#6-halaman-aplikasi) belum tampil.

### 4. F-06 · Angka skor terpotong antarbaris di layar kecil

Di Chrome pada 375 px, digit terakhir `1.414214` jatuh ke baris tersendiri. Pada 1280 px dan media cetak, skor terbaca utuh. Batasi pemenggalan bebas pada [teks laporan](https://github.com/rahmatrafii/spk-prioritas-perbaikan-tik/blob/2c26526d37a06fd3e340801a0852d6b88f4fd3be/style/main.css#L174-L225) agar angka tidak terpisah. Pertahankan gulir horizontal di dalam tabel. Fokus Tab terlihat dan tombol panah dapat menggulir kedua tabel.

**Uji ulang 15 Desember 2026.** Masalah di atas sudah diperbaiki. Pada lebar 375 dan 1280 px, S dan V masing-masing menempati satu baris. Tabel dapat digulir dengan tombol panah pada layar sempit. Format ketiga berkas WP yang disebut dalam hasil awal juga sudah lulus. [Hasil verifikasi terbaru](VERIFIKASI_F06_F10.md).

## Bukti perhitungan dan laporan

Proses **#3** dijalankan oleh Demo Penilai pada 14 Desember 2026 pukul 21.42.56 WIB dengan keyboard di Chrome. Versi ID 1 bernomor 9001 memakai bobot normal 0.375000, 0.250000, dan 0.375000. Urutan nilai mengikuti kerusakan, usia, dan dampak. Semua ID di sini berlaku pada database uji sementara.

| Peringkat | Perangkat | ID perangkat / penilaian / hasil | Nilai | S | V |
| ---: | --- | --- | --- | ---: | ---: |
| 1 | PC-UJI-001 | 1 / 1 / 5 | 1, 2, 4 | 1.414214 | 0.581346 |
| 2 | PC-UJI-002 | 2 / 2 / 6 | 3, 2, 5 | 1.018441 | 0.418654 |

- Angka pada rincian dan dua baris `hasil-wp-3.csv` cocok dengan [hitungan pembanding](../kontribusi/SERAH_TERIMA_ALDA_F05_F06.md#hitungan-manual-dan-pembanding-csv). Pada simulasi media cetak Chrome, judul, versi, peringkat, bobot dan nilai terlihat. Navigasi serta ekspor tersembunyi.
- Skrip WP memeriksa riwayat, nama beraksen dengan koma dan kutip, serta kategori kosong dan terisi. Pimpinan mendapat 403 saat mencoba menghitung. Simulasi kegagalan tulis menghasilkan 500 sesuai harapan tanpa menyisakan data parsial (NF-05).
- **NF-02 untuk WP.** Satu pemanasan diikuti sepuluh percobaan Admin dengan 60 perangkat sintetis dan tiga kriteria pada Intel Core 5 210H, Windows, PostgreSQL lokal di Docker. Waktu HTTP dari pengiriman sampai isi laporan diterima berkisar 91–187 ms. Seluruh percobaan di bawah dua detik. Proses #14 berisi 60 hasil, 180 rujukan nilai yang cocok dengan sumber dan 60 baris data CSV. Pengukuran tidak mencakup rendering browser, prediksi, atau deployment.

## Lingkungan dan batas pengujian

Rust 1.99.0, PostgreSQL 17.12 sementara, Node.js 24.21.0 dan Chrome 158. Empat migrasi SQLx berhasil. `/healthz` memberi 204. Data dan bobot sintetis hanya untuk pengujian.

| Pemeriksaan | Hasil |
| --- | --- |
| `cargo test --locked --features ssr` | 7 lulus, 0 gagal |
| [Clippy SSR dan WebAssembly](../../README.md#verifikasi-dan-build-rilis) dengan `-D warnings` | Keduanya lulus |
| `cargo leptos build --cargo-locked` | Build pengembangan lulus |
| `node scripts/uat-akun.mjs` dan `node scripts/uat-wp.mjs` | Keduanya lulus dengan server dan database uji yang sama |
| `cargo fmt --all -- --check` | Gagal pada `src/server/wp/data.rs`, `src/server/wp/mod.rs` dan `src/weighted_product.rs` |

Codex membantu meninjau kode, menjalankan uji HTTP, PostgreSQL dan Chrome, serta menyusun catatan ini. Contoh permintaan pengguna adalah “cek pengerjaan teman saya yaitu dari f01 sampe f06”. Uji integrasi ini terpisah dari dua UAT individu setiap anggota. Belum ada pengujian rilis publik atau cetak fisik dalam sesi ini.

## Uji ulang F-02

**14 Desember 2026 · Perubahan lokal setelah `2c26526`.** Lima skenario pada [skrip inventaris](../../scripts/uat-inventaris.mjs) gagal sebelum perbaikan dan lulus sesudahnya. Pengujian memakai PostgreSQL 17.12 terpisah dengan lima migrasi proyek dan data sintetis. [Migrasi jenis perangkat](../../migrations/20261214010000_add_jenis_perangkat.sql) mempertahankan empat perangkat yang sudah ada. Jenis boleh kosong karena data lama belum memuatnya.

| Alur | Bukti setelah perbaikan |
| --- | --- |
| Akses | Penilai bisa membuka form perangkat. Hanya Admin yang bisa menambah dan mengubah lokasi. Pimpinan ditolak dengan 403. Aksi tanpa sesi mendapat 401. |
| Pencarian | Pencarian kode mengabaikan kapitalisasi dan memperlakukan garis bawah secara literal. Filter lokasi bertahan setelah pencarian. Hasil kosong memberi petunjuk. |
| Validasi | Kode duplikat setelah normalisasi mendapat 409. Nama berisi spasi, kode tidak valid dan lokasi tidak aktif mendapat 422. Fokus kembali ke kode duplikat dan isian lain tetap tersedia. |
| Perubahan | Admin mengubah lab menjadi ruang kelas. Penilai memindahkan perangkat, lalu Admin mengubah namanya. ID perangkat tetap sama. |
| Arsip | Perangkat berstatus arsip tetap memiliki riwayat. Pengubahan ditolak dengan 409 dan pembuatan draf baru ditolak dengan 422. Pengarsipan perangkat dengan penilaian final tidak mengubah CSV WP yang sudah tersimpan. |

**Uji tambahan.** Saat transaksi pengarsipan ditunda tiga detik, kirim pembuatan draf dari form lama. Pengarsipan selesai dengan 303, draf ditolak dengan 422 dan jumlah penilaian baru tetap nol. Chrome diuji pada 375, 812 dan 1280 px. Tidak ada luapan halaman horizontal. Tab dan Enter dapat digunakan untuk mencari, membuka form dan mengonfirmasi arsip. Uji akun dan WP, 7 tes Rust, kedua target Clippy, build pengembangan Leptos, serta format berkas Rust F-02 lulus. Pemeriksaan format seluruh proyek masih gagal pada tiga berkas WP di atas.

### Menjalankan kembali uji inventaris

Gunakan database PostgreSQL lokal khusus pengujian dengan skema yang sesuai dengan migrasi repositori. Jalankan migrasi, [buat akun demo](../AKUN_DAN_AKSES.md#akun-demo), lalu jalankan server lokal yang memakai database tersebut. Pastikan `psql` tersedia. Di terminal yang berisi `DATABASE_URL` dan tiga kata sandi demo, jalankan perintah berikut. Skrip menambahkan data uji dengan kode unik setiap kali dijalankan.

```powershell
$env:F02_TEST_DATABASE_URL = $env:DATABASE_URL
node scripts/uat-inventaris.mjs http://127.0.0.1:3000
```

Codex membantu mengimplementasikan F-02 dan menjalankan pemeriksaan ini atas permintaan “jika tahap f02 selesai laporkan dulu”. Hasil ini tidak menggantikan UAT individu Najwa.

## Uji ulang F-03

**14 Desember 2026 · Perubahan lokal setelah `2c26526`.** Empat skenario pada [skrip kriteria](../../scripts/uat-kriteria.mjs) gagal sebelum perbaikan dan lulus sesudahnya. Uji memakai PostgreSQL 17.12 terpisah, kelima migrasi proyek dan data sintetis. F-03 menggunakan skema yang sudah ada. Bobot dan skala untuk penggunaan nyata masih menunggu hasil wawancara.

| Alur | Hasil |
| --- | --- |
| Hak akses | Admin dapat membuat draf kosong atau menyalin versi aktif maupun terdahulu. Penilai dan Pimpinan hanya membaca isi versi aktif. Akses ke draf ditolak dengan 403. Ketiga peran melihat pesan saat belum ada versi aktif. |
| Pengubahan | Admin dapat mengganti nama, menambah, mengubah dan menghapus kriteria beserta skalanya, lalu menghapus draf tanpa rujukan. Versi yang pernah aktif dan draf yang sudah dirujuk terkunci. |
| Validasi | Kode atau urutan ganda mendapat 409 dan fokus kembali ke kolom yang sesuai. Bobot nol, jenis tidak sah, kode skala ganda dan skala kurang dari dua pilihan ditolak. Aktivasi memeriksa ulang data tersimpan dan menolak versi kosong, bobot `NaN` serta nilai skala tak terhingga dengan 422. |
| Pergantian versi | Dua permintaan aktivasi pada draf yang sama menghasilkan 303 dan 409. Hanya satu versi aktif. Saat penyimpanan status aktif sengaja digagalkan di database uji, transaksi dibatalkan dan versi sebelumnya tetap aktif. Menjalankan ulang `buat-akun-demo` juga mempertahankan versi pilihan Admin. |
| Riwayat | Di Chrome, Admin menyalin versi 9001, mengubah bobot dari 3 ke 4,5 dan menambahkan kriteria keempat. Form penilaian baru memakai empat kriteria. Penilaian #1 dan #2 tetap merujuk ke versi 9001 dengan tiga nilai masing-masing. Isi CSV WP #5 identik sebelum dan sesudah pergantian versi. |

**Antarmuka.** Chrome diuji pada lebar 375, 812 dan 1280 px tanpa luapan horizontal. Tab dan Enter dapat digunakan untuk membuat draf. Saat bobot ditolak, pilihan skala tetap terisi dan fokus kembali ke bobot. Menambah pilihan mengarahkan fokus ke kode skala baru.

**Regresi.** Uji akun, lima skenario inventaris, WP dan laporan lulus. [Skrip WP](../../scripts/uat-wp.mjs) memeriksa penolakan aktivasi saat draf masih dirujuk oleh penilaian uji versi campuran, lalu menghapus rujukan uji tersebut sebelum aktivasi. Delapan tes Rust, Clippy SSR dan WebAssembly, build pengembangan Leptos dan format modul operasi lulus. Format seluruh proyek masih gagal pada tiga berkas WP yang tercatat di atas.

### Menjalankan kembali uji kriteria

Gunakan database lokal khusus uji dengan [akun demo](../AKUN_DAN_AKSES.md#akun-demo) dan versi sintetis 9001 aktif. Pastikan server lokal memakai database yang sama, `psql` tersedia dan tiga kata sandi demo sudah diatur di terminal. Jalankan sebelum mengganti versi aktif secara manual. Skrip mengubah data uji, mengembalikan versi 9001 menjadi aktif dan menyisakan salinan nonaktif.

```powershell
$env:F03_TEST_DATABASE_URL = $env:DATABASE_URL
node scripts/uat-kriteria.mjs http://127.0.0.1:3000
```

Codex membantu mengimplementasikan dan menguji F-03 atas permintaan “oke lanjutkan f03”. Pemeriksaan integrasi ini terpisah dari UAT individu Najwa.

## Uji ulang F-04

**15 Desember 2026 · Perubahan lokal setelah `2c26526`.** Lima skenario awal gagal pada kode lama. Setelah perbaikan, kedelapan skenario [uji penilaian](../../scripts/uat-penilaian.mjs) lulus pada PostgreSQL 17.12 terpisah dengan lima migrasi proyek dan data sintetis. Tidak ada migrasi baru untuk F-04.

| Alur | Hasil pengujian |
| --- | --- |
| Identitas | Daftar memuat ID, perangkat, lokasi, versi, tanggal dan referensi. Form menerima 29 Februari 2024, menolak 29 Februari 2025 dan memakai tanggal WIB saat tanggal tidak dikirim. Referensi lebih dari 200 karakter ditolak dengan 422. |
| Draf | Pilihan yang disimpan sebagian muncul lagi setelah halaman dimuat ulang. Memilih **Belum dipilih** lalu menyimpan menghapus nilai tersebut. Seluruh pilihan juga bisa dikosongkan. |
| Finalisasi | **Finalisasi** mengirim pilihan yang sedang tampil. Isian belum lengkap tetap ditolak meski isi draf di database lengkap. Nilai sah terlihat kembali di form kesalahan, sedangkan data tersimpan belum berubah. Penilaian final terkunci. |
| Validasi dan akses | Isian ganda, kolom asing, skala kriteria lain dan skala versi berbeda mendapat 422. Pimpinan ditolak. Admin hanya dapat membaca draf Penilai. Admin dan Penilai dapat memfinalkan draf masing-masing. Aksi tanpa sesi mendapat 401 dan asal permintaan berbeda mendapat 403. |
| Transaksi | Simulasi kegagalan saat mengubah status menghasilkan 500 dan mempertahankan draf `1, 2, 4`. Saat finalisasi ditunda dua detik, simpan yang datang sesudahnya menunggu lalu ditolak dengan 409. Hasil akhir tetap `5, 2, 4`. |
| Pergantian versi | Draf #28 pada versi 9001 tetap bisa difinalkan dengan tiga nilai setelah versi 9003 diaktifkan. Form baru #29 pada versi 9003 menolak tiga nilai dan menerima empat. Pembuatan dari form versi lama ditolak. Halaman memberi petunjuk saat belum ada versi atau perangkat aktif. |

**Dari Chrome ke WP.** Penilai memilih `PC-UJI-002`, menyimpan `1, 2, 4`, mengosongkan nilai kedua dan membuka ulang draf. Setelah nilai pertama diganti menjadi 5, finalisasi ditolak karena nilai kedua kosong. Fokus kembali ke kolom kedua. Penilai memilih 2 lalu langsung memfinalkan. Penilaian #27 tersimpan dengan `5, 2, 4`. Pada proses WP #3 di database uji ini, skor V di CSV dan database sesuai hitungan pembanding setelah pembulatan.

| Peringkat | Perangkat | Penilaian | Nilai | V |
| ---: | --- | ---: | --- | ---: |
| 1 | PC-UJI-001 | 1 | 1, 2, 4 | 0.646466 |
| 2 | PC-UJI-002 | 27 | 5, 2, 4 | 0.353534 |

**Pemeriksaan tambahan.** Chrome diuji pada lebar 375, 812 dan 1280 px tanpa luapan horizontal. Tab, tombol panah dan Enter dapat digunakan untuk mengisi, menyimpan dan memfinalkan penilaian. Uji ulang akun, inventaris, kriteria, WP dan laporan lulus. Delapan tes Rust, Clippy SSR dan WebAssembly, build pengembangan Leptos dan format modul operasi lulus. Pemeriksaan format seluruh proyek masih gagal pada tiga berkas WP yang dicatat di atas.

### Menjalankan kembali uji penilaian

Gunakan PostgreSQL lokal khusus pengujian. Jalankan migrasi, buat [akun demo](../AKUN_DAN_AKSES.md#akun-demo) dan gunakan versi aktif 9001 dengan perangkat aktif `PC-UJI-002`. Pastikan server dan terminal memakai database yang sama. Siapkan `psql` dan tiga kata sandi demo. Skrip menambahkan draf dan penilaian final sintetis. Uji transaksi membuat fungsi dan trigger sementara pada tabel penilaian, lalu menghapusnya.

```powershell
$env:F04_TEST_DATABASE_URL = $env:DATABASE_URL
node scripts/uat-penilaian.mjs http://127.0.0.1:3000
```

Codex membantu memperbaiki dan menguji F-04 atas permintaan “oke lanjut kerjakn f04”. Hasil integrasi ini terpisah dari UAT individu Najwa.
