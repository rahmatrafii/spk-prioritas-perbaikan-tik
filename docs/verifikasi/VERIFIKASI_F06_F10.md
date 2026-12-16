# Verifikasi lokal F-06–F-10

**15 Desember 2026 · Kelompok 7**

Pengujian awal memakai dua database PostgreSQL sementara. Simulasi memakai data sintetis pada database lokal terpisah. Impor LabTrack dicatat pada bagian F-02.

## Simulasi 60 perangkat

Buka simulasi di port 3160 dengan [langkah di bawah](#membuka-kembali-simulasi-lokal) dan gunakan [akun demo](../AKUN_DAN_AKSES.md). Kata sandi tersimpan di `.env.akun-lokal`. Database `spk_lab_sim60` menyimpan konfigurasi, proses WP, aturan label dan dataset masing-masing dengan ID 1. Port 3081 memakai database kondisi lab `spk_lab_lapangan60`.

### Hasil WP dan dataset

Sumber lokal di `experiments/data/outputs/lanjutan-60-20261215/` adalah `SIMULASI-Prioritas-WP-60.xlsx`. Baris 6–65 di lembar Uji berisi 60 komputer dengan 300 nilai yang cocok dengan penilaian final. Kode tiap lab memakai nomor 01–20. `SIM-JR` tetap merupakan kode Network (Jaringan). Data Mobile dan SIM-MM-21 hanya ada di arsip 81 unit. Salinan basis data sebelumnya tetap tersimpan terpisah di `spk_lab_sim81`.

**C4 · Jumlah komponen bermasalah.** Nilai C1, C2, C3 dan C5 dipertahankan untuk masing-masing kode terpilih. Jumlah komponen pada C4 dibuat khusus untuk uji teknis, terpisah dari stok lama. Jumlah 1, 2 dan ≥3 dipetakan ke skor 1, 2 dan 3. Distribusi skornya 24, 22 dan 14 komputer. C4 tetap benefit 15%. `SIMULASI-Hasil-WP-60.csv` menyimpan skor C4. Jumlah sebelum pemetaan tersimpan di kolom F lembar Uji dan di referensi tiap penilaian.

| Lab | Rendah | Sedang | Tinggi | Total |
| --- | ---: | ---: | ---: | ---: |
| Basis Data | 6 | 7 | 7 | 20 |
| Network | 5 | 7 | 8 | 20 |
| Multimedia | 5 | 10 | 5 | 20 |
| **Total** | **16** | **24** | **20** | **60** |

Semua peringkat, skor dan label cocok dengan perhitungan ulang. Jumlah V sama dengan 1 dalam toleransi 10⁻¹². [Aturan simulasi](../PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md#73-aturan-label) memakai S sebelum pembulatan, dengan batas 1,2922 dan 1,8637. Kasus `SIM-DB-10` memiliki C2 maksimum tetapi hanya mencapai prioritas sedang. Periksa dampak praktikum saat memvalidasi aturan.

### Perbandingan model

Pelatihan memakai seed 17 untuk uji teknis. Pada setiap pembagian, kedua algoritme memakai perangkat latih dan uji yang sama. Tidak ada perangkat yang masuk kedua kelompok sekaligus.

| ID | Algoritme | Pembagian | Latih | Cocok dengan WP / uji | Akurasi | Macro-F1 | Recall Tinggi |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| 1 | Decision Tree | 70:30 | 42 | 12/18 | 66,67% | 0,6730 | 50% |
| 2 | Backpropagation | 70:30 | 42 | 15/18 | 83,33% | 0,8364 | 66,67% |
| 3 | Decision Tree | 80:20 | 48 | 7/12 | 58,33% | 0,5926 | 50% |
| 4 | Backpropagation | 80:20 | 48 | 10/12 | 83,33% | 0,8381 | 75% |

**Model yang dipilih untuk demo** adalah Backpropagation 80:20 (eksperimen 4). Macro-F1 tertinggi mencapai 0,8381. Model cocok dengan 3 dari 3 label rendah, 4 dari 5 sedang dan 3 dari 4 tinggi. Akurasi 83,33% hanya mengukur kesesuaian pada 12 data uji berlabel WP yang ikut digunakan untuk memilih model. [Status validasi langsung F-10](#status-validasi-langsung-f-10)

Keempat model di `experiments/artifacts/pelatihan-1-1797347676487387300/` berhasil dimuat ulang. Seluruh 60 prediksi uji dari empat eksperimen menghasilkan matriks dan metrik yang sesuai dengan catatan PostgreSQL. Melalui formulir aplikasi, 12 prediksi sama dengan keluaran model terpilih. Di Chrome, ketiga peran berhasil membuka kriteria, laporan WP dan prediksi. Admin dan Penilai memeriksa tiga filter lokasi dengan 20 hasil per lab. Permintaan prediksi tanpa sesi diarahkan ke login atau ditolak dengan HTTP 401 untuk POST.

### Membuka kembali simulasi lokal

Jika server uji berhenti, buka PowerShell baru dari root proyek dengan Docker aktif. Perintah berikut memakai hasil build lokal dan database uji yang sudah tersimpan. Pengaturan hanya berlaku di terminal tersebut. Biarkan berkas `.env` tetap seperti semula.

```powershell
docker compose up -d db
if ($LASTEXITCODE -ne 0) { throw 'PostgreSQL gagal dijalankan' }
$url = (Get-Content -LiteralPath .env | Where-Object { $_ -match '^DATABASE_URL=' }) -replace '^DATABASE_URL=', ''
$db = [System.UriBuilder]::new([uri]$url.Trim('"'))
if ($db.Host -ne '127.0.0.1' -or $db.Port -ne 5433) { throw 'Periksa koneksi lokal' }
$db.Path = '/spk_lab_sim60'
$env:DATABASE_URL = $db.Uri.AbsoluteUri
$env:APP_ORIGIN = 'http://127.0.0.1:3160'
$env:LEPTOS_SITE_ADDR = '127.0.0.1:3160'
$env:LEPTOS_SITE_ROOT = 'target/site'
$env:LEPTOS_OUTPUT_NAME = 'spk-lab-tik'
$env:LEPTOS_SITE_PKG_DIR = 'pkg'
$env:LEPTOS_ENV = 'PROD'
$env:LEPTOS_RELOAD_PORT = '3161'
& .\target\run-simulasi60\sim60.exe
```

## Status validasi langsung F-10

Menurut Pak Kosim, saat kunjungan awal tidak ada komputer rusak yang dapat dinilai. **Validasi langsung F-10 tidak dapat dilakukan pada periode tersebut.** Catatan kunjungan ini mendahului tujuh laporan LabTrack pada 16 Desember 2026.

Tiga penilaian lapangan sudah final untuk F-04–F-06. F-10 masih memerlukan sepuluh keputusan prioritas independen dari narasumber. [Sepuluh kasus simulasi](../../experiments/data/outputs/f10-simulasi-20261215/F10-Keputusan-Sementara-WP-Jadwal-Lab.xlsx) tetap digunakan untuk demonstrasi.

### Impor inventaris LabTrack F-02

Pada 16 Desember 2026, file `LabTrack-Inventaris-60-PC-Lengkap.xlsx` menggantikan 60 kode rencana pada PostgreSQL lokal `spk_lab_lapangan60` dan PostgreSQL Neon yang dipakai aplikasi Vercel. Halaman **Lokasi dan perangkat** menampilkan kode aset, model, jenis, dan lokasi, dengan pencarian kode dan filter lab. Basis Data, Network, dan Programming masing-masing memuat 20 perangkat. Lokasi Multimedia disimpan berstatus nonaktif dan tidak masuk filter lokasi aktif di kedua lingkungan.

Kolom `perangkat.sumber_labtrack` menyimpan data impor termasuk 11 riwayat pemindaian dan tujuh laporan kejadian. Sebanyak 49 unit berasal dari kode TMP dengan spesifikasi acuan dan metadata simulasi untuk ID, nama komputer, serta waktu server. Pada dua riwayat dengan tahun janggal, catatan inventaris menampilkan waktu penerimaan server. Waktu pemindaian asli tetap tersimpan.

Kode internal 49 unit disamakan antara Neon dan lokal. Data impor menyimpan kode asal agar setiap catatan tetap dapat dicocokkan dengan Excel. Pengguna mengonfirmasi tujuh kejadian beserta pasangan perangkatnya pada 16 Desember 2026. Koreksi diterapkan pada sel B5 lembar Kendala PC dan penanda masing-masing kejadian di kedua database. Sidik berkas ekspor awal dan revisi disimpan terpisah.

OpenAI Codex membantu impor dan pembaruan sesuai konfirmasi pengguna. Sebelum memperbarui catatan, salinan privat disimpan di folder target yang diabaikan Git. Pemeriksaan ulang menemukan 60 kode unik, 20 unit per lab, 11 riwayat pemindaian dan tujuh kejadian. Admin dan Penilai dapat membaca ketujuh kejadian di aplikasi Vercel.

### Penilaian lapangan F-04–F-06, 16 Desember 2026

Lab Basis Data mencatat dua PC berlayar hitam saat dinyalakan, satu gangguan keyboard, satu gangguan mouse, satu gangguan port, dan dua unit dalam pemeliharaan. Pengguna mengonfirmasi nilai untuk tiga PC dan menyetujui finalisasi. Kode perangkat dan catatan per unit terdapat di lampiran privat L3.2. Empat kejadian lain belum mendapat penilaian lengkap.

Rekap jadwal praktikum pada lembar Keputusan Sementara, B31:J36, mencatat 3, 3, 4, 1, dan 2 sesi dari Senin hingga Jumat. Kelompok memakai lima hari aktif untuk tiap unit sehingga C3 = 3. Ketiga kasus memakai laptop pengganti sampai tugas selesai (C2 = 2) dan masing-masing melibatkan satu komponen (C4 = 1).

| Kondisi | C1–C5 | S | V | Peringkat |
| --- | --- | ---: | ---: | ---: |
| Layar hitam, pemeriksaan khusus di lab | 3, 2, 3, 1, 2 | 1,921831 | 0,345061 | 1 |
| Keyboard, penggantian rutin | 2, 2, 3, 1, 1 | 1,823857 | 0,327470 | 2 seri |
| Mouse, penggantian rutin | 2, 2, 3, 1, 1 | 1,823857 | 0,327470 | 2 seri |

[Proses WP nomor 2](https://spk-prioritas-perbaikan-tik.vercel.app/hasil-wp/2) menggunakan bobot kelompok 30, 25, 20, 15, dan 10. Hasil Neon, lokal, dan CSV cocok. Akun Pimpinan berhasil membuka peringkat. Kategori belum ditetapkan untuk ketiga unit. Pelatihan dan ambang kelas simulasi tetap terpisah.

Perhitungan individu memakai nilai yang sama dan bobot NIM masing-masing. Untuk keempat anggota, gangguan keyboard dan mouse seri di urutan pertama, sedangkan layar hitam di urutan ketiga. OpenAI Codex membantu menghitung dan mencocokkan nilai dengan modul Rust F-05. Bukti hitung tangan asli tetap disertakan oleh anggota.

### Arsip F-10 dari checklist pemeliharaan

Pada 15 Desember 2026, checklist Lab Basis Data tanggal 20 Mei 2026 memuat 20 respons dengan 18 nomor berbeda setelah penyeragaman penulisan. Dua respons berstatus normal dengan nomor yang sama dihitung sekali dalam daftar calon. Dua respons lain untuk satu nomor berbeda status dan ditahan sampai ada klarifikasi. Sepuluh calon utama mencakup dua catatan kendala periferal dan delapan catatan normal tanpa masalah identitas yang tampak. Status normal belum memiliki nilai C1 yang disepakati. Jika cakupan tidak sesuai, gunakan perangkat pengganti dengan penilaian lengkap.

Lembar [pembandingan internal](../../experiments/data/outputs/f10-kosim-20261215/Pembandingan-F10.xlsx) dan [draf pesan](../../experiments/data/outputs/f10-kosim-20261215/Pesan-WA-Pak-Kosim.txt) tersimpan sebagai arsip persiapan. Lembar **Riwayat** berisi catatan checklist, **Konfirmasi** berisi calon unit, dan **Hasil** disediakan untuk pembandingan.

Uji rumus sementara mencakup 10 pasangan, keputusan berbeda, kode ganda, kode simulasi, kasus yang dikecualikan, bukti yang belum lengkap dan perubahan rujukan WP. Nilai uji tidak tersimpan dalam berkas akhir.

## Keputusan yang masih diperlukan

Dokumen *Data Hasil Wawancara & Rancangan Web Sistem Informasi Lab*, halaman 2, masih memerlukan tindak lanjut inventaris dan finalisasi kriteria. Konfirmasikan kepada Pak Kosim atau pengelola yang berwenang hal berikut sebelum penerbitan nyata.

- Izin penggunaan, sumber per perangkat, kode perangkat, lokasi, tanggal pemeriksaan dan rincian kondisi atau perbaikan. Jika catatan perbaikan kurang, konfirmasikan izin observasi langsung. Dokumen inventaris saja belum membuktikan penilaian lengkap.
- Definisi 5–6 kriteria, skala, benefit/cost, bobot, nama kategori dan dasar penentuan batas. Implementasi mendukung batas bawah inklusif pada S sesuai opsi [PRD §7.3](../PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md#73-aturan-label). Tidak ada nama kategori atau nilai ambang lapangan bawaan. Jika narasumber memilih metode lain, tinjau kembali implementasi aturan.
- Untuk penerbitan dataset lapangan, pastikan minimal 60 perangkat berbeda memiliki penilaian lengkap pada versi yang sama.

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

Gunakan database PostgreSQL lokal **khusus uji yang boleh dibuang** bernama `spkml`. Pastikan server, CLI, dan skrip mengarah ke database yang sama. Siapkan Node.js, `psql`, tujuh migrasi, [akun demo](../AKUN_DAN_AKSES.md) beserta tiga variabel kata sandi, dan versi demo 9001. Skrip uji mengganti konfigurasi aktif serta memasukkan data buatan. Hindari menjalankannya pada data kerja.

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

Berhenti jika suatu langkah gagal. [Skrip F-07](../../scripts/uat-ml.mjs) membuat contoh teknis. [Skrip model](../../scripts/uat-model.mjs) memeriksa empat hasil pelatihan, prediksi, pembandingan, lalu mengganti aturan untuk menguji model usang. Untuk menguji pergantian versi kriteria, ulangi dari pembuatan contoh baru dan tambahkan `--ganti-versi` pada perintah terakhir. Kedua jalur telah lulus.

## Catatan penggunaan AI

Untuk F-10, OpenAI Codex membantu merapikan nomor dari checklist, menandai konflik, menyusun draf permintaan konfirmasi dan menguji rumus pembandingan. Contoh instruksi pengguna adalah “oke kalo gitu kerjkan nomer 3 itu berdasarkan itu”. Usulan prioritas internal belum disahkan narasumber.

Untuk simulasi 60 perangkat, OpenAI Codex membantu menyusun skenario uji C4, menyesuaikan formulir Excel, mengisi database simulasi, menjalankan WP dan pelatihan, menguji aplikasi serta mendokumentasikan hasil. Dasar perubahan adalah permintaan pengguna untuk memakai C4 baru dan 20 komputer per lab di Network, Multimedia dan Basis Data. Tidak ada data lapangan atau keputusan narasumber yang dibuat untuk simulasi ini.

OpenAI Codex membantu implementasi, penulisan skrip, pengujian teknis dan dokumentasi lokal. Contoh instruksi pengguna adalah “oke kerjakan semua itu secara bertahap dan teliti”. Pekerjaan ini tidak mencakup pengisian data lapangan, perhitungan tangan, jurnal, refleksi atau dua UAT individu per anggota. Kelompok perlu meninjau dan mendeklarasikan penggunaan AI sesuai soal.

[Panduan menjalankan eksperimen dengan data sah](../../experiments/README.md) · [Daftar tugas](../TASKS.md)
