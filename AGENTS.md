# Panduan proyek SPK Lab TIK

Gunakan [PRD UAS Kelompok 7](docs/PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md) sebagai acuan kebutuhan dan kriteria penerimaan. Rujuk ID kebutuhan seperti F-01 ketika membahas perubahan. Catat keputusan wawancara sebelum menetapkan kriteria, nilai, bobot, atau kategori prioritas.

Baca dokumen yang sesuai sebelum mengerjakan fitur. [Acuan UI/UX](docs/DESIGN.md) · [Arsitektur](docs/ARCHITECTURE.md) · [Daftar pekerjaan](docs/TASKS.md)

## Keputusan proyek untuk F-10

Menurut keterangan Pak Kosim yang disampaikan pengguna, tidak ada komputer rusak pada periode pengamatan sehingga **validasi langsung F-10 tidak dapat dilakukan pada periode tersebut**. Gunakan status ini saat merangkum progres. Penilaian prioritas per unit baru relevan jika ada kasus kerusakan yang dapat dinilai. Sepuluh kasus simulasi tersedia untuk demo. [Catatan verifikasi F-10](docs/verifikasi/VERIFIKASI_F06_F10.md#status-validasi-langsung-f-10)

## Skill untuk setiap perubahan kode

- Sebelum mengedit kode, identifikasi skill yang pengguna minta dan skill yang relevan dengan bagian proyek yang akan diubah. Buka `SKILL.md` masing-masing dan jalankan langkah yang berlaku. Mulai dari skill proses, lalu gunakan skill teknis yang sesuai.
- Utamakan skill yang diminta pengguna. Jika pengguna menyerahkan pilihannya, gunakan panduan di bawah sesuai jenis pekerjaan. Jika skill yang diminta gagal dimuat, jelaskan kendalanya.
- Saat menyerahkan hasil perubahan, sebutkan skill yang benar-benar dipakai dan pemeriksaan yang dijalankan.

## Cara mengerjakan satu fitur

1. Pilih satu alur dari PRD. Sebutkan peran pengguna, hasil yang diharapkan, dan cara membuktikannya. Untuk alur baru atau perubahan besar, gunakan `brainstorming` dari Superpowers untuk memperjelas rancangan dan membaginya menjadi langkah kecil. Untuk bug, gunakan `systematic-debugging` untuk mereproduksi masalah dan menemukan penyebabnya sebelum mengubah kode.
2. Untuk desain halaman atau alur, gunakan `ui-ux-pro-max` sebagai referensi. Gunakan `modern-web-guidance` sebelum mengerjakan HTML, CSS, atau JavaScript di browser. Nilai sebagai senior UI/UX designer. Sebutkan apa yang terlihat bekerja, jelaskan dampak masalah bagi pengguna, dan prioritaskan perbaikan konkret. Bedakan temuan dari perkiraan. Saat diminta review saja, berikan review tanpa mengubah desain. Uji alur operasional dengan keyboard, ukuran layar kecil, serta kondisi kosong, gagal, dan akses ditolak saat relevan.
3. Gunakan `ponytail` untuk menjaga perubahan sekecil yang diperlukan. Manfaatkan pola proyek yang sudah ada. Pertahankan validasi, pengecekan peran, transaksi, dan riwayat yang dibutuhkan PRD. Gunakan Rust, Leptos, Axum, CSS, dan SQLx sesuai tanggung jawabnya.
4. Periksa hasil dari jalur yang dipakai pengguna. Jalankan format, lint, build, dan pemeriksaan fitur yang bersangkutan. Sebutkan bukti yang benar-benar diperoleh. Tinjau diff sebelum commit dengan identitas kontributor yang mengerjakan. Catat penggunaan AI dan hasil verifikasi sesuai ketentuan UAS.

## Batas modul

- `src/app.rs` saat ini memuat shell dan rute Leptos. Pisahkan halaman dan komponen ketika fitur membutuhkannya. `style/` menampung CSS aplikasi.
- `src/server/` menampung akses PostgreSQL, sesi, pemeriksaan peran, dan pemuatan model yang dilindungi oleh fitur Cargo `ssr`. Setiap fungsi server yang mengakses data operasional harus memeriksa sesi dan kewenangan. Mode prediksi juga memerlukan login.
- Tempatkan perhitungan Weighted Product di modul Rust yang dapat diuji tanpa database. Simpan versi konfigurasi, input, dan hasil setiap proses.
- `migrations/` berisi migrasi SQLx yang diberi nomor waktu. Tambahkan migrasi berikutnya ketika skema berubah setelah sebuah migrasi diterapkan.
- `experiments/` disiapkan untuk program pelatihan Rust lokal. Simpan dataset privat dan artefak hasil eksperimen di lokasi lokal yang diabaikan Git. Gunakan input yang diizinkan dan catat versi, seed, split, serta sumber label.
