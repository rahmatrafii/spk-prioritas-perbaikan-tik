# UAT Najwa — F-02 sampai F-04

## Lingkungan dan persiapan aktual

- Repo: branch `feat/najwa-perangkat-kriteria-penilaian`.
- PostgreSQL uji: Docker Compose, image `postgres:17-alpine`, layanan `db` sehat di `127.0.0.1:5433`.
- Migrasi berhasil diterapkan: `20261205000000`, `20261210000000`, dan `20261211000000`.
- Akun demo dibuat melalui `cargo run --locked --features ssr --bin spk-lab-tik-server -- buat-akun-demo`. Kata sandi demo tidak disimpan di repo atau dokumen.
- Server HTTP lokal: `http://127.0.0.1:3000`.
- Semua data dan bobot berikut sintetis untuk UAT, bukan keputusan lapangan.

## UAT 1 — F-02 pencarian dan pengarsipan perangkat yang memiliki riwayat

- Aktor: Admin (`demo-admin`).
- Data: `PC-UJI-001`, lokasi `LAB-UJI`; sudah memiliki penilaian final ID `1`.
- Langkah dan hasil aktual:
  1. Permintaan tanpa sesi ke `/lokasi-perangkat` diarahkan ke `/masuk` (HTTP 303).
  2. Admin membuka `/lokasi-perangkat?kode=PC-UJI-001`; perangkat ditemukan (HTTP 200).
  3. Admin mengirim aksi arsip ke `/lokasi-perangkat/perangkat/1/arsip`; server mengarahkan kembali (HTTP 303).
  4. Pencarian kode yang sama tetap menampilkan perangkat dengan status `arsip` (HTTP 200).
  5. Pemeriksaan database mengonfirmasi penilaian final ID `1` tetap tertaut pada `PC-UJI-001` dan nilainya tetap ada.
- Hasil aktual: lulus untuk pencarian, pengarsipan, dan retensi riwayat.

## UAT 2 — F-03 konfigurasi aktif dapat dibaca sesuai peran

- Aktor: Admin (`demo-admin`) dan Penilai (`demo-penilai`).
- Data: versi ID `1`, nomor `9001`, `UJI SINTESIS: Versi Alda`.
- Langkah: masing-masing membuka `/kriteria` dengan sesi aktif.
- Hasil aktual: kedua permintaan berhasil (HTTP 200) dan halaman menampilkan versi sintetis tersebut berstatus `aktif`.

## UAT 3 — F-04 draf ditolak saat belum lengkap, lalu berhasil difinalisasi

- Aktor: Penilai (`demo-penilai`).
- Data: perangkat `PC-UJI-002`, versi aktif ID `1` / nomor `9001`.
- Langkah dan hasil aktual:
  1. Penilai membuka `/penilaian` dan membuat draf dengan referensi `UAT HTTP F04` (HTTP 303 setelah simpan).
  2. Finalisasi sebelum mengisi kriteria ditolak dengan HTTP 422 dan pesan `Finalisasi ditolak: semua kriteria wajib dilengkapi.`
  3. Penilai menyimpan nilai untuk konfigurasi ID `1`, `2`, dan `3`, memakai skala ID `1`, `7`, dan `13` (nilai numerik `1`, `2`, dan `3`). Penyimpanan berhasil (HTTP 303).
  4. Finalisasi berhasil (HTTP 303); halaman daftar menampilkan penilaian ID `3` berstatus `final`.
- Hasil aktual: lulus untuk penolakan draf tidak lengkap, penyimpanan nilai, dan finalisasi.

## Serah terima data sintetis untuk Alda

Database lokal berisi tiga penilaian final pada versi aktif ID `1` / nomor `9001`, dengan dua perangkat berbeda. Penilaian ID `1` dan `2` adalah pasangan contoh pada perangkat berbeda yang disiapkan oleh seed demo; penilaian ID `3` merupakan hasil UAT HTTP di atas.

| ID penilaian | Perangkat (ID) | Status perangkat setelah UAT | Status penilaian | Versi |
| --- | --- | --- | --- | --- |
| `1` | `PC-UJI-001` (`1`) | `arsip` | `final` | ID `1`, nomor `9001`, aktif |
| `2` | `PC-UJI-002` (`2`) | `aktif` | `final` | ID `1`, nomor `9001`, aktif |
| `3` | `PC-UJI-002` (`2`) | `aktif` | `final` | ID `1`, nomor `9001`, aktif |

| Urutan | Kode / nama kriteria | Jenis | Bobot asli | ID `1` nilai | ID `2` nilai | ID `3` nilai |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 1 | `UJI-KERUSAKAN` / Kerusakan uji sintesis | cost | 3 | 1 | 3 | 1 |
| 2 | `UJI-USIA` / Usia uji sintesis | cost | 2 | 2 | 2 | 2 |
| 3 | `UJI-DAMPAK` / Dampak uji sintesis | benefit | 3 | 4 | 5 | 3 |

Nilai di atas adalah `skala_penilaian.nilai_numerik`; semuanya positif dan merujuk pada konfigurasi kriteria versi tersebut. Alda dapat menelusuri pasangan sampel melalui `penilaian.id` (`1`, `2`), lalu `perangkat_id`, `versi_id`, dan baris `nilai_penilaian`; join ke `konfigurasi_kriteria` dan `skala_penilaian` memberikan identitas kriteria, jenis, bobot, label skala, dan nilai numerik. Status arsip perangkat `PC-UJI-001` tidak menghapus riwayat penilaian finalnya.

Untuk membentuk ulang data pada database demo yang telah dimigrasikan, buat akun demo dengan panduan `docs/AKUN_DAN_AKSES.md`, lalu jalankan perintah `buat-akun-demo` di atas. Operasi itu juga menyiapkan lokasi, perangkat, versi aktif sintetis nomor `9001`, dan minimal dua penilaian final contoh. Jangan gunakan seed ini sebagai bobot atau skala produksi.

## Verifikasi kode

- `cargo fmt --all -- --check`: lulus.
- `cargo test --locked --features ssr`: lulus; 1 tes unit lulus, tidak ada tes gagal.
- `cargo clippy --locked --features ssr -- -D warnings`: lulus setelah perbaikan lint.
- `git diff --check`: dijalankan sebelum commit.

## Batas UAT

Belum diuji di sesi ini: penolakan kode inventaris duplikat lewat HTTP, validasi aktivasi versi dengan bobot atau skala tidak sah, perubahan versi setelah versi lama dirujuk, dan uji tampilan browser/keyboard pada lebar 375 px. Konfigurasi, bobot, skala, serta nilai pada dokumen ini seluruhnya data uji sintetis; keputusan produksi tetap menunggu wawancara narasumber.
