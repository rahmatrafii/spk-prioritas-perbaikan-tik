# Verifikasi lokal F-06–F-10

**15 Desember 2026 · Kelompok 7**

Pengujian awal memakai dua database PostgreSQL sementara. Simulasi berikut memakai database lokal terpisah. Semua angka di halaman ini berasal dari data sintetis dan hanya berlaku untuk pengujian teknis.

## Simulasi 81 perangkat

Masuk ke [aplikasi uji lokal](http://127.0.0.1:3081/masuk) dengan [akun demo](AKUN_DAN_AKSES.md). Kata sandi tersimpan di `.env.akun-lokal`. Buka [laporan WP](http://127.0.0.1:3081/hasil-wp/1), [evaluasi](http://127.0.0.1:3081/evaluasi?dataset=1) atau [prediksi](http://127.0.0.1:3081/prediksi). Database `spk_lab_sim81` menyimpan konfigurasi, proses WP, aturan label dan dataset masing-masing dengan ID 1.

### Hasil WP dan dataset

Sumber lokal di `experiments/data/outputs/lanjutan-81-20261215/` adalah `SIMULASI-Prioritas-WP-81.xlsx`. Seluruh 81 kode unik dan 405 nilai C1–C5 di baris 6–86 sudah cocok dengan penilaian final di aplikasi. Ekspor `SIMULASI-Hasil-WP-81.csv` di folder yang sama memuat peringkat, nilai S dan V hingga enam desimal, serta label tiap perangkat.

| Lab | Rendah | Sedang | Tinggi | Total |
| --- | ---: | ---: | ---: | ---: |
| Basis Data | 6 | 6 | 8 | 20 |
| Jaringan | 3 | 10 | 7 | 20 |
| Multimedia | 4 | 12 | 5 | 21 |
| Pemrograman Mobile | 3 | 10 | 7 | 20 |
| **Total** | **16** | **38** | **27** | **81** |

Semua peringkat dan label sesuai perhitungan ulang. Jumlah V sama dengan 1 dalam toleransi 10⁻¹². [Aturan simulasi](PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md#73-aturan-label) memakai S sebelum pembulatan, dengan batas bawah 1,2922 untuk Sedang dan 1,8637 untuk Tinggi. Tiga skenario perlu ditinjau bersama pengelola karena dampak praktikum maksimum masih menghasilkan kelas Sedang, yaitu `SIM-DB-10`, `SIM-MM-13` dan `SIM-MM-17`.

### Perbandingan model

Pelatihan memakai seed 17 untuk uji teknis. Pada setiap pembagian, kedua algoritme memakai perangkat latih dan uji yang sama. Tidak ada perangkat yang masuk kedua kelompok sekaligus.

| ID | Algoritme | Pembagian | Latih | Cocok dengan WP / uji | Akurasi | Macro-F1 | Recall Tinggi |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| 1 | Decision Tree | 70:30 | 57 | 19/24 | 79,17% | 0,7748 | 87,5% |
| 2 | Backpropagation | 70:30 | 57 | 20/24 | 83,33% | 0,7836 | 87,5% |
| 3 | Decision Tree | 80:20 | 65 | 13/16 | 81,25% | 0,8190 | 80% |
| 4 | Backpropagation | 80:20 | 65 | 16/16 | 100% | 1,0000 | 100% |

**Model demo aktif** di server uji adalah [eksperimen 4](http://127.0.0.1:3081/evaluasi/4). Pemilihan mengutamakan macro-F1, lalu recall kelas Tinggi. Model ini cocok dengan 3 kasus Rendah, 8 Sedang dan 5 Tinggi pada pembagian tersebut. Sampel uji kecil dan dipakai untuk memilih model. Angka 100% hanya mengukur kecocokan dengan aturan WP pada 16 skenario ini. **F-10 masih memerlukan 10 keputusan narasumber** untuk membandingkan hasil di lapangan.

Keempat model di `experiments/artifacts/pelatihan-1-1797315931084412000/` berhasil dimuat ulang. Hasil perhitungan ulang atas 80 prediksi dari empat eksperimen cocok dengan matriks dan metrik tersimpan. Formulir prediksi juga mengembalikan 16 label yang sesuai saat diuji bergantian dengan akun Admin, Penilai dan Pimpinan. Akses tanpa sesi diarahkan ke login dan pengiriman tanpa sesi ditolak dengan HTTP 401.

### Membuka kembali simulasi lokal

Jika server uji berhenti, buka PowerShell baru dari root proyek dengan Docker aktif. Perintah berikut memakai hasil build lokal dan database uji yang sudah tersimpan. Pengaturan hanya berlaku di terminal tersebut. Biarkan berkas `.env` tetap seperti semula.

```powershell
docker compose up -d db
if ($LASTEXITCODE -ne 0) { throw 'PostgreSQL gagal dijalankan' }
$url = (Get-Content -LiteralPath .env | Where-Object { $_ -match '^DATABASE_URL=' }) -replace '^DATABASE_URL=', ''
$db = [System.UriBuilder]::new([uri]$url.Trim('"'))
if ($db.Host -ne '127.0.0.1' -or $db.Port -ne 5433 -or $db.Path -ne '/spk_lab_tik') { throw 'Periksa koneksi lokal' }
$db.Path = '/spk_lab_sim81'
$env:DATABASE_URL = $db.Uri.AbsoluteUri
$env:APP_ORIGIN = 'http://127.0.0.1:3081'
$env:LEPTOS_SITE_ADDR = '127.0.0.1:3081'
$env:LEPTOS_SITE_ROOT = 'target/site'
$env:LEPTOS_OUTPUT_NAME = 'spk-lab-tik'
$env:LEPTOS_SITE_PKG_DIR = 'pkg'
$env:LEPTOS_ENV = 'PROD'
$env:LEPTOS_RELOAD_PORT = '3082'
& .\target\debug\spk-lab-tik-server.exe
```

## F-10 dari checklist pemeliharaan

Pada 15 Desember 2026, checklist Lab Basis Data tanggal 20 Mei 2026 memuat 20 respons dengan 18 nomor berbeda setelah penyeragaman penulisan. Dua respons berstatus normal dengan nomor yang sama dihitung sekali dalam daftar calon. Dua respons lain untuk satu nomor berbeda status dan ditahan sampai ada klarifikasi. Sepuluh calon utama mencakup dua catatan kendala periferal dan delapan catatan normal tanpa masalah identitas yang tampak. Status normal belum memiliki nilai C1 yang disepakati. Jika cakupan tidak sesuai, gunakan perangkat pengganti dengan penilaian lengkap.

**Progres lapangan masih 0 dari 10.** Nomor pada checklist tidak membuktikan kecocokan dengan kode simulasi. Tanggal dan kondisi penilaian juga harus sesuai. Tidak ada jawaban narasumber yang dapat disimpulkan dari bobot, skor WP atau warna status.

1. Gunakan [draf pesan](../experiments/data/outputs/f10-kosim-20261215/Pesan-WA-Pak-Kosim.txt) tanpa menunjukkan usulan kategori atau hasil sistem. Simpan jawaban dan izin penggunaan.
2. Dalam [berkas internal](../experiments/data/outputs/f10-kosim-20261215/Pembandingan-F10.xlsx), catat jawaban di **Konfirmasi**. Periksa catatan ganda di **Riwayat**. Cantumkan kode unit terverifikasi, tanggal keputusan dan rujukan bukti. Gunakan kode yang sama pada daftar penilaian lapangan.
3. Setelah proses WP lapangan tersedia, masukkan rujukan proses dan label pada **Hasil**. Lengkapi rujukan eksperimen dan prediksi untuk membandingkan model. Catat keputusan narasumber di menu Evaluasi melalui akun Admin pada dataset yang sama. Berkas Excel tidak mengubah database.

Uji rumus sementara mencakup 10 pasangan, keputusan berbeda, kode ganda, kode simulasi, kasus yang dikecualikan, bukti yang belum lengkap dan perubahan rujukan WP. Nilai uji tidak tersimpan dalam berkas akhir.

## Keputusan yang masih diperlukan

Dokumen *Data Hasil Wawancara & Rancangan Web Sistem Informasi Lab*, halaman 2, masih memerlukan tindak lanjut inventaris dan finalisasi kriteria. Konfirmasikan kepada Pak Kosim atau pengelola yang berwenang hal berikut sebelum penerbitan nyata.

- Izin penggunaan, sumber per perangkat, kode perangkat, lokasi, tanggal pemeriksaan dan rincian kondisi atau perbaikan. Jika catatan perbaikan kurang, konfirmasikan izin observasi langsung. Dokumen inventaris saja belum membuktikan penilaian lengkap.
- Definisi 5–6 kriteria, skala, benefit/cost, bobot, nama kategori dan dasar penentuan batas. Implementasi mendukung batas bawah inklusif pada S sesuai opsi [PRD §7.3](PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md#73-aturan-label). Tidak ada nama kategori atau nilai ambang lapangan bawaan. Jika narasumber memilih metode lain, tinjau kembali implementasi aturan.
- Minimal 60 perangkat berbeda dengan penilaian lengkap pada versi yang sama dan minimal 10 keputusan manual untuk perangkat dalam kumpulan tersebut. Catat alasan selisih yang terkonfirmasi.

## Hasil uji awal di database sementara

| Tahap | Bukti teknis |
| --- | --- |
| F-06 · Laporan | Pada Chrome 375 dan 1280 px setiap angka S dan V utuh. Pada 375 px, panah kanan menggeser tabel 40 px tanpa menggeser halaman. Simulasi cetak menyembunyikan tombol dan mempertahankan skor. Rincian, CSV dan riwayat lolos uji regresi. |
| F-07 · Label dan dataset | Hanya Admin dapat menulis aturan dan menerbitkan dataset. Batas tepat diuji dengan S tanpa pembulatan. Aturan kosong atau tidak berurutan, jumlah perangkat kurang, referensi kosong, izin belum diberikan, serta ID aturan usang ditolak. Satu proses 60 perangkat dengan 5 kriteria menghasilkan satu dataset meski formulir penerbitan dikirim dua kali. Label lama dan salinan dataset tetap terlacak setelah aturan berubah. |
| F-08 · Eksperimen | CLI melatih SmartCore dan Burn. Database menyimpan empat hasil per pelatihan. Kedua algoritme memakai ID yang identik pada setiap split, yaitu 42 latih dan 18 uji untuk 70:30 serta 48 latih dan 12 uji untuk 80:20. Uji Rust mencakup pemuatan ulang model, seed, kelas langka, nilai ekstrem di data uji, duplikasi sumber, matriks dan metrik dengan penyebut nol. |
| F-09 · Prediksi | Keempat eksperimen dicoba melalui ketiga peran. GET tanpa sesi mengarah ke login, POST tanpa sesi memberi 401, aktivasi tanpa izin atau dari origin lain memberi 403. Input hilang, ganda dan skala silang memberi 422. Model lama ditolak dengan 409 setelah pergantian model, aturan maupun versi kriteria. Riwayat tetap terbaca. |
| F-10 · Pembandingan | Admin memasukkan 10 keputusan simulasi, sengaja membuat 1 selisih, lalu menyimpan ulang 1 perangkat. Ringkasan tetap berisi 10 perangkat unik dengan 9 kecocokan WP. Referensi hanya terlihat oleh Admin. Catatan selisih dan penanda latih/uji terlihat pada rincian. Kategori asing, referensi kosong dan perangkat dari luar dataset ditolak. |

Pada 375 dan 1280 px, Chrome menampilkan formulir, laporan dan evaluasi tanpa luapan halaman. Tabel dua kelas muat dalam lebar konten 335 px. Tabel besar tetap dapat digulir. Prediksi dapat dikirim dengan tombol panah, Tab dan Enter, kelima pilihan tetap terlihat, lalu tautan pengisian baru mengosongkannya. Status tanpa model, tanpa eksperimen dan halaman akses ditolak juga diperiksa pada 375 px.

**NF-02.** Pada pengujian akhir setelah pemanasan, 10 dari 10 POST prediksi selesai dalam 12–18 ms untuk satu perangkat dengan lima kriteria menggunakan Decision Tree. Pengukuran memakai waktu HTTP lokal sampai isi respons dibaca pada Intel Core 5 210H, Windows dan PostgreSQL 17.12 di Docker. Waktu render, jaringan publik dan deployment belum diukur.

## Reproduksi uji awal di database sementara

Gunakan database PostgreSQL lokal **khusus uji yang boleh dibuang** bernama `spkml`. Pastikan server, CLI, dan skrip mengarah ke database yang sama. Siapkan Node.js, `psql`, tujuh migrasi, [akun demo](AKUN_DAN_AKSES.md) beserta tiga variabel kata sandi, dan versi demo 9001. Skrip uji mengganti konfigurasi aktif serta memasukkan data buatan. Hindari menjalankannya pada data kerja.

```powershell
cargo fmt --all -- --check
cargo fmt --manifest-path experiments/Cargo.toml -- --check
cargo test --locked --features ssr
cargo test --locked --manifest-path experiments/Cargo.toml
cargo clippy --locked --features ssr --all-targets -- -D warnings
cargo clippy --locked --target wasm32-unknown-unknown --no-default-features --features hydrate -- -D warnings
cargo clippy --locked --manifest-path experiments/Cargo.toml --all-targets -- -D warnings
cargo leptos build --cargo-locked
```

Hasil pemeriksaan mencakup 8 tes aplikasi, 7 tes paket eksperimen, format, ketiga sasaran Clippy dan build pengembangan. Semua lulus. Pada database baru, tujuh migrasi berhasil, `/healthz` memberi 204 dan skrip akun, inventaris, kriteria, penilaian serta WP lulus. Lihat [uji F-01–F-06](VERIFIKASI_F01_F06.md) untuk persiapan masing-masing skrip.

Setelah server pengujian berjalan, jalankan dari terminal kedua menggunakan origin yang sesuai. Seed 17 di sini khusus uji perangkat lunak.

```powershell
$env:ML_TEST_DATABASE_URL = $env:DATABASE_URL
node scripts/uat-ml.mjs $env:APP_ORIGIN
$dataset = Read-Host 'ID dataset dari keluaran F-07 OK'
cargo run --locked --manifest-path experiments/Cargo.toml --bin latih -- $dataset 17
node scripts/uat-model.mjs $env:APP_ORIGIN
```

Berhenti jika suatu langkah gagal. [Skrip F-07](../scripts/uat-ml.mjs) membuat contoh teknis. [Skrip model](../scripts/uat-model.mjs) memeriksa empat hasil pelatihan, prediksi, pembandingan, lalu mengganti aturan untuk menguji model usang. Untuk menguji pergantian versi kriteria, ulangi dari pembuatan contoh baru dan tambahkan `--ganti-versi` pada perintah terakhir. Kedua jalur telah lulus.

## Catatan penggunaan AI

Untuk F-10, OpenAI Codex membantu merapikan nomor dari checklist, menandai konflik, menyusun draf permintaan konfirmasi dan menguji rumus pembandingan. Contoh instruksi pengguna adalah “oke kalo gitu kerjkan nomer 3 itu berdasarkan itu”. Usulan prioritas internal belum disahkan narasumber.

Untuk simulasi 81 perangkat, OpenAI Codex memeriksa Excel, memasukkan skenario melalui aplikasi, menjalankan WP dan pelatihan, memverifikasi hasil serta mencatat pengujian. Tidak ada keputusan narasumber yang dimasukkan ke database simulasi.

OpenAI Codex membantu implementasi, penulisan skrip, pengujian teknis dan dokumentasi lokal. Contoh instruksi pengguna adalah “oke kerjakan semua itu secara bertahap dan teliti”. Pekerjaan ini tidak mencakup pengisian data lapangan, perhitungan tangan, jurnal, refleksi atau dua UAT individu per anggota. Kelompok perlu meninjau dan mendeklarasikan penggunaan AI sesuai soal.

[Panduan menjalankan eksperimen dengan data sah](../experiments/README.md) · [Daftar tugas](TASKS.md)
