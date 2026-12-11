import assert from 'node:assert/strict';

const origin = new URL(process.argv[2] ?? 'http://127.0.0.1:3000').origin;

async function request(path, { cookie, form } = {}) {
    const headers = new Headers();
    if (cookie) headers.set('Cookie', cookie);
    if (form) headers.set('Origin', origin);
    return fetch(new URL(path, origin), {
        method: form ? 'POST' : 'GET',
        body: form ? new URLSearchParams(form) : undefined,
        headers,
        redirect: 'manual',
    });
}

async function login(role) {
    const password = process.env['DEMO_' + role.toUpperCase() + '_PASSWORD'];
    assert.ok(password, 'Isi kata sandi demo untuk ' + role);
    const response = await request('/masuk', {
        form: { username: 'demo-' + role, password },
    });
    assert.equal(response.status, 303);
    assert.equal(response.headers.get('location'), '/dasbor');
    const cookie = response.headers.get('set-cookie');
    assert.match(cookie ?? '', /;\s*HttpOnly/i);
    assert.match(cookie ?? '', /;\s*SameSite=Lax/i);
    if (origin.startsWith('https:')) assert.match(cookie, /;\s*Secure/i);
    return cookie.split(';')[0];
}

async function uatLogin() {
    const loginPage = await request('/masuk');
    assert.equal(loginPage.status, 200);
    assert.match(await loginPage.text(), /autocomplete="current-password"/);

    const adminCookie = await login('admin');
    const dashboard = await request('/dasbor', { cookie: adminCookie });
    assert.equal(dashboard.status, 200);
    assert.match(await dashboard.text(), /Kelola akun/);
    const accounts = await request('/akun', { cookie: adminCookie });
    assert.equal(accounts.status, 200);
    assert.match(await accounts.text(), /demo-penilai/);

    const logout = await request('/keluar', { cookie: adminCookie, form: {} });
    assert.equal(logout.status, 303);
    assert.match(logout.headers.get('set-cookie') ?? '', /Max-Age=0/i);
    const afterLogout = await request('/dasbor', { cookie: adminCookie });
    assert.equal(afterLogout.status, 303);
    assert.equal(afterLogout.headers.get('location'), '/masuk');
    console.log('UAT F-01.1 lulus: Admin masuk, buka dasbor dan akun, lalu keluar.');
}

async function uatAuthorization() {
    const protectedPage = await request('/akun');
    assert.equal(protectedPage.status, 303);
    assert.equal(protectedPage.headers.get('location'), '/masuk');

    const form = {
        username: 'demo-pimpinan',
        name: 'Demo Pimpinan',
        role: 'pimpinan',
        password: 'validasi-akses-saja',
    };
    assert.equal((await request('/akun/baru', { form })).status, 401);
    for (const role of ['penilai', 'pimpinan']) {
        const cookie = await login(role);
        const dashboard = await request('/dasbor', { cookie });
        assert.equal(dashboard.status, 200);
        assert.doesNotMatch(await dashboard.text(), /Kelola akun/);
        assert.equal((await request('/akun', { cookie })).status, 403);
        assert.equal((await request('/akun/baru', { cookie, form })).status, 403);
        assert.equal((await request('/keluar', { cookie, form: {} })).status, 303);
    }
    console.log('UAT F-01.2 lulus: akses tanpa sesi, Penilai, dan Pimpinan ditolak sesuai peran.');
}

await uatLogin();
await uatAuthorization();
