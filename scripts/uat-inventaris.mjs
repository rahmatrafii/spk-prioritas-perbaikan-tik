// Jalankan hanya pada server lokal dengan database uji dan akun demo.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { test } from 'node:test';

const origin = new URL(process.argv[2] ?? 'http://127.0.0.1:3000').origin;
const database = process.env.F02_TEST_DATABASE_URL;
assert.ok(database, 'Isi F02_TEST_DATABASE_URL untuk database uji yang sama dengan server.');
for (const url of [origin, database]) {
    assert.ok(['127.0.0.1', 'localhost', '[::1]'].includes(new URL(url).hostname), 'Khusus uji lokal.');
}
function sql(statement) {
    return execFileSync('psql', ['-XAt', '-v', 'ON_ERROR_STOP=1', '-d', database], {
        input: statement, encoding: 'utf8', env: { ...process.env, PGCLIENTENCODING: 'UTF8' },
    }).trim();
}
async function request(cookie, path, form, expected, source = origin) {
    const headers = new Headers();
    if (cookie) headers.set('Cookie', cookie);
    if (form) headers.set('Origin', source);
    const response = await fetch(origin + path, {
        headers, redirect: 'manual', method: form ? 'POST' : 'GET',
        body: form ? new URLSearchParams(form) : undefined,
    });
    assert.equal(response.status, expected, path + ' HTTP ' + response.status);
    return response;
}
async function page(cookie, path) {
    return (await (await request(cookie, path, null, 200)).text()).replace(/<!--.*?-->|<!>/gs, '');
}
async function login(role) {
    const password = process.env['DEMO_' + role.toUpperCase() + '_PASSWORD'];
    assert.ok(password, 'Isi kata sandi demo ' + role);
    const r = await request(null, '/masuk', { username: 'demo-' + role, password }, 303);
    return r.headers.get('set-cookie').split(';')[0];
}

const root = '/lokasi-perangkat';
const locations = root + '/lokasi';
const devices = root + '/perangkat';
const [admin, evaluator, leader] = await Promise.all(['admin', 'penilai', 'pimpinan'].map(login));
const token = randomBytes(5).toString('hex').toUpperCase();
const loc = { kode: 'LAB-' + token, nama: 'Lab ' + token, tipe: 'lab' };
await request(admin, locations, loc, 303);
const lid = sql("SELECT id FROM lokasi WHERE kode='" + loc.kode + "'");
const classroom = sql("SELECT id FROM lokasi WHERE tipe='kelas' AND aktif ORDER BY id LIMIT 1");
const version = sql("SELECT id FROM versi_kriteria WHERE status='aktif'");
for (const id of [lid, classroom, version]) assert.match(id, /^\d+$/);
const device = { kode: 'PC_' + token, nama: 'Desktop uji', lokasi_id: lid, jenis: 'Komputer' };
await request(evaluator, devices, device, 303);
const did = sql("SELECT id FROM perangkat WHERE kode='" + device.kode + "'");
assert.match(did, /^\d+$/);
const edit = devices + '/' + did;
const history = edit + '/riwayat';

test('F-02 · sesi, peran, dan asal permintaan', async () => {
    assert.equal((await request(null, root, null, 303)).headers.get('location'), '/masuk');
    await request(null, devices, device, 401);
    for (const path of [root, edit, history]) await request(leader, path, null, 403);
    await request(leader, devices, device, 403);
    await request(leader, edit, device, 403);
    await request(leader, edit + '/arsip', {}, 403);
    await request(evaluator, locations, loc, 403);
    await request(evaluator, locations + '/' + lid, null, 403);
    await request(evaluator, locations + '/' + lid, loc, 403);
    await request(evaluator, edit, device, 403, 'http://localhost:9');
    const html = await page(evaluator, root);
    assert.match(html, /Tambah perangkat/);
    assert.doesNotMatch(html, /Tambah lokasi/);
    assert.match(await page(evaluator, devices), /Kode inventaris/);
});

test('F-02 · pencarian kode literal dan lokasi tetap terpilih', async () => {
    const other = { ...device, kode: 'PC-' + token };
    await request(admin, devices, other, 303);
    const html = await page(evaluator, root + '?kode=' + device.kode.toLowerCase() + '&lokasi=' + lid);
    assert.ok(html.includes(device.kode) && !html.includes(other.kode));
    assert.match(html, new RegExp('<option[^>]*value="' + lid + '"[^>]*selected'));
    const empty = await page(admin, root + '?kode=' + token + '&lokasi=' + classroom);
    assert.ok(!empty.includes(device.kode) && !empty.includes(other.kode));
    assert.match(empty, /tidak ditemukan|tidak menemukan/i);
});

test('F-02 · kode unik, nama wajib dan lokasi sah pada tambah maupun ubah', async () => {
    const duplicate = await request(admin, devices, { ...device, kode: ' ' + device.kode.toLowerCase() + ' ' }, 409);
    const html = await duplicate.text();
    assert.ok(html.includes('sudah digunakan') && html.includes('Desktop uji'));
    await request(admin, locations, loc, 409);
    await request(admin, locations, { ...loc, nama: '  ' }, 422);
    await request(admin, locations, { ...loc, tipe: 'lain' }, 422);
    for (const path of [devices, edit]) {
        await request(evaluator, path, { ...device, nama: '  ' }, 422);
        await request(evaluator, path, { ...device, kode: 'X&Y' }, 422);
        await request(evaluator, path, { ...device, lokasi_id: 0 }, 422);
    }
    await request(admin, edit, { ...device, kode: 'PC-' + token }, 409);
    assert.equal(sql('SELECT kode FROM perangkat WHERE id=' + did), device.kode);
});

test('F-02 · Admin mengubah lokasi, kedua peran mengubah perangkat tanpa mengganti ID', async () => {
    await request(admin, locations + '/' + lid, { ...loc, nama: 'Ruang ' + token, tipe: 'kelas' }, 303);
    assert.ok((await page(evaluator, edit)).includes('Ruang ' + token));
    await request(evaluator, edit, { ...device, kode: 'NEW-' + token, lokasi_id: classroom }, 303);
    assert.ok((await page(admin, root + '?lokasi=' + classroom)).includes('NEW-' + token));
    await request(admin, edit, { ...device, nama: 'Desktop baru' }, 303);
    assert.equal(sql('SELECT nama,jenis,lokasi_id FROM perangkat WHERE id=' + did), 'Desktop baru|Komputer|' + lid);
});

test('F-02 · arsip mempertahankan riwayat dan menolak form lama', async () => {
    const draft = { perangkat_id: did, versi_id: version, referensi: 'UAT ' + token };
    await request(evaluator, '/penilaian', draft, 303);
    await request(evaluator, edit + '/arsip', {}, 303);
    await request(evaluator, '/penilaian', draft, 422);
    await request(admin, edit, device, 409);
    assert.equal(sql('SELECT count(*) FROM penilaian WHERE perangkat_id=' + did), '1');
    assert.ok((await page(admin, history)).includes(draft.referensi));
    assert.ok((await page(evaluator, history)).includes(draft.referensi));
    assert.ok(!(await page(evaluator, '/penilaian')).includes('value="' + did + '">' + device.kode));
    assert.match(await page(evaluator, root + '?kode=' + device.kode), /arsip/i);
});
