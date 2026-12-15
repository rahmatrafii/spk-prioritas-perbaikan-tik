// Jalankan hanya pada server lokal dengan database uji dan akun demo.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';

const origin = new URL(process.argv[2] ?? 'http://127.0.0.1:3000').origin;
const database = process.env.ML_TEST_DATABASE_URL;
assert.ok(database, 'Isi ML_TEST_DATABASE_URL untuk database uji yang sama dengan server.');
for (const url of [origin, database]) {
    assert.ok(['127.0.0.1', 'localhost', '[::1]'].includes(new URL(url).hostname), 'Khusus uji lokal.');
}
export function sql(statement) {
    return execFileSync('psql', ['-XAt', '-v', 'ON_ERROR_STOP=1', '-d', database], {
        input: statement,
        encoding: 'utf8',
        env: { ...process.env, PGCLIENTENCODING: 'UTF8' },
    }).trim();
}
export async function request(cookie, path, form, expected, source = origin) {
    const headers = new Headers();
    if (cookie) headers.set('Cookie', cookie);
    if (form) headers.set('Origin', source);
    const response = await fetch(origin + path, {
        headers,
        redirect: 'manual',
        method: form ? 'POST' : 'GET',
        body: form ? new URLSearchParams(form) : undefined,
    });
    assert.equal(response.status, expected, path + ' HTTP ' + response.status);
    return response;
}
export async function page(cookie, path) {
    return (await (await request(cookie, path, null, 200)).text()).replace(/<!--.*?-->|<!>/gs, '');
}
async function login(role) {
    const password = process.env['DEMO_' + role.toUpperCase() + '_PASSWORD'];
    assert.ok(password, 'Isi kata sandi demo ' + role);
    const r = await request(null, '/masuk', { username: 'demo-' + role, password }, 303);
    return r.headers.get('set-cookie').split(';')[0];
}

assert.equal(sql('SELECT current_database()'), 'spkml', 'Khusus database uji sementara spkml.');
export const [admin, evaluator, leader] = await Promise.all(['admin', 'penilai', 'pimpinan'].map(login));
