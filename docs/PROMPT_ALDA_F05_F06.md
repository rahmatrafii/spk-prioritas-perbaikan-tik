# Prompt Codex untuk Alda · F-05 dan F-06

Salin isi mulai dari bagian **Prompt** ke sesi Codex yang membuka repositori SPK Lab TIK milik Kelompok 7.

## Prompt

Saya Alda, anggota Kelompok 7. Kerjakan F-05 dan F-06 di repositori ini. Admin atau Penilai harus dapat memilih penilaian final, menjalankan Weighted Product, dan menyimpan satu proses perhitungan beserta hasilnya. Ketiga peran harus dapat membuka kembali riwayat dan rincian, mencetak laporan, dan mengunduh CSV yang cocok dengan proses yang dipilih. Implementasikan alur sampai teruji dan siapkan jejak kontribusi di GitHub atas nama saya.

### 1. Mulai dari basis tim dan cek hasil Najwa

1. Baca `AGENTS.md`, `README.md`, `docs/PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md`, `docs/TASKS.md`, `docs/ARCHITECTURE.md`, `docs/DESIGN.md`, dan `docs/AKUN_DAN_AKSES.md`. Fokus pada matriks peran, F-05–F-06, aturan WP PRD bagian 7, skema data, dan skenario perubahan versi.
2. Periksa status Git, branch, migrasi, rute, dan modul yang sudah ada. F-01 milik Arya tersedia dari commit `2de86bd`. Inventaris, versi kriteria, dan penilaian final adalah hasil F-02–F-04 milik Najwa. Pastikan skema atau antarmuka yang dipakai berasal dari basis tim yang sudah disepakati. Tinjau commit atau branch serah terima Najwa jika belum masuk `main`.
3. Kerjakan di branch fitur saya, misalnya `feat/alda-wp-dan-laporan`. Pertahankan perubahan lokal serta kontribusi anggota lain. Jika masukan F-02–F-04 belum tersedia, kerjakan dahulu modul perhitungan Rust dan pengujian mandiri. Pakai contoh sintetis untuk perhitungan. Integrasikan dengan database dan UI ketika kontrak penilaian final tersedia, serta catat hambatan yang masih tersisa.
4. Ikuti skill di `AGENTS.md`. Gunakan `brainstorming` untuk merinci alur, `ponytail` untuk menjaga lingkup, `ui-ux-pro-max` untuk alur UI, dan `modern-web-guidance` sebelum mengubah HTML, CSS, atau perilaku browser. Lanjutkan dari rencana singkat ke implementasi dan verifikasi. Tanyakan hanya keputusan yang tidak dapat dijawab oleh PRD, kode, atau serah terima tim.

### 2. Kontrak masukan dan akses

Konfirmasi cara memperoleh ID dan status penilaian, ID dan kode perangkat, versi kriteria, urutan dan identitas kriteria, jenis benefit/cost, bobot asli, dan nilai numerik yang sah untuk tiap kriteria. Ambil masukan dari penilaian final yang tersimpan melalui rujukan dari permintaan pengguna. Baca ulang status, versi, dan nilai di server sebelum menghitung.

| Operasi | Peran | Izin F-01 |
| --- | --- | --- |
| Memilih alternatif dan menjalankan WP | Admin dan Penilai | `Access::RunWeightedProduct` |
| Membuka riwayat, rincian, dan halaman cetak | Admin, Penilai, dan Pimpinan | `Access::ReadResults` |
| Mengunduh CSV | Admin, Penilai, dan Pimpinan | `Access::ExportResults` |

Gunakan `SessionUser` dan `user.require(...)` pada handler server. Gunakan `SameOrigin` ketika membuat proses WP. Ambil pelaksana proses dari sesi. Ikuti perilaku F-01 untuk halaman terlindungi dan aksi langsung. Periksa akses untuk setiap rute hasil dan ekspor walaupun tombol sudah diatur sesuai peran.

### 3. F-05 — Seleksi alternatif dan perhitungan Weighted Product

- Sediakan cara memilih minimal dua penilaian final lengkap dari **perangkat berbeda** dalam **satu versi kriteria**. Beri konteks yang cukup agar Admin dan Penilai dapat mengenali perangkat, penilaian, dan versi yang dipilih. Beri pesan jelas untuk keadaan kosong atau pilihan tidak sah.
- Validasi ulang pilihan di server. Tolak penilaian yang tidak ditemukan, masih draf, tidak lengkap, memakai versi campuran, atau mengulang perangkat yang sama, termasuk jika dua penilaian final berasal dari perangkat yang sama. Pastikan bobot dan nilai numerik positif serta hingga. Cocokkan identitas setiap nilai dengan kriteria dan skala pada versi tersebut. Laporkan data yang perlu diperbaiki ketika validasi gagal.
- Implementasikan logika WP dalam modul Rust yang dapat diuji tanpa PostgreSQL, Axum, atau browser. Ikuti rumus PRD dan biarkan validasi versi serta akses data operasional berada di alur server.

```text
w_norm[j] = bobot[j] / jumlah_seluruh_bobot
eksponen[j] = w_norm[j] untuk benefit, -w_norm[j] untuk cost
S[i] = hasil_kali(nilai[i,j] ^ eksponen[j]) untuk semua kriteria
V[i] = S[i] / jumlah_seluruh_S
```

- Urutkan hasil menurut V menurun. Jika skor setara, tampilkan sebagai seri dan gunakan urutan tampilan yang stabil, misalnya dengan ID perangkat. Jelaskan keputusan teknis tentang representasi seri atau perbandingan numerik bila PRD belum merincinya. Simpan presisi perhitungan dan bulatkan hanya saat penyajian. Periksa hasil numerik antara dan akhir agar hasil yang tidak sah tidak tersimpan.
- Gunakan contoh sintetis ini untuk cek hitungan manual dan unit test. Ini fixture dua kriteria dengan bobot `1` dan `1`, sehingga bobot normal masing-masing `0,5`. Kriteria pertama benefit dan kriteria kedua cost.

| Alternatif uji | Nilai benefit | Nilai cost | S | V | Peringkat |
| --- | --- | --- | --- | --- | --- |
| A | 8 | 2 | 2 | 2/3 | 1 |
| B | 4 | 4 | 1 | 1/3 | 2 |

### 4. F-05 — Simpan proses dan lindungi riwayat

- Gunakan migrasi SQLx berurutan waktu untuk skema proses dan hasil sesuai kebutuhan. Hubungkan proses dengan waktu hitung, pelaksana, versi konfigurasi, dan pilihan penilaian. Simpan S, V, dan peringkat per alternatif dengan rujukan ke penilaian sumber. Hasil harus dapat menelusuri perangkat, nilai, dan bobot yang dipakai.
- Simpan proses, alternatif, dan hasil dalam satu transaksi. Uji keadaan ketika penyimpanan gagal di tengah dan pastikan riwayat tidak menampilkan proses parsial. Gunakan kendala skema yang relevan sesuai kontrak data di repo, termasuk keunikan hasil penilaian di dalam proses.
- Buka laporan lama dari proses yang tersimpan. Gunakan referensi historis yang dijaga terhadap perubahan atau salinan data seperlunya untuk mempertahankan input dan hasil asli. Pemilihan versi aktif baru dan pengarsipan perangkat tetap memungkinkan hasil lama dibaca. Hindari mengganti hasil lama dengan perhitungan baru.

### 5. F-06 — Riwayat, rincian, cetak, dan CSV

- Buat daftar proses yang dapat dipilih. Tampilkan informasi yang membedakan proses, seperti waktu, versi, dan jumlah alternatif. Pada rincian, utamakan peringkat dan identitas perangkat. Sertakan versi, bobot, nilai tiap kriteria, S, V, dan kategori ketika tersedia.
- Perlakukan kategori sebagai data opsional yang dapat dihubungkan ke hasil WP. Bila aturan atau label F-07 belum tersedia, tampilkan status yang jelas. Penetapan kategori, ambang, pembuatan dataset, dan pelatihan model tetap menjadi tugas Rafi.
- Sediakan tampilan siap cetak untuk proses yang sedang dibuka. Pastikan identitas proses, versi, dan isi tabel terbaca di pratinjau cetak. Simpan aksi navigasi dan ekspor di luar isi cetak jika tidak diperlukan di laporan.
- Sediakan unduhan CSV dari **proses yang dipilih**. Ambil data dari sumber riwayat yang sama dengan halaman rincian dan pertahankan urutan peringkat. Sertakan versi, identitas perangkat, nilai kriteria, S, V, peringkat, dan kategori bila tersedia. Gunakan pengodean dan pengutipan CSV yang benar untuk nama yang mengandung koma, kutip, atau karakter non-ASCII. Pilih format angka yang terdokumentasi agar nilai ekspor dapat dibandingkan dengan layar.
- Ikuti navigasi dan gaya proyek. Pastikan tombol jalan hitung, cetak, dan unduh mudah dikenali oleh peran yang sesuai. Periksa fokus keyboard, keadaan kosong dan gagal, penolakan akses, layar 375 px, desktop, dan hasil pratinjau cetak.

### 6. Serah terima ke Rafi

- Dokumentasikan cara memakai hasil F-05 dari kode atau database. Sertakan rujukan ID proses, ID hasil, versi kriteria, ID penilaian dan perangkat, nilai kriteria yang dipakai, S, V, peringkat, dan waktu proses. Jelaskan bagaimana hubungan historis ini dipertahankan saat kriteria berubah.
- Siapkan satu proses WP tersimpan dari minimal dua penilaian final satu versi. Tulis langkah untuk membuka rincian dan mengunduh CSV, serta tautkan commit atau branch yang memuat implementasi. Gunakan data uji yang boleh dibagikan.
- Jelaskan bagian yang siap dipakai untuk F-07, F-10, dan F-11, serta dependensi yang masih terbuka. Catat jika rute integrasi masih menunggu hasil Najwa dan sebutkan pemeriksaan yang harus diulang setelah terhubung.

### 7. Pemeriksaan penerimaan

| Skenario | Bukti yang diharapkan |
| --- | --- |
| F-05 · Perhitungan | Bobot normal, S, V, dan peringkat cocok dengan contoh hitung manual. Jumlah V mendekati 1 sesuai presisi numerik. Skor setara tampil seri dengan urutan stabil. |
| F-05 · Penolakan | Kurang dari dua perangkat, perangkat berulang, draf, nilai yang tidak sah, dan versi campuran ditolak tanpa menyimpan proses. |
| F-05 · Transaksi | Bila penyimpanan salah satu hasil gagal, proses dan seluruh hasil parsial tidak muncul di riwayat. |
| F-06 · Riwayat | Setelah versi baru aktif, proses lama masih membuka versi, alternatif, dan skor yang tersimpan. |
| F-06 · CSV dan cetak | CSV terbuka dan cocok dengan proses yang dipilih, termasuk versi, jumlah baris, urutan, dan skor. Pratinjau cetak menampilkan isi laporan dengan terbaca. |
| F-01 · Regresi akses | Pimpinan dapat membuka dan mengekspor laporan, serta ditolak ketika mencoba menjalankan WP. Pengunjung tanpa sesi diarahkan ke login untuk halaman terlindungi dan ditolak ketika meminta data atau ekspor langsung. |

Jalankan migrasi dan pengujian integrasi pada database uji khusus. Verifikasi melalui jalur yang akan digunakan pengguna. Dari root repo, jalankan dan catat hasil berikut.

```powershell
cargo fmt --all -- --check
cargo test --locked --features ssr
cargo clippy --locked --features ssr -- -D warnings
cargo clippy --locked --target wasm32-unknown-unknown --no-default-features --features hydrate -- -D warnings
cargo leptos build --release --cargo-locked
git diff --check
```

Jalankan UAT F-01 yang tersedia agar perubahan navigasi dan rute tidak merusak autentikasi. Bantu saya menyiapkan dua UAT individu untuk saya jalankan sendiri. Skenario pertama dapat memakai Penilai yang menjalankan WP dibanding hitungan manual. Skenario kedua dapat memakai Pimpinan yang membuka dan mengekspor proses yang sama serta ditolak saat mencoba menjalankan WP. Catat aktor, input, langkah, hasil yang diharapkan, dan hasil aktual. Bedakan perhitungan mandiri yang lulus dari pengujian integrasi yang belum bisa dijalankan.

### 8. Hasil akhir dan kontribusi GitHub

1. Laporkan hasil F-05 dan F-06, lokasi modul perhitungan, migrasi, rute utama, langkah demo, dan ringkasan hasil uji. Sertakan contoh hitungan manual serta bukti CSV dan rincian cocok.
2. Tinjau diff dan periksa bahwa identitas Git adalah identitas saya. Buat commit yang mencantumkan ID fitur. Laporkan commit dan branch untuk review, lalu push sesuai akses serta alur tim. Simpan data perangkat privat, `.env`, kata sandi, dan hasil ekspor privat di luar Git.
3. Sertakan catatan serah terima untuk Rafi. Catat penggunaan AI untuk UAS, termasuk alat, tujuan, contoh prompt, dan pemeriksaan manusia yang dilakukan. Sebutkan skill yang benar-benar dipakai, keputusan implementasi penting, serta batas pengujian yang masih tersisa.
