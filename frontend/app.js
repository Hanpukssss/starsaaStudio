import './app.css';
import axios from 'axios';

const tokenKey = 'starsaa_token';
const backendOrigin = import.meta.env.VITE_STUDIO_BACKEND_URL || '';
const apiAvailable = import.meta.env.MODE !== 'vercel' || Boolean(backendOrigin);
const unavailableMessage = 'Server studio belum terhubung.';
const api = axios.create({
    baseURL: `${backendOrigin}/api`,
});

api.interceptors.request.use((config) => {
    if (!apiAvailable) throw new Error(unavailableMessage);
    const token = localStorage.getItem(tokenKey);
    if (token) {
        config.headers.Authorization = `Bearer ${token}`;
    }
    return config;
});

const byId = (id) => document.getElementById(id);
let packageCache = [];

const entities = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' };
const escapeHtml = (value) => String(value ?? '').replace(/[&<>"']/g, (character) => entities[character]);
const sessionDate = (value) => String(value ?? '').slice(0, 10);

function packageImage(path, size, quality) {
    const fallback = 'https://images.unsplash.com/photo-1500530855697-b586d89ba3ee';
    let url = new URL(`${fallback}?auto=format&fit=crop&w=${size}&q=${quality}`);
    if (path) {
        try {
            const candidate = /^https?:\/\//i.test(path)
                ? new URL(path)
                : new URL(`/storage/${path.split('/').map(encodeURIComponent).join('/')}`, backendOrigin || window.location.origin);
            if (/^https?:$/.test(candidate.protocol)) url = candidate;
        } catch {
            // Invalid or unavailable image paths use the existing default image.
        }
    }
    return escapeHtml(url.href.replace(/[()'"\\]/g, (character) =>
        `%${character.charCodeAt(0).toString(16)}`
    ));
}

async function fetchPublicData() {
    const packageList = byId('package-list');
    const sessionList = byId('session-list');

    if (packageList) {
        try {
            const { data } = await api.get('/packages');
            packageList.innerHTML = !data.length
                ? '<div class="col-span-2 text-white/60">Belum ada paket.</div>'
                : data
                .map(
                    (pkg, idx) => {
                        const imgSrc = packageImage(pkg.image_url, 900, 60);
                        return `
                <div class="package-card border border-white/10 rounded-xl overflow-hidden bg-white/5 shadow-md shadow-rose-500/10" style="--delay:${idx}">
                    <div class="h-44 md:h-36 lg:h-44 bg-cover bg-center" style="background-image:url('${imgSrc}')"></div>
                    <div class="p-4 flex flex-col gap-2">
                        <div class="flex items-center justify-between">
                            <h3 class="text-base font-semibold text-white truncate">${escapeHtml(pkg.name)}</h3>
                            <span class="px-2 py-1 rounded-full text-[11px] bg-rose-400/20 text-rose-100">${pkg.duration_minutes} menit</span>
                        </div>
                        <p class="text-white/70 text-sm line-clamp-2">${escapeHtml(pkg.description)}</p>
                        <div class="flex items-center justify-between">
                            <div class="text-lg font-bold text-pink-200">Rp ${Number(pkg.price).toLocaleString('id-ID')}</div>
                            <a href="/login" class="text-xs text-pink-200 hover:underline">Book now</a>
                        </div>
                    </div>
                </div>
            `;
                    }
                )
                .join('');
        } catch (error) {
            packageList.innerHTML = `<div class="col-span-2 text-rose-200">${apiAvailable ? 'Gagal memuat paket.' : 'Paket belum tersedia secara online.'}</div>`;
        }
    }

    if (sessionList) {
        try {
            const { data } = await api.get('/sessions');
            populateSessionSelect(data);
            if (!data.length) {
                sessionList.innerHTML = `<div class="col-span-3 text-white/60">Belum ada sesi.</div>`;
                return;
            }
            sessionList.innerHTML = data
                .map(
                    (session, idx) => {
                        const imgSrc = packageImage(session.package?.image_url, 400, 50);
                        return `
                    <div class="session-card bg-white/5 border border-white/10 rounded-2xl p-4" style="--delay:${idx}">
                        <div class="flex items-center justify-between mb-2">
                            <div class="text-sm text-white/60">Kode: ${escapeHtml(session.code)}</div>
                            <div class="text-xs px-2 py-1 rounded-full bg-amber-400/20 text-amber-200">${escapeHtml(session.status)}</div>
                        </div>
                        <div class="flex items-center gap-2">
                            <div class="h-10 w-10 rounded-xl bg-cover bg-center border border-white/10" style="background-image:url('${imgSrc}')"></div>
                            <div>
                                <div class="text-white font-semibold">${escapeHtml(session.package?.name ?? 'Paket')}</div>
                                <div class="text-white/70 text-sm">Tanggal: ${sessionDate(session.session_date)} • ${session.start_time}</div>
                            </div>
                        </div>
                        <div class="text-white/80 text-sm mt-2">Slot tersisa: ${session.remaining_slots}/${session.max_slots}</div>
                    </div>
                `;
                    }
                )
                .join('');
        } catch (error) {
            if (!apiAvailable) populateSessionSelect([]);
            sessionList.innerHTML = `<div class="col-span-3 text-rose-200">${apiAvailable ? 'Gagal memuat sesi.' : 'Jadwal belum tersedia secara online.'}</div>`;
        }
    }
}

function populateSessionSelect(sessions) {
    const select = byId('session-select');
    if (!select) return;
    if (!sessions.length) {
        select.innerHTML = `<option value="">Belum ada sesi</option>`;
        return;
    }
    select.innerHTML = `<option value="">Pilih sesi</option>` +
        sessions
            .map(
                (s) =>
                    `<option value="${s.id}">${escapeHtml(s.package?.name ?? 'Paket')} • ${sessionDate(s.session_date)} ${s.start_time} (slot ${s.remaining_slots}/${s.max_slots})</option>`
            )
            .join('');
}

function attachAuthForms() {
    const loginForm = byId('login-form');
    const registerForm = byId('register-form');

    if (loginForm) {
        loginForm.addEventListener('submit', async (e) => {
            e.preventDefault();
            const form = new FormData(loginForm);
            try {
                const { data } = await api.post('/auth/login', {
                    email: form.get('email'),
                    password: form.get('password'),
                });
                localStorage.setItem(tokenKey, data.access_token);
                const role = data.user?.role;
                if (role === 'admin') {
                    byId('login-message').textContent = 'Login admin berhasil, membuka dashboard...';
                    window.location.href = '/dashboard';
                } else {
                    byId('login-message').textContent = 'Login berhasil. Anda dialihkan ke dashboard pengguna...';
                    window.location.href = '/user-dashboard';
                }
            } catch (error) {
                byId('login-message').textContent =
                    error.response?.data?.message || (apiAvailable ? 'Login gagal. Periksa email/password.' : unavailableMessage);
            }
        });
    }

    if (registerForm) {
        registerForm.addEventListener('submit', async (e) => {
            e.preventDefault();
            const form = new FormData(registerForm);
            try {
                const { data } = await api.post('/auth/register', {
                    name: form.get('name'),
                    email: form.get('email'),
                    password: form.get('password'),
                    password_confirmation: form.get('password_confirmation'),
                });
                localStorage.setItem(tokenKey, data.token);
                byId('register-message').textContent =
                    'Registrasi berhasil. Silakan login; jika akun admin akan dibawa ke dashboard admin, selain itu ke dashboard pengguna.';
                window.location.href = '/login';
            } catch (error) {
                const msg = error.response?.data?.errors
                    ? Object.values(error.response.data.errors).flat().join(', ')
                    : (apiAvailable ? 'Registrasi gagal.' : unavailableMessage);
                byId('register-message').textContent = msg;
            }
        });
    }
}

async function loadDashboard() {
    const bookingTable = byId('booking-table');
    if (!bookingTable) return;

    const dashboardMessage = byId('dashboard-message');

    try {
        const { data: user } = await api.get('/auth/me');
        if (user.role !== 'admin') {
            dashboardMessage.textContent = 'Hanya admin yang dapat mengakses dashboard. Mengalihkan ke dashboard pengguna...';
            setTimeout(() => (window.location.href = '/user-dashboard'), 1200);
            return;
        }

        byId('user-role').textContent = `Role: ${user.role}`;

        await Promise.all([renderBookings(), renderStats(), renderAdminPanels()]);

        const logoutBtn = byId('logout-btn');
        logoutBtn?.addEventListener('click', async () => {
            try {
                await api.post('/auth/logout');
            } finally {
                localStorage.removeItem(tokenKey);
                window.location.href = '/login';
            }
        });
    } catch (error) {
        dashboardMessage.textContent = 'Anda belum login. Silakan masuk untuk melihat dashboard.';
        bookingTable.innerHTML = `<tr><td colspan="5" class="py-3">Tidak ada data.</td></tr>`;
    }
}

async function renderStats() {
    const statCards = byId('stat-cards');
    if (!statCards) return;
    const [bookingsRes, sessionsRes, packagesRes] = await Promise.all([
        api.get('/bookings'),
        api.get('/sessions'),
        api.get('/packages'),
    ]);

    const bookings = bookingsRes.data;
    const sessions = sessionsRes.data;
    const packages = packagesRes.data;

    const confirmed = bookings.filter((b) => b.status === 'confirmed').length;

    statCards.innerHTML = `
        <div class="rounded-2xl bg-gradient-to-br from-amber-400/30 to-amber-500/20 border border-white/10 p-4 text-white">
            <div class="text-sm text-white/70">Total Booking</div>
            <div class="text-3xl font-bold">${bookings.length}</div>
        </div>
        <div class="rounded-2xl bg-white/5 border border-white/10 p-4 text-white">
            <div class="text-sm text-white/70">Booking Dikonfirmasi</div>
            <div class="text-3xl font-bold">${confirmed}</div>
        </div>
        <div class="rounded-2xl bg-white/5 border border-white/10 p-4 text-white">
            <div class="text-sm text-white/70">Sesi Terjadwal</div>
            <div class="text-3xl font-bold">${sessions.length}</div>
            <div class="text-sm text-white/50 mt-1">${packages.length} paket aktif</div>
        </div>
    `;
}

async function renderBookings() {
    const bookingTable = byId('booking-table');
    const { data } = await api.get('/bookings');

    if (!data.length) {
        bookingTable.innerHTML = `<tr><td colspan="5" class="py-3">Belum ada booking.</td></tr>`;
        return;
    }

    bookingTable.innerHTML = data
        .map((booking) => {
            const session = booking.session ?? {};
            return `
            <tr class="border-t border-white/5">
                <td class="py-3 pr-4">${escapeHtml(booking.reference)}</td>
                <td class="py-3 pr-4">${escapeHtml(session.package?.name ?? '-')}</td>
                <td class="py-3 pr-4">${sessionDate(session.session_date ?? '-')} ${session.start_time ?? ''}</td>
                <td class="py-3 pr-4"><span class="px-2 py-1 rounded-full text-xs bg-amber-400/20 text-amber-200">${escapeHtml(booking.status)}</span></td>
                <td class="py-3 pr-4">
                    <button data-id="${booking.id}" class="cancel-booking text-sm text-rose-200 hover:underline">Batalkan</button>
                </td>
            </tr>
        `;
        })
        .join('');

    document.querySelectorAll('.cancel-booking').forEach((btn) => {
        btn.addEventListener('click', async (e) => {
            const id = e.target.getAttribute('data-id');
            await api.patch(`/bookings/${id}/status`, { status: 'cancelled' });
            await renderBookings();
            await renderStats();
        });
    });
}

async function renderAdminPanels() {
    const adminPanels = document.getElementById('admin-panels');
    adminPanels?.classList.remove('hidden');
    await Promise.all([renderAdminPackages(), renderAdminSessions()]);

    const packageForm = byId('package-form');
    packageForm?.addEventListener('submit', async (e) => {
        e.preventDefault();
        const form = new FormData(packageForm);
        const payload = new FormData();
        payload.append('name', form.get('name'));
        payload.append('price', form.get('price'));
        payload.append('duration_minutes', form.get('duration_minutes'));
        payload.append('description', form.get('description'));
        payload.append('is_active', form.get('is_active') === 'on' ? '1' : '0');
        const file = packageForm.querySelector('input[name="image"]')?.files?.[0];
        if (file) {
            payload.append('image', file);
        }
        const id = form.get('id');
        if (id) {
            payload.append('_method', 'PUT');
            await api.post(`/packages/${id}`, payload, { headers: { 'Content-Type': 'multipart/form-data' } });
        } else {
            await api.post('/packages', payload, { headers: { 'Content-Type': 'multipart/form-data' } });
        }
        packageForm.reset();
        await renderAdminPackages();
        await Promise.all([renderAdminSessions(), renderStats()]);
    });

    byId('package-reset')?.addEventListener('click', () => {
        packageForm.reset();
        packageForm.querySelector('input[name="id"]').value = '';
        packageForm.querySelector('input[name="is_active"]').checked = true;
    });

    const sessionForm = byId('session-form');
    sessionForm?.addEventListener('submit', async (e) => {
        e.preventDefault();
        const form = new FormData(sessionForm);
        const payload = {
            photo_package_id: form.get('photo_package_id'),
            session_date: form.get('session_date'),
            start_time: form.get('start_time'),
            max_slots: form.get('max_slots'),
        };
        const sessionMessage = byId('session-message');
        if (!payload.photo_package_id) {
            sessionMessage.textContent = 'Pilih paket terlebih dahulu.';
            return;
        }
        const id = form.get('id');
        try {
            if (id) {
                await api.put(`/sessions/${id}`, payload);
            } else {
                await api.post('/sessions', payload);
            }
            sessionMessage.textContent = 'Sesi tersimpan.';
            sessionForm.reset();
            populateAdminPackageSelect(packageCache);
            await renderAdminSessions();
            await renderStats();
        } catch (error) {
            sessionMessage.textContent =
                error.response?.data?.message || 'Gagal menyimpan sesi. Periksa input dan hak akses.';
        }
    });

    byId('session-reset')?.addEventListener('click', () => {
        sessionForm.reset();
        sessionForm.querySelector('input[name="id"]').value = '';
        populateAdminPackageSelect(packageCache);
    });
}

async function renderAdminPackages() {
    const list = byId('package-admin-list');
    if (!list) return;
    const { data } = await api.get('/packages');
    packageCache = data;
    populateAdminPackageSelect(data);
    list.innerHTML = data
        .map(
            (pkg) => `
        <li class="flex items-center justify-between bg-slate-900/60 rounded-lg px-3 py-2">
            <div class="flex items-center gap-2">
                <div class="h-8 w-8 rounded-lg bg-cover bg-center border border-white/10" style="background-image:url('${packageImage(pkg.image_url, 200, 40)}')"></div>
                <div class="font-semibold">${escapeHtml(pkg.name)}</div>
                <div class="text-xs text-white/60">ID: ${pkg.id} • Rp ${Number(pkg.price).toLocaleString('id-ID')}</div>
            </div>
            <div class="flex gap-2 text-xs">
                <button data-id="${pkg.id}" class="edit-package text-amber-200 hover:underline">Edit</button>
                <button data-id="${pkg.id}" class="delete-package text-rose-200 hover:underline">Hapus</button>
            </div>
        </li>
    `
        )
        .join('');

    list.querySelectorAll('.edit-package').forEach((btn) => {
        btn.addEventListener('click', (e) => {
            const pkg = packageCache.find((item) => String(item.id) === e.currentTarget.dataset.id);
            if (!pkg) return;
            const form = byId('package-form');
            form.querySelector('input[name="id"]').value = pkg.id;
            form.querySelector('input[name="name"]').value = pkg.name;
            form.querySelector('input[name="price"]').value = pkg.price;
            form.querySelector('input[name="duration_minutes"]').value = pkg.duration_minutes;
            form.querySelector('textarea[name="description"]').value = pkg.description ?? '';
            form.querySelector('input[name="is_active"]').checked = pkg.is_active === true || Number(pkg.is_active) === 1;
        });
    });

    list.querySelectorAll('.delete-package').forEach((btn) => {
        btn.addEventListener('click', async (e) => {
            const id = e.currentTarget.getAttribute('data-id');
            await api.delete(`/packages/${id}`);
            await renderAdminPackages();
            await Promise.all([renderAdminSessions(), renderBookings(), renderStats()]);
        });
    });
}

async function renderAdminSessions() {
    const list = byId('session-admin-list');
    if (!list) return;
    const { data } = await api.get('/sessions');
    populateAdminPackageSelect(packageCache);
    list.innerHTML = data
        .map(
            (session) => `
        <li class="flex items-center justify-between bg-slate-900/60 rounded-lg px-3 py-2">
            <div>
                <div class="font-semibold">${escapeHtml(session.code)} • ${sessionDate(session.session_date)}</div>
                <div class="text-xs text-white/60">ID: ${session.id} • Paket ${escapeHtml(session.package?.name ?? session.photo_package_id)} • Slots ${session.remaining_slots}/${session.max_slots}</div>
            </div>
            <div class="flex gap-2 text-xs">
                <button data-id="${session.id}" data-package="${session.photo_package_id}" data-date="${sessionDate(session.session_date)}" data-time="${session.start_time}" data-max="${session.max_slots}" class="edit-session text-amber-200 hover:underline">Edit</button>
                <button data-id="${session.id}" class="delete-session text-rose-200 hover:underline">Hapus</button>
            </div>
        </li>
    `
        )
        .join('');

    list.querySelectorAll('.edit-session').forEach((btn) => {
        btn.addEventListener('click', (e) => {
            const target = e.currentTarget;
            const form = byId('session-form');
            form.querySelector('input[name="id"]').value = target.getAttribute('data-id');
            form.querySelector('select[name="photo_package_id"]').value = target.getAttribute('data-package');
            form.querySelector('input[name="session_date"]').value = target.getAttribute('data-date');
            form.querySelector('input[name="start_time"]').value = target.getAttribute('data-time');
            form.querySelector('input[name="max_slots"]').value = target.getAttribute('data-max');
        });
    });

    list.querySelectorAll('.delete-session').forEach((btn) => {
        btn.addEventListener('click', async (e) => {
            const id = e.currentTarget.getAttribute('data-id');
            await api.delete(`/sessions/${id}`);
            await renderAdminSessions();
            await Promise.all([renderBookings(), renderStats()]);
        });
    });
}

function populateAdminPackageSelect(packages) {
    const select = byId('admin-package-select');
    if (!select) return;
    if (!packages.length) {
        select.innerHTML = `<option value="">Belum ada paket</option>`;
        return;
    }
    select.innerHTML =
        `<option value="">Pilih paket...</option>` +
        packages
            .map(
                (p) =>
                    `<option value="${p.id}">${escapeHtml(p.name)} • Rp ${Number(p.price).toLocaleString('id-ID')}</option>`
            )
            .join('');
}

document.addEventListener('DOMContentLoaded', () => {
    fetchPublicData();
    attachAuthForms();
    loadDashboard();

    const path = window.location.pathname;
    const token = localStorage.getItem(tokenKey);

    if ((path === '/dashboard' || path === '/user-dashboard') && !token) {
        window.location.href = '/login';
    }

    if (path === '/user-dashboard' && token) {
        api.get('/auth/me')
            .then(({ data: user }) => {
                if (user.role === 'admin') {
                    window.location.href = '/dashboard';
                }
            })
            .catch(() => {
                localStorage.removeItem(tokenKey);
                window.location.href = '/login';
            });
    }

    attachQuickBooking();
});

function attachQuickBooking() {
    const form = byId('quick-booking-form');
    const message = byId('booking-message');
    if (!form) return;

    form.addEventListener('submit', async (e) => {
        e.preventDefault();
        const sessionId = form.session_id.value;
        const notes = form.notes.value;
        if (!sessionId) {
            message.textContent = 'Pilih sesi terlebih dahulu.';
            return;
        }

        try {
            await api.post('/bookings', { studio_session_id: sessionId, notes });
            message.textContent = 'Booking berhasil dikirim. Slot otomatis berkurang.';
            form.reset();
            await fetchPublicData();
        } catch (error) {
            const status = error.response?.status;
            if (status === 401) {
                message.textContent = 'Anda harus login untuk booking.';
                setTimeout(() => (window.location.href = '/login'), 800);
            } else {
                message.textContent =
                    error.response?.data?.message || 'Booking gagal. Pastikan slot masih tersedia.';
            }
        }
    });
}
