import { copyFile, readFile, writeFile } from 'node:fs/promises';
import { build, loadEnv } from 'vite';

const mode = 'vercel';
const { VITE_STUDIO_BACKEND_URL = '' } = loadEnv(mode, process.cwd(), 'VITE_');
const backendUrl = VITE_STUDIO_BACKEND_URL.trim();
let backendOrigin = '';
if (backendUrl) {
    const url = new URL(backendUrl);
    if (url.protocol !== 'https:' || url.href !== url.origin + '/') {
        throw new Error('VITE_STUDIO_BACKEND_URL must be an HTTPS origin without a path, such as https://studio-api.example.com.');
    }
    backendOrigin = url.origin;
}

await build({
    mode,
    define: {
        'import.meta.env.VITE_STUDIO_BACKEND_URL': JSON.stringify(backendOrigin),
    },
    build: {
        outDir: 'dist',
        rollupOptions: {
            output: {
                entryFileNames: 'assets/app.js',
                assetFileNames: 'assets/[name][extname]',
            },
        },
    },
});

const layout = await readFile('frontend/layout.html', 'utf8');
const homeTitle = 'starsaaStudio | Studio Foto Modern';
const year = String(new Date().getUTCFullYear());
const pages = [
    ['index', 'home', homeTitle],
    ['login', 'login', 'Login | starsaaStudio'],
    ['register', 'register', 'Register | starsaaStudio'],
    ['dashboard', 'dashboard', 'Dashboard | starsaaStudio'],
    ['user-dashboard', 'home', homeTitle],
];

const status = backendOrigin ? '' : (
    '<p role="status" class="mb-6 rounded-xl border border-white/10 bg-white/5 p-4 text-sm text-rose-100">' +
    'Login dan booking akan tersedia setelah server studio terhubung.</p>'
);

await Promise.all([
    ...pages.map(async ([route, template, title]) => {
        const content = await readFile(`frontend/${template}.html`, 'utf8');
        const html = layout
            .replace('{{title}}', () => title)
            .replace('{{year}}', () => year)
            .replace('{{content}}', () => status + content);
        await writeFile(`dist/${route}.html`, html);
    }),
    ...['favicon.ico', 'robots.txt'].map((filename) =>
        copyFile(`public/${filename}`, `dist/${filename}`)),
]);
