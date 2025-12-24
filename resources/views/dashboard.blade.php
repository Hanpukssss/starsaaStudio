@extends('layouts.app')

@section('title', 'Dashboard | starsaaStudio')

@section('content')
    <div class="flex flex-col gap-6">
        <div class="flex items-center justify-between">
            <div>
                <h1 class="text-3xl font-bold text-white">Dashboard</h1>
                <p class="text-white/60 text-sm">Admin only: kelola paket, jadwal, dan booking.</p>
            </div>
            <button id="logout-btn" class="px-4 py-2 rounded-lg bg-slate-800 border border-white/10 text-white hover:border-amber-300 hover:text-amber-200 transition">Logout</button>
        </div>

        <div id="stat-cards" class="grid md:grid-cols-3 gap-4">
            <div class="col-span-3 text-white/60">Memuat ringkasan...</div>
        </div>

        <section class="bg-white/5 border border-white/10 rounded-2xl p-6">
            <div class="flex items-center justify-between mb-4">
                <h2 class="text-xl font-semibold text-white">Semua Booking</h2>
                <span id="user-role" class="text-xs uppercase tracking-wide text-amber-200"></span>
            </div>
            <div class="overflow-x-auto">
                <table class="min-w-full text-sm text-left">
                    <thead class="text-white/60">
                        <tr>
                            <th class="py-2 pr-4">Reference</th>
                            <th class="py-2 pr-4">Package</th>
                            <th class="py-2 pr-4">Date</th>
                            <th class="py-2 pr-4">Status</th>
                            <th class="py-2 pr-4">Actions</th>
                        </tr>
                    </thead>
                    <tbody id="booking-table" class="text-white/80">
                        <tr><td colspan="5" class="py-3">Memuat booking...</td></tr>
                    </tbody>
                </table>
            </div>
        </section>

        <section id="admin-panels" class="grid lg:grid-cols-2 gap-4 hidden">
            <div class="bg-white/5 border border-white/10 rounded-2xl p-6">
                <h3 class="text-lg font-semibold text-white mb-3">Kelola Paket</h3>
                <form id="package-form" class="space-y-3 admin-form">
                    <input type="hidden" name="id" />
                    <input name="name" placeholder="Nama paket" class="w-full rounded-lg bg-[#211623]/80 border border-white/20 px-3 py-2 text-white focus:border-rose-300" required>
                    <input name="price" placeholder="Harga" type="number" class="w-full rounded-lg bg-[#211623]/80 border border-white/20 px-3 py-2 text-white focus:border-rose-300" required>
                    <input name="duration_minutes" placeholder="Durasi (menit)" type="number" class="w-full rounded-lg bg-[#211623]/80 border border-white/20 px-3 py-2 text-white focus:border-rose-300" required>
                    <textarea name="description" placeholder="Deskripsi" class="w-full rounded-lg bg-[#211623]/80 border border-white/20 px-3 py-2 text-white focus:border-rose-300"></textarea>
                    <div class="space-y-2">
                        <label class="text-sm text-white/70 block">Upload gambar paket</label>
                        <input name="image" type="file" accept="image/*" class="w-full text-sm text-white file:mr-3 file:px-3 file:py-2 file:rounded-lg file:border-0 file:bg-rose-500 file:text-white bg-slate-900 border border-white/10 rounded-lg cursor-pointer">
                    </div>
                    <label class="flex items-center gap-2 text-sm text-white/80">
                        <input type="checkbox" name="is_active" class="accent-amber-400" checked>
                        Aktif
                    </label>
                    <div class="flex gap-2">
                        <button type="submit" class="px-4 py-2 rounded-lg bg-amber-400 text-slate-950 font-semibold">Simpan</button>
                        <button type="button" id="package-reset" class="px-4 py-2 rounded-lg border border-white/20 text-white">Reset</button>
                    </div>
                </form>
                <div class="mt-4">
                    <h4 class="text-sm text-white/60 mb-2">Daftar Paket</h4>
                    <ul id="package-admin-list" class="space-y-2 text-white/80 text-sm"></ul>
                </div>
            </div>

            <div class="bg-white/5 border border-white/10 rounded-2xl p-6">
                <h3 class="text-lg font-semibold text-white mb-3">Kelola Sesi</h3>
                <form id="session-form" class="space-y-3 admin-form">
                    <input type="hidden" name="id" />
                    <select name="photo_package_id" id="admin-package-select" class="w-full rounded-lg bg-[#211623]/80 border border-white/20 px-3 py-2 text-white focus:border-rose-300">
                        <option value="">Pilih paket...</option>
                    </select>
                    <input name="session_date" type="date" class="w-full rounded-lg bg-[#211623]/80 border border-white/20 px-3 py-2 text-white focus:border-rose-300" required>
                    <input name="start_time" type="time" class="w-full rounded-lg bg-[#211623]/80 border border-white/20 px-3 py-2 text-white focus:border-rose-300" required>
                    <input name="max_slots" type="number" min="1" class="w-full rounded-lg bg-[#211623]/80 border border-white/20 px-3 py-2 text-white focus:border-rose-300" required>
                    <div class="flex gap-2">
                        <button type="submit" class="px-4 py-2 rounded-lg bg-amber-400 text-slate-950 font-semibold">Simpan</button>
                        <button type="button" id="session-reset" class="px-4 py-2 rounded-lg border border-white/20 text-white">Reset</button>
                    </div>
                </form>
                <div id="session-message" class="text-sm text-amber-200 mt-2"></div>
                <div class="mt-4">
                    <h4 class="text-sm text-white/60 mb-2">Jadwal</h4>
                    <ul id="session-admin-list" class="space-y-2 text-white/80 text-sm"></ul>
                </div>
            </div>
        </section>
        <div id="dashboard-message" class="text-sm text-amber-200"></div>
    </div>
@endsection
