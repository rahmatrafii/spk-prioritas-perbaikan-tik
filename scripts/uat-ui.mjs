// Jalankan dengan server dan akun demo lokal. Tidak mengubah data operasional.
import assert from 'node:assert/strict';

const origin = new URL(process.argv[2] ?? 'http://127.0.0.1:3000');
assert.ok(['127.0.0.1', 'localhost', '[::1]'].includes(origin.hostname));
const modules = ['/dasbor', '/kriteria', '/hasil-wp', '/prediksi', '/evaluasi'];
for (const role of ['admin', 'penilai', 'pimpinan']) {
    const password = process.env['DEMO_' + role.toUpperCase() + '_PASSWORD'];
    assert.ok(password);
    const login = await fetch(new URL('/masuk', origin), {
        method: 'POST',
        redirect: 'manual',
        headers: { Origin: origin.origin },
        body: new URLSearchParams({ username: 'demo-' + role, password }),
    });
    assert.equal(login.status, 303);
    const cookie = login.headers.get('set-cookie').split(';')[0];
    const pages = [...modules];
    if (role !== 'pimpinan') pages.push('/lokasi-perangkat', '/penilaian');
    if (role === 'admin') pages.push('/akun');
    for (const path of pages) {
        const r = await fetch(new URL(path, origin), { headers: { cookie }, redirect: 'manual' });
        assert.equal(r.status, 200, path);
        const html = (await r.text()).replace(/<!--.*?-->|<!>/gs, '');
        const menu = html.match(/<nav\b[^>]*aria-label="Menu utama"[^>]*>(.*?)<\/nav>/s)?.[1];
        assert.ok(menu, role + ' ' + path + ' harus memiliki menu utama');
        const links = [...menu.matchAll(/<a\b[^>]*href="([^"]+)"[^>]*>/g)];
        assert.deepEqual(links.map(([, href]) => href).sort(), [...pages].sort());
        assert.deepEqual(
            links.filter(([a]) => a.includes('aria-current="page"')).map((m) => m[1]),
            [path],
        );
        assert.equal((menu.match(/<svg/g) ?? []).length, pages.length);
        assert.ok(html.includes('action="/keluar"'));
        if (path === '/dasbor') {
            assert.equal(html.includes('Cari kode perangkat'), role !== 'pimpinan');
            for (const title of ['Aktivitas WP', 'Prioritas perbaikan', 'Riwayat WP', 'Model prediksi']) {
                assert.ok(html.includes(title), title);
            }
            assert.equal(html.includes('Perangkat aktif'), role !== 'pimpinan');
            assert.equal(html.match(/<article class="metric/g)?.length, 3);
        }
    }
    console.log(role, pages.length, 'menu dan akses sesuai.');
}
