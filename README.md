# SPK Prioritas Perbaikan Perangkat TIK

Proyek UAS Sistem Informasi Kelompok 7. Aplikasi membantu teknisi dan pengelola mencatat kondisi perangkat, memeringkat prioritas perbaikan dengan Weighted Product (WP), dan mencoba prediksi kategori saat model yang sesuai sudah aktif. Aplikasi menggunakan Rust, Leptos, Axum, dan PostgreSQL.

[PRD](docs/PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md) · [Checklist pengumpulan](docs/PERSIAPAN_LANJUTAN.md) · [Pembagian tugas](docs/TASKS.md) · [Bahan UAS lokal](UAS/README.md)

## Demo di Vercel

Buka halaman masuk, lalu isi nama pengguna persis seperti di tabel dan masukkan kata sandi yang dibagikan tim di kolom **Kata sandi**. [Masuk ke aplikasi](https://spk-prioritas-perbaikan-tik.vercel.app/masuk)

| Peran | Nama pengguna | Akses utama |
| --- | --- | --- |
| Admin | `demo-admin` | Kelola akun, lokasi, perangkat, kriteria, penilaian, dan proses WP. |
| Penilai | `demo-penilai` | Kelola perangkat, finalisasi penilaian, dan hitung WP. |
| Pimpinan | `demo-pimpinan` | Lihat kriteria dan hasil WP, lalu unduh laporan CSV. |

Pada 16 Desember 2026, ketiga akun berhasil masuk di Vercel dan membuka laporan WP #2 beserta CSV-nya. Inventaris memuat 60 PC, masing-masing 20 di Basis Data, Network, dan Programming. Laporan WP #2 memuat tiga penilaian final dari tujuh kejadian yang tercatat di Lab Basis Data. [Inventaris daring](https://spk-prioritas-perbaikan-tik.vercel.app/lokasi-perangkat) · [Laporan WP #2](https://spk-prioritas-perbaikan-tik.vercel.app/hasil-wp/2)

Saat pengujian, halaman **Prediksi prioritas** di Vercel menampilkan status belum ada model aktif yang cocok. Uji prediksi dengan model telah dilakukan secara lokal pada simulasi 60 perangkat. Validasi langsung F-10 tidak dapat dilakukan pada kunjungan awal karena belum ada komputer rusak yang dapat dinilai. [Hasil simulasi](docs/verifikasi/VERIFIKASI_F06_F10.md#simulasi-60-perangkat) · [Status validasi F-10](docs/verifikasi/VERIFIKASI_F06_F10.md#status-validasi-langsung-f-10)

## Menjalankan di Windows

Siapkan Git, Rustup, Visual Studio Build Tools dengan komponen C++ dan Windows SDK, serta Docker Desktop dengan Docker Compose. Jalankan perintah PowerShell berikut dari akar repositori. Rustup membaca versi Rust, target WebAssembly, Rustfmt, dan Clippy dari `rust-toolchain.toml`.

Pasang alat berikut jika belum tersedia.

```powershell
cargo install cargo-leptos --version 0.3.11 --locked
cargo install sqlx-cli --version 0.9.0 --no-default-features --features rustls,postgres --locked
```

Untuk database lokal baru, buat `.env` dari contoh.

```powershell
if (-not (Test-Path .env)) { Copy-Item .env.example .env }
```

Isi `POSTGRES_PASSWORD` dengan kata sandi acak dan ganti `<kata-sandi>` di `DATABASE_URL` dengan kata sandi yang sama. Enkode karakter khusus pada bagian kata sandi di URL. Samakan port di `DATABASE_URL` dengan `POSTGRES_PORT`.

```powershell
docker compose up -d --wait
cargo sqlx migrate run
```

Buat tiga akun demo dan tetapkan kata sandinya di database lokal. Pada database baru, perintah pembuatan akun juga menyiapkan versi kriteria 9001 dan dua penilaian final sintetis untuk mencoba WP. [Langkah membuat akun demo](docs/AKUN_DAN_AKSES.md#akun-demo)

```powershell
cargo leptos watch
```

Buka `http://127.0.0.1:3000` dan masuk dengan akun demo lokal. Rute `/healthz` mengembalikan HTTP 204 saat aplikasi dapat mengakses PostgreSQL. Gunakan `docker compose stop` untuk menghentikan PostgreSQL sambil menyimpan datanya di volume lokal.

## Mencoba alur UAS

Gunakan akun dan penilaian contoh dari setup lokal untuk latihan berikut.

1. Masuk sebagai Admin atau Penilai. Buka **Hasil WP → Hitung Weighted Product**, pilih versi 9001, lalu hitung WP dari dua penilaian final contoh. [Data dan skor pembanding](docs/kontribusi/SERAH_TERIMA_ALDA_F05_F06.md#demo-lokal)
2. Masuk sebagai Pimpinan. Buka laporan tadi, periksa peringkat serta skor S dan V, lalu unduh CSV.
3. Untuk latihan F-11, gunakan data simulasi dan ikuti skenario mengubah bobot atau menambah kriteria, membuat penilaian baru, menghitung WP ulang, serta membuka hasil lama. [Panduan demo 10 menit](docs/verifikasi/VERIFIKASI_F11.md#panduan-latihan-10-menit)

## Dari laporan WP ke prediksi

Setelah sumber data dan aturan dikonfirmasi, Admin membuka **Hasil WP → rincian proses → Label dan dataset** untuk menetapkan kategori dan menerbitkan dataset privat. Jalankan pelatihan Decision Tree dan Backpropagation dengan pembagian 70:30 serta 80:20. Bandingkan keempat hasil di **Evaluasi model**, catat alasan pemilihan, lalu aktifkan model agar ketiga peran dapat mencoba prediksi. [Panduan pelatihan](experiments/README.md) · [Verifikasi F-06–F-10](docs/verifikasi/VERIFIKASI_F06_F10.md)

## Struktur proyek

| Lokasi | Tanggung jawab |
| --- | --- |
| `src/main.rs` | Menjalankan server Axum dan mendaftarkan rute Leptos SSR. |
| `src/app.rs`, `src/lib.rs`, `style/` | Rute, render halaman, hidrasi browser, dan CSS. |
| `src/server/` | Integrasi SQLx dan kode yang hanya dibangun untuk server. |
| `migrations/` | Migrasi PostgreSQL, dimulai dengan data referensi tiga peran. |
| `scripts/` | Skrip uji akun, inventaris, penilaian, WP, model dan antarmuka. |
| `experiments/` | Ruang kerja terpisah untuk pelatihan SmartCore dan Burn. |
| `docs/` | PRD, [acuan UI/UX](docs/DESIGN.md), [arsitektur](docs/ARCHITECTURE.md), dan [daftar pekerjaan](docs/TASKS.md). |
| `docs/verifikasi/` | Hasil uji integrasi, uji antarmuka, dan panduan demo F-11. |
| `docs/kontribusi/` | Serah terima fitur, catatan UAT anggota, dan contoh penggunaan AI. |
| [`UAS/`](UAS/README.md) | Soal, jurnal, formulir, bukti lapangan dan laporan. Git hanya menyertakan indeks folder ini. |
| `AGENTS.md` | Alur kerja untuk anggota tim dan coding agent. |

Simpan bukti asli di `UAS/`, hasil olahan di `experiments/data/outputs/` dan model lokal di `experiments/artifacts/`. Gunakan `tmp/` untuk berkas kerja sementara, `output/` untuk ekspor lokal, dan `target/` untuk hasil build dan cache Cargo. Git mengabaikan berkas di ketiga folder tersebut.

## Verifikasi dan build rilis

```powershell
cargo fmt --all -- --check
cargo clippy --locked --features ssr -- -D warnings
cargo clippy --locked --target wasm32-unknown-unknown --no-default-features --features hydrate -- -D warnings
cargo leptos build --release --cargo-locked
```

Build Leptos menghasilkan binary `spk-lab-tik-server` dan aset di `target/site/`. Deployment menggunakan Vercel dan PostgreSQL di Neon. Terapkan migrasi SQLx pada database tujuan sebelum deploy. Atur `DATABASE_URL` dan `APP_ORIGIN` pada runtime. `Dockerfile.vercel` menetapkan lokasi aset dalam container dan mengikat server ke `PORT`. [Arsitektur deployment](docs/PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md#12-arsitektur-dan-deployment)

<details>
<summary>Memasang skill Codex untuk pengembangan</summary>

Sumber yang dipakai adalah [Superpowers v7.0.2](https://github.com/obra/superpowers/tree/v7.0.2), [UI UX Pro Max CLI 2.15.0](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill), dan [Ponytail v5.3.3](https://github.com/DietrichGebert/ponytail/tree/v5.3.3). Ketiganya dipasang sebagai skill di `.agents/skills/`. Isi direktori itu dipasang per komputer dan diabaikan Git. Paket Ponytail dipakai melalui skill yang dipanggil saat diperlukan.

Untuk memasang di checkout lain, jalankan perintah berikut dari root proyek setelah Node.js dan Python 3 tersedia.

```powershell
npx.cmd -y ui-ux-pro-max-cli@2.15.0 init --ai codex

$installer = Join-Path $env:USERPROFILE '.codex/skills/.system/skill-installer/scripts/install-skill-from-github.py'
$superpowers = @('brainstorming', 'diagnosing-superpowers', 'dispatching-parallel-agents', 'executing-plans', 'finishing-a-development-branch', 'receiving-code-review', 'requesting-code-review', 'subagent-driven-development', 'systematic-debugging', 'test-driven-development', 'using-git-worktrees', 'using-superpowers', 'verification-before-completion', 'writing-plans', 'writing-skills') | ForEach-Object { "skills/$_" }
python $installer --repo obra/superpowers --ref v7.0.2 --path $superpowers --dest .agents/skills

$ponytail = @('ponytail', 'ponytail-audit', 'ponytail-debt', 'ponytail-gain', 'ponytail-help', 'ponytail-review') | ForEach-Object { "skills/$_" }
python $installer --repo DietrichGebert/ponytail --ref v5.3.3 --path $ponytail --dest .agents/skills
```

Buka sesi Codex baru di proyek ini sesudah instalasi. Panduan proyek menjelaskan pemilihan skill dan pemeriksaan sebelum commit. [Panduan kontribusi](AGENTS.md)

</details>
