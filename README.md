# starsaaStudio

Aplikasi pemesanan studio foto dengan backend Rust (Axum), MySQL, dan frontend Tailwind/Vite. Pengguna dapat mendaftar, masuk, melihat paket dan jadwal, serta melakukan booking. Admin dapat mengelola paket, foto paket, sesi, dan status booking dari dashboard.

## Menjalankan proyek

Siapkan Rust stable, Node.js yang didukung Vite 7 (20.19+ atau 22.12+), dan MySQL. Untuk instalasi baru, buat database kosong bernama `starsaastudio` atau sesuaikan nama database di `.env`. Jalankan perintah berikut dari folder proyek.

```powershell
Copy-Item .env.example .env
node -e "console.log(require('node:crypto').randomBytes(32).toString('hex'))"
```

Simpan hasil perintah Node di `JWT_SECRET` dan isi pengaturan MySQL di `.env`. Setelah itu, jalankan aplikasi.

```powershell
npm ci
npm run build
cargo run
```

Buka http://127.0.0.1:8000. Server menyiapkan skema saat mulai. Untuk menyiapkan skema saja, jalankan `cargo run -- migrate`. Selama mengedit frontend, jalankan `npm run dev` untuk membangun ulang aset ketika file berubah. Untuk menjalankan biner hasil `cargo build --release`, sertakan direktori `public/` yang memuat aset build, lalu jalankan biner dari folder yang memuat direktori tersebut.

## Beralih dari aplikasi lama

- Cadangkan database dan `storage/app/public` sebelum beralih. Arahkan `DB_HOST`, `DB_PORT`, `DB_DATABASE`, `DB_USERNAME`, dan `DB_PASSWORD` ke database MySQL lama. `DATABASE_URL` dengan skema `mysql://` juga didukung.
- Skema memakai tabel `users`, `photo_packages`, `studio_sessions`, dan `bookings` yang sudah ada. Jika kolom `image_url` belum tersedia, proses startup menambahkannya.
- Pertahankan foto lama di `storage/app/public` atau arahkan `STORAGE_DIR` ke direktori penyimpanan publik yang tersedia.
- Akun dengan hash bcrypt Laravel tetap dapat digunakan. Pengguna perlu masuk kembali untuk memperoleh token Rust.
- Untuk membuat akun admin baru, isi `ADMIN_EMAIL` dan `ADMIN_PASSWORD`, lalu jalankan `cargo run -- create-admin`.
- Untuk mengisi paket dan booking contoh di database pengembangan, isi juga `DEMO_CUSTOMER_PASSWORD` dan jalankan `cargo run -- seed-demo`.

## Deploy landing page di Vercel

Impor repositori dengan Root Directory mengarah ke folder yang berisi `vercel.json`. Konfigurasi ini menjalankan `npm run build:vercel` dan menerbitkan folder `dist`, termasuk `dist/index.html` untuk landing page.

Untuk mengaktifkan katalog, login, dan booking di Vercel, jalankan server Rust di hosting yang menyediakan MySQL dan penyimpanan foto permanen. Di **Settings → Environment Variables**, isi `VITE_STUDIO_BACKEND_URL` dengan origin HTTPS server Rust, misalnya `https://studio-api.example.com`, lalu deploy ulang. Variabel ini adalah alamat publik backend. Simpan kredensial MySQL dan `JWT_SECRET` di lingkungan server Rust.

## Halaman dan API

Landing page publik tersedia di `/`. Halaman masuk tersedia di `/login`, registrasi di `/register`, dashboard admin di `/dashboard`, dan dashboard pengguna di `/user-dashboard`. Status aplikasi ada di `/up`.

Endpoint `/api/auth` menangani registrasi, login, profil, dan logout. Endpoint `/api/packages` dan `/api/sessions` menyediakan daftar dan detail publik. Perubahan paket dan sesi memerlukan akun admin. Endpoint `/api/bookings` memakai token Bearer. Pengguna melihat booking mereka sendiri dan admin dapat melihat semua booking, memperbarui status, serta menghapus booking.
