@extends('layouts.app')

@section('title', 'Register | starsaaStudio')

@section('content')
    <div class="max-w-md mx-auto bg-white/5 border border-white/10 rounded-2xl p-8 shadow-xl">
        <h1 class="text-2xl font-semibold text-white mb-2">Daftar Akun Baru</h1>
        <p class="text-white/60 text-sm mb-6">Setelah registrasi, token JWT akan tersimpan untuk akses dashboard.</p>

        <form id="register-form" class="space-y-4">
            <div>
                <label class="block text-sm text-white/70 mb-1">Nama</label>
                <input name="name" type="text" required class="w-full rounded-lg bg-slate-900 border border-white/10 px-3 py-2 text-white focus:outline-none focus:border-amber-300">
            </div>
            <div>
                <label class="block text-sm text-white/70 mb-1">Email</label>
                <input name="email" type="email" required class="w-full rounded-lg bg-slate-900 border border-white/10 px-3 py-2 text-white focus:outline-none focus:border-amber-300">
            </div>
            <div class="grid grid-cols-2 gap-3">
                <div>
                    <label class="block text-sm text-white/70 mb-1">Password</label>
                    <input name="password" type="password" required class="w-full rounded-lg bg-slate-900 border border-white/10 px-3 py-2 text-white focus:outline-none focus:border-amber-300">
                </div>
                <div>
                    <label class="block text-sm text-white/70 mb-1">Konfirmasi</label>
                    <input name="password_confirmation" type="password" required class="w-full rounded-lg bg-slate-900 border border-white/10 px-3 py-2 text-white focus:outline-none focus:border-amber-300">
                </div>
            </div>
            <button type="submit" class="w-full py-2.5 rounded-lg bg-amber-400 text-slate-950 font-semibold hover:bg-amber-300 transition">Daftar</button>
        </form>
        <p class="text-sm text-white/60 mt-4">Sudah punya akun? <a href="/login" class="text-amber-300 hover:underline">Masuk</a></p>
        <div id="register-message" class="text-sm text-amber-200 mt-4"></div>
    </div>
@endsection
