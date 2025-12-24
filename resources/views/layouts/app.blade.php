<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>@yield('title', 'starsaaStudio')</title>
    <link rel="preconnect" href="https://fonts.googleapis.com">
    <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
    <link href="https://fonts.googleapis.com/css2?family=Manrope:wght@400;600;700&display=swap" rel="stylesheet">
    @vite(['resources/css/app.css', 'resources/js/app.js'])
</head>
<body class="bg-gradient-to-b from-[#2b0f1f] via-[#4a1630] to-[#f18cb8] text-[#fdf2f8] font-[Manrope] min-h-screen">
    <div class="absolute inset-0 pointer-events-none [background-image:radial-gradient(circle_at_20%_20%,rgba(236,72,153,0.25),transparent_45%),radial-gradient(circle_at_80%_15%,rgba(199,76,118,0.22),transparent_48%),radial-gradient(circle_at_45%_75%,rgba(255,140,186,0.2),transparent_42%)]"></div>
    <header class="border-b border-rose-300/40 backdrop-blur bg-[#2e0f23]/75 shadow-sm sticky top-0 z-20">
        <div class="max-w-6xl mx-auto px-4 py-4 flex items-center justify-between relative">
            <a href="/login" class="text-2xl font-bold tracking-tight text-white">starsaaStudio</a>
            <nav class="flex items-center gap-4 text-sm font-semibold text-rose-50">
                <a href="/user-dashboard#packages" class="hover:text-pink-200 transition">Packages</a>
                <a href="/user-dashboard#sessions" class="hover:text-pink-200 transition">Sessions</a>
                <a href="/login" class="text-rose-100 hover:text-rose-300">Login</a>
            </nav>
        </div>
    </header>

    <main class="relative max-w-6xl mx-auto px-4 py-10">
        @yield('content')
    </main>

    <footer class="border-t border-rose-400/30 mt-12 py-6 text-center text-sm text-rose-100 relative">
        © {{ date('Y') }} starsaaStudio — Crafted for UAP Pemrograman Web.
    </footer>
</body>
</html>
