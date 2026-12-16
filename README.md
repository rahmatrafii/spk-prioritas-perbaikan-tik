# SPK Prioritas Perbaikan Perangkat TIK

Proyek UAS Sistem Informasi Kelompok 7 untuk membantu teknisi dan pengelola menentukan prioritas perbaikan perangkat laboratorium dan ruang kelas. [PRD](docs/PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md) memuat kebutuhan, aturan Weighted Product, dan rancangan evaluasi model.

[Bahan UAS dan formulir](UAS/README.md) · [Checklist pengumpulan](docs/PERSIAPAN_LANJUTAN.md) · [Pembagian tugas](docs/TASKS.md) · [Simulasi 60 perangkat](docs/verifikasi/VERIFIKASI_F06_F10.md#simulasi-60-perangkat) · [Panduan demo F-11](docs/verifikasi/VERIFIKASI_F11.md#panduan-latihan-10-menit)

**Inventaris LabTrack.** Neon dan PostgreSQL lokal menyimpan 60 PC dengan kode yang sama, masing-masing 20 di Basis Data, Network, dan Programming. Tujuh kejadian Lab Basis Data dikonfirmasi pada 16 Desember 2026. Tiga penilaian final masuk [hasil WP kelompok](https://spk-prioritas-perbaikan-tik.vercel.app/hasil-wp/2). Lihat [inventaris daring](https://spk-prioritas-perbaikan-tik.vercel.app/lokasi-perangkat), [inventaris lokal](http://127.0.0.1:3081/lokasi-perangkat), atau [verifikasi F-02 dan F-04–F-06](docs/verifikasi/VERIFIKASI_F06_F10.md#impor-inventaris-labtrack-f-02).

## Menjalankan di Windows

Gunakan Git, Rustup, Visual Studio Build Tools dengan komponen C++ dan Windows SDK, serta Docker Desktop dengan Docker Compose. `rust-toolchain.toml` memasang versi Rust, target WebAssembly, Rustfmt, dan Clippy ketika Cargo pertama kali dijalankan di proyek ini.

```powershell
cargo install cargo-leptos --version 0.3.11 --locked
cargo install sqlx-cli --version 0.9.0 --no-default-features --features rustls,postgres --locked
```

Jalankan perintah instalasi hanya untuk alat yang belum tersedia. Untuk setup database baru, salin contoh konfigurasi.

```powershell
Copy-Item .env.example .env
```

Isi `POSTGRES_PASSWORD` dan ganti `<kata-sandi>` di `DATABASE_URL` dengan kata sandi database lokal yang sama. Gunakan kata sandi acak. Jika mengandung karakter khusus URL, enkode karakter itu di `DATABASE_URL`. Jika port PostgreSQL perlu diganti, samakan `POSTGRES_PORT` dan port dalam `DATABASE_URL`.

```powershell
docker compose up -d --wait
cargo sqlx migrate run
cargo leptos watch
```

Buka `http://127.0.0.1:3000`. Rute `/healthz` mengembalikan HTTP 204 jika SQLx dapat menjalankan kueri PostgreSQL. PostgreSQL lokal dapat dihentikan dengan `docker compose stop` dan datanya tetap berada dalam volume lokal.

Ikuti [panduan akun dan akses](docs/AKUN_DAN_AKSES.md) untuk membuat akun demo Admin, Penilai, dan Pimpinan serta menjalankan UAT F-01.

## Dari laporan WP ke prediksi

Jalankan `cargo sqlx migrate run` pada database tujuan sebelum memakai versi ini. Dua migrasi F-07–F-10 menambahkan aturan, dataset, eksperimen, model, dan keputusan pembanding. Migrasi tidak memasukkan ambang kategori maupun model siap pakai.

Admin membuka **Hasil WP → rincian proses → Label dan dataset**. Setelah sumber dan aturan dikonfirmasi, terbitkan dataset privat dan ikuti [panduan pelatihan lokal](experiments/README.md). Bandingkan keempat hasil di **Evaluasi model**, lalu catat alasan untuk mengaktifkan satu model yang cocok. Admin, Penilai, dan Pimpinan dapat membuka **Prediksi prioritas** setelah masuk.

[Verifikasi F-06–F-10](docs/verifikasi/VERIFIKASI_F06_F10.md) membedakan hasil uji teknis dari pekerjaan yang masih memerlukan data lapangan.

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

Build Leptos menghasilkan binary `spk-lab-tik-server` dan aset di `target/site/`. Target deployment adalah Vercel Hobby dengan Neon Free sebagai PostgreSQL. Saat deployment, atur `DATABASE_URL`, `APP_ORIGIN`, `LEPTOS_SITE_ROOT`, dan `LEPTOS_SITE_ADDR` pada lingkungan server, jalankan migrasi secara terpisah, lalu sajikan aplikasi melalui HTTPS. Periksa login dan pembatasan peran pada URL publik sebelum pengumpulan. [Arsitektur dan deployment di PRD](docs/PRD_UAS_Kelompok_7_SPK_Perbaikan_Lab_Rust.md#12-arsitektur-dan-deployment)

## Skill Codex untuk proyek ini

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

Buka sesi Codex baru di proyek ini sesudah instalasi. Gunakan `$brainstorming` saat merancang alur, `$ui-ux-pro-max` untuk pekerjaan UI/UX, dan `$ponytail-review` untuk meninjau perubahan.

Login tiga peran, inventaris, perubahan kriteria, finalisasi penilaian, perhitungan Weighted Product dan ekspor laporan sudah diuji secara lokal. Untuk demo, gunakan [dua penilaian sintetis](docs/kontribusi/SERAH_TERIMA_ALDA_F05_F06.md#demo-lokal) atau buat penilaian baru. [Verifikasi F-04](docs/verifikasi/VERIFIKASI_F01_F06.md#uji-ulang-f-04) mencatat hasil dari formulir sampai skor WP. Periksa kembali penilaian yang difinalkan sebelum perbaikan F-04 terhadap catatan sumber.
