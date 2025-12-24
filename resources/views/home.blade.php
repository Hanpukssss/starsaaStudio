@extends('layouts.app')

@section('title', 'starsaaStudio | Studio Foto Modern')

@section('content')
    <section class="grid lg:grid-cols-2 gap-10 items-center relative animate-slide-up">
        <div class="space-y-6">
            <span class="inline-flex items-center gap-2 px-4 py-2 rounded-full bg-pink-500/20 text-pink-100 text-xs uppercase tracking-[0.2em] border border-white/10 shadow-lg shadow-pink-500/30">
                Studio Premium • Malang
            </span>
            <h1 class="text-4xl lg:text-5xl font-bold leading-tight text-white drop-shadow-[0_10px_35px_rgba(236,72,153,0.35)]">
                Abadikan momen terbaikmu dengan sentuhan pink yang elegan.
            </h1>
            <p class="text-rose-50/90 text-lg">
                Pilih paket, atur jadwal, dan biarkan tim starsaaStudio menyiapkan set terbaik dengan lighting dan styling yang dikurasi.
            </p>
            <div class="flex flex-wrap gap-3">
                <a href="/login" class="px-5 py-3 rounded-xl bg-pink-400 text-rose-950 font-semibold hover:bg-pink-300 transition shadow-lg shadow-pink-500/30">Masuk / Daftar</a>
                <a href="/user-dashboard#packages" class="px-5 py-3 rounded-xl border border-white/20 text-white hover:border-pink-200 hover:text-pink-100 transition">Lihat Paket</a>
            </div>
            <div class="flex items-center gap-6 text-sm text-rose-50/80">
                <div><span class="text-white font-semibold">Lighting terkurasi</span> + retouch rapi</div>
                <div class="hidden sm:block h-6 w-px bg-white/20"></div>
                <div><span class="text-white font-semibold">Slot otomatis</span> & konfirmasi cepat</div>
            </div>
        </div>
        <div class="relative">
            <div class="absolute -left-10 -top-10 h-32 w-32 bg-rose-400/30 rounded-full blur-3xl animate-floaty"></div>
            <div class="absolute -right-6 bottom-4 h-28 w-28 bg-pink-400/30 rounded-full blur-3xl animate-floaty"></div>
            <div class="aspect-[4/3] rounded-3xl bg-gradient-to-br from-[#3a1326]/80 via-[#571937]/70 to-[#f18cb8]/70 border border-rose-200/60 shadow-xl shadow-rose-300/35 overflow-hidden relative glow-pulse animate-slide-up delay-1"
                 style="background-image: url('https://images.unsplash.com/photo-1524504388940-b1c1722653e1?auto=format&fit=crop&w=1200&q=80'); background-size: cover; background-position: center;">
                <div class="absolute inset-0 grid grid-cols-3 gap-2 p-4 opacity-80">
                    <div class="bg-white/5 rounded-2xl"></div>
                    <div class="bg-white/10 rounded-2xl"></div>
                    <div class="bg-white/5 rounded-2xl"></div>
                    <div class="bg-white/10 rounded-2xl"></div>
                    <div class="bg-white/5 rounded-2xl"></div>
                    <div class="bg-white/10 rounded-2xl"></div>
                    <div class="bg-white/5 rounded-2xl"></div>
                    <div class="bg-white/10 rounded-2xl"></div>
                    <div class="bg-white/5 rounded-2xl"></div>
                </div>
                <div class="absolute bottom-4 left-4 right-4 bg-rose-950/80 border border-white/10 rounded-2xl p-4 text-sm text-pink-100">
                    Booking terkonfirmasi langsung mengurangi slot sesi. Semua data tamu dan jadwal diurus dengan rapi.
                </div>
            </div>
        </div>
    </section>

    <section class="mt-16 animate-slide-up delay-1">
        <div class="grid md:grid-cols-3 gap-4">
            <div class="bg-white/5 border border-white/10 rounded-2xl p-4">
                <div class="text-pink-200 text-sm font-semibold">01</div>
                <h3 class="text-xl font-semibold text-white mt-2">Paket Kurasi</h3>
                <p class="text-pink-100/70 text-sm mt-2">Paket foto dikurasi dengan durasi dan harga transparan.</p>
            </div>
            <div class="bg-gradient-to-br from-pink-500/30 to-fuchsia-500/20 border border-white/10 rounded-2xl p-4 shadow-lg shadow-pink-500/30">
                <div class="text-pink-100 text-sm font-semibold">02</div>
                <h3 class="text-xl font-semibold text-white mt-2">Jadwal Real-time</h3>
                <p class="text-pink-50/80 text-sm mt-2">Slot berkurang otomatis ketika booking dibuat.</p>
            </div>
            <div class="bg-white/5 border border-white/10 rounded-2xl p-4">
                <div class="text-pink-200 text-sm font-semibold">03</div>
                <h3 class="text-xl font-semibold text-white mt-2">Dashboard Aman</h3>
                <p class="text-pink-100/70 text-sm mt-2">Dashboard admin terlindungi, akses dibatasi peran.</p>
            </div>
        </div>
    </section>

    <section class="mt-16 grid lg:grid-cols-2 gap-10 items-start animate-slide-up delay-1">
        <div class="space-y-4">
            <p class="text-pink-200 text-sm uppercase tracking-[0.25em]">Tentang Kami</p>
            <h2 class="text-3xl font-bold text-white">starsaaStudio: ruang kreatif untuk setiap cerita</h2>
            <p class="text-pink-100/80">
                Kami adalah studio foto berbasis Bandung dengan tim kreatif yang fokus pada pengalaman personal. Dari potret individu, keluarga, hingga produk, kami meracik pencahayaan, warna, dan arah gaya agar hasilnya tetap otentik. Sistem kami mengintegrasikan jadwal real-time dan pengurangan slot otomatis agar booking rapi.
            </p>
            <div class="grid sm:grid-cols-3 gap-4 text-center">
                <div class="bg-white/5 border border-white/10 rounded-2xl px-3 py-4">
                    <div class="text-3xl font-bold text-pink-200">250+</div>
                    <div class="text-xs uppercase tracking-wide text-pink-100/70">Sesi selesai</div>
                </div>
                <div class="bg-white/5 border border-white/10 rounded-2xl px-3 py-4">
                    <div class="text-3xl font-bold text-pink-200">4.9⭐</div>
                    <div class="text-xs uppercase tracking-wide text-pink-100/70">Rating klien</div>
                </div>
                <div class="bg-white/5 border border-white/10 rounded-2xl px-3 py-4">
                    <div class="text-3xl font-bold text-pink-200">24/7</div>
                    <div class="text-xs uppercase tracking-wide text-pink-100/70">Booking online</div>
                </div>
            </div>
        </div>
        <div class="bg-white/5 border border-white/10 rounded-3xl p-6 shadow-2xl shadow-pink-500/25">
            <h3 class="text-xl font-semibold text-white mb-3">Kenapa memilih kami?</h3>
            <div class="grid grid-cols-2 gap-3 mb-4 text-pink-100/80 text-sm">
                <div class="aspect-video rounded-2xl bg-[url('https://images.unsplash.com/photo-1524504388940-b1c1722653e1?auto=format&fit=crop&w=800&q=80')] bg-cover bg-center"></div>
                <div class="aspect-video rounded-2xl bg-[url('https://images.unsplash.com/photo-1524504388940-b1c1722653e1?auto=format&fit=crop&w=800&q=60&sat=-30&exp=-5')] bg-cover bg-center"></div>
            </div>
            <ul class="space-y-3 text-pink-100/80 text-sm">
                <li class="flex gap-3"><span class="mt-1 h-2 w-2 rounded-full bg-pink-300"></span><div><b>Lighting & styling modern</b><br>Set studio dengan palet warna yang bisa disesuaikan, moodboard bersama klien.</div></li>
                <li class="flex gap-3"><span class="mt-1 h-2 w-2 rounded-full bg-pink-300"></span><div><b>Workflow transparan</b><br>Slot terlihat real-time, konfirmasi otomatis, dan notifikasi status booking.</div></li>
                <li class="flex gap-3"><span class="mt-1 h-2 w-2 rounded-full bg-pink-300"></span><div><b>Keamanan data</b><br>Dashboard admin dengan autentikasi JWT, akses CRUD terproteksi.</div></li>
                <li class="flex gap-3"><span class="mt-1 h-2 w-2 rounded-full bg-pink-300"></span><div><b>Retouch berkualitas</b><br>Alur editing terstandar dengan proofing cepat dan hasil konsisten.</div></li>
            </ul>
        </div>
    </section>

    <section class="mt-16 animate-slide-up delay-2">
        <div class="flex items-center justify-between mb-6">
            <h2 class="text-2xl font-semibold text-white">Alur Booking 3 Langkah</h2>
            <a href="/login" class="text-pink-200 text-sm hover:underline">Mulai sekarang</a>
        </div>
        <div class="grid md:grid-cols-3 gap-4">
            <div class="bg-white/5 border border-white/10 rounded-2xl p-4">
                <div class="text-pink-200 font-semibold text-sm">Langkah 1</div>
                <h4 class="text-lg text-white font-semibold mt-1">Pilih Paket & Jadwal</h4>
                <p class="text-pink-100/70 text-sm mt-2">Lihat paket dan sesi yang tersedia; slot ter-update otomatis.</p>
            </div>
            <div class="bg-gradient-to-br from-pink-500/25 to-fuchsia-500/20 border border-white/10 rounded-2xl p-4 shadow-lg shadow-pink-500/30">
                <div class="text-pink-50 font-semibold text-sm">Langkah 2</div>
                <h4 class="text-lg text-white font-semibold mt-1">Konfirmasi & Bayar</h4>
                <p class="text-pink-50/80 text-sm mt-2">Booking dikonfirmasi, slot otomatis dikurangi. Pembayaran dapat diverifikasi manual/admin.</p>
            </div>
            <div class="bg-white/5 border border-white/10 rounded-2xl p-4">
                <div class="text-pink-200 font-semibold text-sm">Langkah 3</div>
                <h4 class="text-lg text-white font-semibold mt-1">Datang & Difoto</h4>
                <p class="text-pink-100/70 text-sm mt-2">Tim siap di studio; hasil dikirim sesuai SLA dengan retouch premium.</p>
            </div>
        </div>
    </section>

    <section id="packages" class="mt-16 animate-slide-up delay-2">
        <div class="flex items-center justify-between mb-6">
            <h2 class="text-2xl font-semibold text-white">Paket Foto</h2>
        </div>
        <div id="package-list" class="grid md:grid-cols-3 gap-5">
            <div class="col-span-2 text-pink-100/70">Memuat paket...</div>
        </div>
    </section>

    <section id="sessions" class="mt-16 animate-slide-up delay-2">
        <div class="flex items-center justify-between mb-6">
            <h2 class="text-2xl font-semibold text-white">Jadwal Sesi</h2>
            <a href="/dashboard" class="text-pink-200 text-sm hover:underline">Atur jadwal</a>
        </div>
        <div id="session-list" class="grid md:grid-cols-3 gap-4">
            <div class="col-span-3 text-pink-100/70">Memuat sesi...</div>
        </div>
    </section>

    <section id="booking" class="mt-16 grid lg:grid-cols-2 gap-6 animate-slide-up delay-3">
        <div class="bg-white/5 border border-white/10 rounded-3xl p-6 shadow-lg shadow-rose-500/20">
            <h3 class="text-2xl font-semibold text-white mb-3">Booking Cepat</h3>
            <p class="text-sm text-pink-50/80 mb-4">Pilih sesi yang tersedia dan kirim catatan. Login diperlukan untuk konfirmasi.</p>
            <form id="quick-booking-form" class="space-y-4">
                <div>
                    <label class="text-sm text-pink-50 block mb-1">Pilih Sesi</label>
                    <select name="session_id" id="session-select" class="w-full rounded-xl bg-[#2b0f1f]/60 border border-white/10 text-white px-3 py-2">
                        <option value="">Memuat sesi...</option>
                    </select>
                </div>
                <div>
                    <label class="text-sm text-pink-50 block mb-1">Catatan</label>
                    <textarea name="notes" rows="3" class="w-full rounded-xl bg-[#2b0f1f]/60 border border-white/10 text-white px-3 py-2" placeholder="Preferensi warna, gaya, dsb."></textarea>
                </div>
                <button type="submit" class="w-full px-4 py-2 rounded-xl bg-rose-500 text-white font-semibold hover:bg-rose-400 transition">Kirim Booking</button>
                <div id="booking-message" class="text-sm text-pink-100"></div>
            </form>
        </div>
        <div class="bg-gradient-to-br from-[#3a1326] via-[#4a1630] to-[#f18cb8] border border-white/10 rounded-3xl p-6 text-white shadow-xl shadow-rose-500/30">
            <h4 class="text-xl font-semibold mb-2">Cara kerja booking</h4>
            <ul class="space-y-3 text-sm text-pink-50/90">
                <li>1. Login atau daftar.</li>
                <li>2. Pilih sesi yang tersedia dan kirim booking.</li>
                <li>3. Slot otomatis berkurang saat booking sukses.</li>
                <li>4. Admin bisa memantau dan mengelola booking di dashboard.</li>
            </ul>
        </div>
    </section>

    <section class="mt-16 grid lg:grid-cols-3 gap-6 animate-slide-up delay-3">
        <div class="lg:col-span-2 bg-white/5 border border-white/10 rounded-3xl p-6 shadow-lg shadow-rose-500/20">
            <h3 class="text-2xl font-semibold text-white mb-3">Layanan & Studio</h3>
            <div class="grid md:grid-cols-3 gap-4 text-sm text-pink-50/80">
                <div class="p-4 rounded-2xl bg-rose-900/40 border border-white/10 relative overflow-hidden">
                    <div class="absolute inset-0 opacity-20 bg-[url('https://images.unsplash.com/photo-1524504388940-b1c1722653e1?auto=format&fit=crop&w=600&q=50')] bg-cover bg-center"></div>
                    <div class="text-white font-semibold mb-1">Portrait & Personal Branding</div>
                    <p>Lighting lembut, moodboard bersama, hasil siap LinkedIn/medsos.</p>
                </div>
                <div class="p-4 rounded-2xl bg-rose-900/40 border border-white/10 relative overflow-hidden">
                    <div class="absolute inset-0 opacity-20 bg-[url('https://images.unsplash.com/photo-1524504388940-b1c1722653e1?auto=format&fit=crop&w=600&q=50&sat=-20')] bg-cover bg-center"></div>
                    <div class="text-white font-semibold mb-1">Family & Group</div>
                    <p>Set props hangat, guide pose, penataan warna agar harmonis.</p>
                </div>
                <div class="p-4 rounded-2xl bg-rose-900/40 border border-white/10 relative overflow-hidden">
                    <div class="absolute inset-0 opacity-20 bg-[url('https://images.unsplash.com/photo-1498050108023-c5249f4df085?auto=format&fit=crop&w=600&q=60&sat=-30')] bg-cover bg-center"></div>
                    <div class="text-white font-semibold mb-1">Product & Catalog</div>
                    <p>Tabletop + backdrop modular, shot list efisien, retouch bersih.</p>
                </div>
            </div>
            <div class="mt-4 grid sm:grid-cols-3 gap-3 text-xs text-pink-50/70">
                <div class="flex items-center gap-2 bg-white/5 border border-white/10 px-3 py-2 rounded-xl">📍 Bandung, akses parkir mudah</div>
                <div class="flex items-center gap-2 bg-white/5 border border-white/10 px-3 py-2 rounded-xl">🎧 Ruang tunggu dengan musik & coffee corner</div>
                <div class="flex items-center gap-2 bg-white/5 border border-white/10 px-3 py-2 rounded-xl">⚡ Slot real-time, konfirmasi cepat</div>
            </div>
        </div>
        <div class="bg-gradient-to-br from-[#3a1326] via-[#4a1630] to-[#f18cb8] border border-white/10 rounded-3xl p-5 text-white shadow-xl shadow-rose-500/30">
            <h4 class="text-xl font-semibold mb-2">Hubungi Kami</h4>
            <p class="text-sm text-pink-50/80 mb-3">Diskusikan konsep, schedule private session, atau konsultasi lighting.</p>
            <ul class="space-y-2 text-sm text-pink-50/90">
                <li>WhatsApp: 08xx-xxxx-xxxx</li>
                <li>Email: hello@starsaastudio.id</li>
                <li>Lokasi: Jl. Studio Kreatif No. 8, Bandung</li>
            </ul>
            <a href="/login" class="mt-4 inline-flex justify-center w-full px-4 py-2 rounded-xl bg-white text-rose-900 font-semibold hover:bg-pink-100 transition">Booking sekarang</a>
        </div>
    </section>

    <section class="mt-16 bg-white/5 border border-white/10 rounded-3xl p-6 shadow-lg shadow-rose-500/20">
        <h3 class="text-2xl font-semibold text-white mb-4">FAQ</h3>
        <div class="grid md:grid-cols-2 gap-4 text-sm text-pink-50/90">
            <div class="p-4 rounded-2xl bg-rose-900/40 border border-white/10">
                <div class="font-semibold text-white mb-1">Berapa lama proses hasil?</div>
                <p>Preview 1–2 hari kerja, final retouch 3–5 hari tergantung paket.</p>
            </div>
            <div class="p-4 rounded-2xl bg-rose-900/40 border border-white/10">
                <div class="font-semibold text-white mb-1">Apakah bisa custom konsep?</div>
                <p>Bisa. Kami siapkan moodboard, palet warna, dan referensi pose.</p>
            </div>
            <div class="p-4 rounded-2xl bg-rose-900/40 border border-white/10">
                <div class="font-semibold text-white mb-1">Apa data saya aman?</div>
                <p>Dashboard admin terlindungi JWT, akses CRUD dibatasi role.</p>
            </div>
            <div class="p-4 rounded-2xl bg-rose-900/40 border border-white/10">
                <div class="font-semibold text-white mb-1">Bisakah reschedule?</div>
                <p>Bisa, selama slot tersedia. Sistem otomatis menambah/mengurangi slot.</p>
            </div>
        </div>
    </section>

    <section class="mt-16 bg-white/5 border border-white/10 rounded-3xl p-6 shadow-2xl shadow-pink-500/20">
        <div class="grid lg:grid-cols-3 gap-6">
            <div class="lg:col-span-2">
                <h3 class="text-2xl font-semibold text-white mb-3">Apa kata klien kami</h3>
                <div class="grid md:grid-cols-2 gap-4">
                    <div class="bg-rose-950/60 border border-white/10 rounded-2xl p-4">
                        <p class="text-pink-50 text-sm">“Studio ini detail banget soal lighting. Hasilnya lembut dan warna kulit natural.”</p>
                        <div class="mt-3 text-pink-200 text-sm font-semibold">Nadia — Portrait</div>
                    </div>
                    <div class="bg-rose-950/60 border border-white/10 rounded-2xl p-4">
                        <p class="text-pink-50 text-sm">“Bookingnya gampang, jadwal jelas, dan retouch-nya rapi. Highly recommended.”</p>
                        <div class="mt-3 text-pink-200 text-sm font-semibold">Dimas — Family Session</div>
                    </div>
                </div>
            </div>
            <div class="bg-gradient-to-br from-pink-500/25 to-fuchsia-500/20 border border-white/10 rounded-2xl p-4 shadow-lg shadow-pink-500/30">
                <h4 class="text-lg font-semibold text-white">Siap mulai?</h4>
                <p class="text-pink-50/80 text-sm mt-2">Masuk untuk cek slot terbaru atau daftar akun baru jika belum punya.</p>
                <div class="mt-4 flex flex-col gap-2">
                    <a href="/login" class="px-4 py-2 rounded-xl bg-white text-rose-900 font-semibold text-center hover:bg-pink-100 transition">Login</a>
                    <a href="/register" class="px-4 py-2 rounded-xl border border-white/30 text-white text-center hover:border-pink-200 transition">Daftar</a>
                </div>
            </div>
        </div>
    </section>
@endsection
