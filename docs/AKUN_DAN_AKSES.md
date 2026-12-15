# Akun dan akses F-01

## Akun demo

Jalankan migrasi SQLx pada database yang dituju. Dari PowerShell, isi tiga kata sandi berbeda, masing-masing minimal 12 karakter. Jalankan pembuatan akun pada database demo yang disiapkan untuk UAS.

```powershell
foreach ($role in 'ADMIN', 'PENILAI', 'PIMPINAN') {
    $secret = Read-Host "Kata sandi demo-$($role.ToLowerInvariant())" -AsSecureString
    $password = [System.Net.NetworkCredential]::new('', $secret).Password
    [Environment]::SetEnvironmentVariable("DEMO_${role}_PASSWORD", $password)
}
Remove-Variable secret, password
cargo run --locked --features ssr --bin spk-lab-tik-server -- buat-akun-demo
```

Perintah ini membuat pengguna `demo-admin`, `demo-penilai`, dan `demo-pimpinan` jika belum ada. Untuk mengganti kata sandi akun yang sudah ada, gunakan menu **Kelola akun** sebagai Admin. Bagikan kredensial demo melalui jalur pengumpulan yang diizinkan.

Pada database demo kosong setelah migrasi, perintah ini juga menyiapkan versi sintetis `9001`, perangkat dan dua penilaian final. Jika sudah ada versi aktif atau nomor `9001` sudah terpakai, perintah melewati pengisian data contoh. Menjalankannya lagi setelah aktivasi F-03 tetap mempertahankan versi pilihan Admin.

URL lokal bawaan adalah `http://127.0.0.1:3000`. Untuk deployment, isi `APP_ORIGIN` dengan origin HTTPS yang dibuka pengguna, seperti `https://spk.example.edu`. Server memeriksa nilai header `Origin` itu pada permintaan yang mengubah data. Cookie sesi kedaluwarsa setelah delapan jam. Logout, perubahan kata sandi, perubahan peran, dan penonaktifan akun mencabut sesi terkait.

## Integrasi modul perangkat, WP, dan prediksi

Untuk handler Axum, gunakan `SessionUser` sebagai extractor dan periksa izin sebelum membaca atau menulis data. Gunakan `SameOrigin` pada handler yang mengubah data. Router utama menyediakan `PgPool` dan `AuthConfig` melalui `Extension`.

```rust
use axum::http::StatusCode;
use spk_lab_tik::server::auth::{Access, AuthError, SameOrigin, SessionUser};

async fn jalankan_wp(user: SessionUser, _origin: SameOrigin) -> Result<StatusCode, AuthError> {
    user.require(Access::RunWeightedProduct)?;
    // Teruskan user.id dan input yang sudah divalidasi ke layanan WP.
    Ok(StatusCode::NO_CONTENT)
}
```

Gunakan `ReadResults` untuk tampilan hasil, `ExportResults` untuk ekspor, `ManageDevices` dan `WriteAssessments` untuk pengelolaan perangkat dan penilaian, `ManageConfiguration` untuk lokasi, kriteria, dan bobot, serta `Predict` untuk prediksi. Jika handler halaman menerima `Result<SessionUser, AuthError>`, arahkan `Unauthenticated` ke `/masuk` dan teruskan respons galat lainnya. Handler aksi mengembalikan HTTP 401 untuk sesi yang tidak sah dan 403 untuk izin yang tidak sesuai.

Fungsi server Leptos dapat memakai extractor yang sama dengan `leptos_axum::extract::<SessionUser>().await` dan memanggil `user.require(...)` sebelum operasi. Gunakan `SameOrigin` juga untuk aksi perubahan. Jika fungsi dipanggil lewat rute khusus, pastikan konteks request Axum tetap diteruskan.

## Uji penerimaan

Jalankan aplikasi dengan `cargo leptos watch` setelah akun demo tersedia. Pada terminal yang menyimpan ketiga variabel kata sandi, jalankan skrip UAT dengan Node.js.

```powershell
node scripts/uat-akun.mjs
'ADMIN','PENILAI','PIMPINAN' | ForEach-Object { Remove-Item -LiteralPath "Env:DEMO_$($_)_PASSWORD" }
```

- **UAT F-01.1.** Admin dapat masuk dan membuka Kelola akun. Setelah keluar, sesi lama mengarah ke halaman masuk.
- **UAT F-01.2.** Pengunjung tanpa sesi diarahkan ke Masuk dari halaman Kelola akun dan mendapat HTTP 401 saat langsung mengirim aksi. Penilai dan Pimpinan bisa membuka dasbor mereka dan mendapat HTTP 403 saat membuka halaman atau mengirim aksi pengelolaan akun.
- **Setelah integrasi WP.** Pada tautan demo HTTPS, cek `/healthz` (HTTP 204), pemuatan aset, login Pimpinan, dan akses ke hasil WP yang tersimpan. Ulangi dari browser lain untuk memeriksa sesi dan akses.

Kedua UAT F-01 lulus pada 10 Desember 2026 di PostgreSQL 17.9 lokal dengan dua migrasi proyek diterapkan dan tiga akun demo dibuat lewat CLI.
Pemeriksaan tambahan mencakup tambah, ubah, dan nonaktifkan akun, penolakan nama pengguna duplikat, penolakan origin yang berbeda, serta pencabutan sesi setelah perubahan akun. Form masuk lolos pemeriksaan fokus keyboard dan tata letak di Chrome pada lebar 375 px.

Penggunaan AI untuk F-01 dicatat pada implementasi, penyiapan skrip uji, dan dokumentasi. Prompt meminta login, logout, sesi, pengelolaan akun Admin, dan penolakan akses lintas peran sesuai PRD.
