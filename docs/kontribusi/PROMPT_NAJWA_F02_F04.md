# Prompt Codex untuk Najwa · F-02 sampai F-04

Salin isi mulai dari bagian **Prompt** ke sesi Codex yang membuka repositori SPK Lab TIK milik Kelompok 7.

## Prompt

Saya Najwa, anggota Kelompok 7. Kerjakan F-02, F-03, dan F-04 di repositori ini sampai saya bisa mendemokan alur berikut. Admin menyiapkan lokasi dan versi kriteria. Admin atau Penilai menambahkan perangkat, membuat draf penilaian, membukanya kembali, lalu memfinalkan isian yang lengkap. Hasil final harus bisa dipakai Alda sebagai input Weighted Product. Implementasikan perubahan di repo, jalankan pemeriksaan, dan serahkan hasil yang bisa saya tinjau di GitHub dengan identitas kontributor saya.

### 1. Baca repo dan gunakan pekerjaan yang sudah ada

1. Baca `AGENTS.md`, `README.md`, `docs/PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md`, `docs/TASKS.md`, `docs/ARCHITECTURE.md`, `docs/DESIGN.md`, dan `docs/AKUN_DAN_AKSES.md`. Fokus pada matriks akses, kriteria penerimaan F-02–F-04, aturan bisnis WP, rancangan data, dan skenario demo perubahan versi.
2. Periksa `git status`, branch aktif, `origin/main`, daftar migrasi, rute Axum, dan halaman yang sudah ada. F-01 dikerjakan Arya dan commit `2de86bd` sudah terintegrasi ke `main`. Gunakan F-01 sebagai fondasi akses dan pertahankan perilakunya.
3. Kerjakan di branch fitur saya, misalnya `feat/najwa-perangkat-kriteria-penilaian`, dari basis tim terbaru yang relevan. Pertahankan pekerjaan anggota lain dan perubahan lokal yang sudah ada. Jika bagian fitur sudah diimplementasikan, lanjutkan dari kode tersebut dan fokus pada kriteria yang masih belum terpenuhi.
4. Ikuti skill yang berlaku di `AGENTS.md`. Gunakan `brainstorming` untuk menentukan alur, `ponytail` untuk membatasi perubahan, `ui-ux-pro-max` untuk alur UI, dan `modern-web-guidance` sebelum mengubah HTML, CSS, atau perilaku browser. Gunakan verifikasi sebelum menyatakan selesai. Buat urutan kerja singkat F-02, F-03, lalu F-04 dan lanjutkan implementasi. Tanyakan hanya keputusan yang memang perlu disepakati tim atau narasumber.

### 2. Gunakan akses F-01 pada setiap jalur operasi

| Operasi | Peran | Izin F-01 |
| --- | --- | --- |
| Kelola lokasi dan konfigurasi kriteria | Admin | `Access::ManageConfiguration` |
| Lihat konfigurasi aktif | Admin, Penilai, dan Pimpinan | `Access::ReadConfiguration` |
| Kelola perangkat | Admin dan Penilai | `Access::ManageDevices` |
| Buat atau ubah draf dan finalisasi penilaian | Admin dan Penilai | `Access::WriteAssessments` |
| Lihat hasil sesuai matriks PRD | Admin, Penilai, dan Pimpinan | Izin baca yang sesuai dengan jenis hasil |

Gunakan `SessionUser` dan `user.require(...)` sebelum handler membaca atau mengubah data. Pakai `SameOrigin` untuk mutasi. Ambil identitas pelaksana dari sesi. Ikuti pola F-01 untuk mengarahkan pengunjung tanpa sesi dari halaman terlindungi ke `/masuk` dan mengembalikan 401 atau 403 pada aksi yang ditolak. Navigasi dasbor boleh disesuaikan agar fitur bisa ditemukan sesuai peran. Periksa juga akses ketika URL dibuka atau permintaan dikirim langsung.

### 3. F-02 — Lokasi dan perangkat

- Sediakan pengelolaan lokasi lab dan ruang kelas untuk Admin. Perangkat harus merujuk ke lokasi yang valid. Ikuti rancangan data PRD untuk identitas lokasi dan perangkat serta gunakan pola skema yang sudah ada jika repositori telah berubah.
- Sediakan daftar inventaris dengan kode, lokasi, dan status yang jelas. Admin dan Penilai dapat menambah dan mengubah perangkat, mencari lewat kode, serta memfilter menurut lokasi. Beri pesan yang jelas saat inventaris kosong atau filter tidak menemukan hasil.
- Jaga kode inventaris unik di database dan tampilkan pesan yang bisa diperbaiki ketika pengguna mengisi kode yang sudah ada. Tetapkan format atau normalisasi kode berdasarkan aturan yang memang terdokumentasi. Jelaskan asumsi jika sumber belum menetapkannya.
- Sediakan aksi arsip untuk perangkat yang mempunyai riwayat. Setelah diarsipkan, riwayat dan rujukan perangkat tetap dapat dibuka melalui alur yang diizinkan. Perlihatkan status arsip dengan teks.

### 4. F-03 — Versi kriteria, skala, jenis, dan bobot

- Sediakan halaman Admin untuk membuat, melihat, mengubah, dan menghapus draf konfigurasi yang belum dirujuk. Setiap versi memuat identitas kriteria, urutan, jenis benefit atau cost, bobot, dan pilihan skala yang menjelaskan arti nilai.
- Simpan bobot asli dan nilai numerik pilihan skala agar dapat dibaca modul WP. Validasi bobot positif dan skala yang valid sebelum aktivasi. Nilai yang akan masuk WP harus positif. Jika observasi lapangan bisa bernilai nol, gunakan pemetaan skala yang disepakati narasumber.
- Simpan perubahan terhadap konfigurasi yang sudah dipakai sebagai versi baru. Pastikan penilaian lama tetap dapat menelusuri konfigurasi, bobot, dan skala yang digunakan saat penilaian dibuat. Lakukan perubahan status versi secara konsisten jika aktivasi menggantikan versi aktif.
- Tampilkan konfigurasi aktif dalam mode baca untuk Penilai dan Pimpinan. Periksa izin perubahan di server, termasuk permintaan langsung dari akun yang bisa melihat konfigurasi.
- Gunakan keputusan wawancara yang sudah dicatat untuk konfigurasi produksi. Untuk tes atau demo lokal, pakai contoh sintetis yang diberi label sebagai data uji. Sampaikan keputusan lapangan yang masih perlu dikonfirmasi tanpa menetapkan bobot, skala, atau kategori secara sepihak.

### 5. F-04 — Draf dan finalisasi penilaian

- Buat alur untuk memilih perangkat dan versi kriteria yang berlaku. Bangun formulir dari kriteria, urutan, dan pilihan skala versi tersebut. Tampilkan kode perangkat, lokasi, versi, serta tanggal atau referensi pemeriksaan yang tersedia sesuai PRD.
- Sediakan **Simpan draf** dan **Finalisasi** sebagai aksi yang jelas. Pengguna dapat membuka kembali draf yang belum lengkap dan melanjutkan pengisian pada versi aslinya. Saat ada galat, pertahankan nilai yang sudah valid dan tampilkan pesan dekat kolom terkait.
- Saat menyimpan atau memfinalkan, validasi hubungan antara penilaian, versi, kriteria, dan pilihan skala di server. Setiap kriteria hanya boleh memiliki satu nilai pada satu penilaian. Finalisasi hanya berhasil jika semua nilai wajib lengkap dan sah. Tolak nilai dari versi lain, kriteria yang berulang, dan upaya mengubah penilaian final melalui jalur ubah draf.
- Jaga perubahan status dan nilai tetap konsisten dalam transaksi yang diperlukan. Bila validasi gagal atau permintaan diulang, penilaian harus tetap berada dalam keadaan yang dapat dipahami pengguna dan tidak menghasilkan finalisasi ganda.

### 6. Implementasi dan serah terima ke Alda

- Gunakan Rust, Leptos, Axum, CSS, dan SQLx sesuai struktur repo. Letakkan akses data operasional pada modul server dengan fitur `ssr`. Tambahkan migrasi SQLx berurutan waktu untuk tabel atau kendala baru, sambil menjaga migrasi yang sudah diterapkan. Gunakan FK, kendala unik, dan transaksi untuk aturan yang perlu dijamin lintas permintaan.
- Utamakan halaman yang menyatu dengan dasbor dan pola visual proyek. Pastikan label, fokus keyboard, status kosong, pesan gagal, dan akses ditolak dapat dipahami. Cek alur pada lebar 375 px dan desktop. Hindari perubahan sistem desain atau dependensi yang tidak diperlukan oleh F-02–F-04.
- Serahkan contoh **minimal dua penilaian final pada perangkat berbeda dengan satu versi kriteria yang sama**. Pakai data uji sintetis atau contoh yang diizinkan untuk dibagikan. Tulis cara menyiapkannya dari basis data uji dan sebutkan commit atau branch tempat Alda bisa mengambil implementasi.
- Dokumentasikan rujukan yang benar-benar tersedia, seperti ID penilaian, ID dan kode perangkat, status final, versi, identitas dan urutan kriteria, jenis benefit/cost, bobot asli, serta nilai numerik yang sudah sesuai skala. Jelaskan cara Alda menelusuri rujukan tersebut dari data yang tersimpan. Kerjakan bagian F-02–F-04 dan serahkan inputnya untuk F-05.

### 7. Pemeriksaan penerimaan

| Skenario | Bukti yang diharapkan |
| --- | --- |
| F-02 · Inventaris | Pencarian kode dan filter lokasi menemukan perangkat yang tepat. Kode duplikat ditolak dan riwayat masih terbuka setelah arsip. |
| F-03 · Versi | Aktivasi konfigurasi sah berhasil. Bobot nol atau negatif dan skala tidak valid ditolak. Versi lama tetap dapat dirujuk setelah versi baru aktif. |
| F-04 · Alur normal | Penilai menyimpan draf sebagian, membukanya kembali, melengkapi nilai, lalu memfinalkan penilaian. |
| F-04 · Validasi | Finalisasi draf belum lengkap dan pilihan dari versi lain ditolak. Nilai valid tetap bisa diperbaiki dan dikirim kembali. |
| F-01 · Regresi akses | Pengunjung tanpa sesi diarahkan ke login dan aksi langsung ditolak. Pimpinan dapat melihat konfigurasi aktif, tetapi tidak dapat mengubah konfigurasi atau memfinalkan penilaian. Penilai tidak dapat mengubah lokasi atau versi kriteria. |
| Integrasi | Dua penilaian final dari versi yang sama beserta konfigurasi yang dirujuk tersedia untuk Alda. Rute login dan logout Arya masih bekerja. |

Gunakan database uji khusus untuk migrasi dan percobaan data. Jalankan pemeriksaan proyek dari root repo dan catat hasil yang benar-benar keluar.

```powershell
cargo fmt --all -- --check
cargo test --locked --features ssr
cargo clippy --locked --features ssr -- -D warnings
cargo clippy --locked --target wasm32-unknown-unknown --no-default-features --features hydrate -- -D warnings
cargo leptos build --release --cargo-locked
git diff --check
```

Jalankan UAT F-01 yang tersedia dan cek alur F-02–F-04 melalui UI atau HTTP. Bantu saya mencatat dua UAT individual yang akan saya jalankan sendiri. Skenario pertama dapat memakai pengarsipan perangkat dengan riwayat. Skenario kedua dapat memakai draf yang ditolak saat finalisasi lalu berhasil setelah dilengkapi. Catat aktor, data uji, langkah, hasil yang diharapkan, dan hasil aktual. Tandai pemeriksaan yang masih menunggu eksekusi.

### 8. Hasil akhir dan kontribusi GitHub

1. Ringkas hasil F-02, F-03, dan F-04 secara terpisah. Sertakan rute atau langkah demo, migrasi, aturan yang divalidasi, dan hasil pengujian.
2. Sertakan serah terima ke Alda, termasuk langkah menghasilkan dua penilaian final dan rujukan data yang diperiksa.
3. Tinjau diff dan periksa bahwa identitas Git adalah identitas saya. Buat commit dengan ID fitur yang jelas. Laporkan commit dan branch yang akan dipakai untuk review. Push ke GitHub sesuai akses dan alur tim. Gunakan database uji dan jauhkan `.env`, kredensial, dan data lapangan privat dari Git.
4. Catat penggunaan AI untuk UAS dengan alat, tujuan, contoh prompt, dan verifikasi yang dilakukan. Sebutkan skill yang benar-benar digunakan, keputusan teknis yang perlu ditinjau, serta pekerjaan yang masih bergantung pada keputusan tim atau narasumber.
