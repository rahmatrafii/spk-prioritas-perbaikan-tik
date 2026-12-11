# UAT Najwa — F-02 sampai F-04

## UAT 1 — Pengarsipan perangkat yang memiliki riwayat

- Aktor: Admin atau Penilai
- Data: jalankan `buat-akun-demo`, lalu gunakan perangkat `PC-UJI-001`
- Langkah:
  1. Masuk dan buka **Lokasi dan perangkat**.
  2. Cari kode `PC-UJI-001`.
  3. Arsipkan perangkat.
  4. Cari kembali kode tersebut.
- Hasil yang diharapkan: status perangkat berubah menjadi `arsip`, perangkat tetap ditemukan, dan penilaian yang pernah merujuknya tetap dapat ditelusuri.
- Hasil aktual: menunggu eksekusi browser/database lokal.

## UAT 2 — Draf ditolak saat finalisasi lalu berhasil dilengkapi

- Aktor: Penilai
- Data: perangkat aktif dan versi aktif sintetis
- Langkah:
  1. Masuk sebagai Penilai dan buka **Penilaian**.
  2. Buat draf untuk satu perangkat.
  3. Finalisasi tanpa mengisi semua kriteria.
  4. Lengkapi nilai pada kolom kriteria, simpan draf, lalu finalisasi kembali.
- Hasil yang diharapkan: finalisasi pertama menolak dengan pesan semua kriteria wajib dilengkapi; finalisasi kedua berhasil dan status menjadi `final`.
- Hasil aktual: menunggu eksekusi browser/database lokal.

## Catatan data Uji

Data `LAB-UJI`, `KELAS-UJI`, `PC-UJI-001`, `PC-UJI-002`, dan versi `UJI SINTESIS: Versi Alda` adalah data sintetis. Bobot, skala, dan nilai tersebut bukan keputusan lapangan. Keputusan kriteria, skala, bobot, dan kategori produksi masih menunggu wawancara narasumber.
