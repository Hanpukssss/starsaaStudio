@extends('layouts.app')

@section('title', 'Login | starsaaStudio')

@section('content')
    <div class="max-w-md mx-auto bg-white/5 border border-white/10 rounded-2xl p-8 shadow-xl">
        <h1 class="text-2xl font-semibold text-white mb-2">Masuk Dashboard</h1>
        <p class="text-white/60 text-sm mb-6">Gunakan akun yang sudah terdaftar untuk mengakses dashboard dan membuat booking.</p>

        <form id="login-form" class="space-y-4">
            <div>
                <label class="block text-sm text-white/70 mb-1">Email</label>
                <input name="email" type="email" required class="w-full rounded-lg bg-slate-900 border border-white/10 px-3 py-2 text-white focus:outline-none focus:border-amber-300">
            </div>
            <div>
                <label class="block text-sm text-white/70 mb-1">Password</label>
                <input name="password" type="password" required class="w-full rounded-lg bg-slate-900 border border-white/10 px-3 py-2 text-white focus:outline-none focus:border-amber-300">
            </div>
            <button type="submit" class="w-full py-2.5 rounded-lg bg-amber-400 text-slate-950 font-semibold hover:bg-amber-300 transition">Masuk</button>
        </form>
        <p class="text-sm text-white/60 mt-4">Belum punya akun? <a href="/register" class="text-amber-300 hover:underline">Daftar</a></p>
        <div id="login-message" class="text-sm text-amber-200 mt-4"></div>
    </div>
@endsection
