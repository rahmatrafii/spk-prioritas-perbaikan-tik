// Jalankan hanya pada server lokal dengan database uji dan akun demo.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { test } from 'node:test';

const origin = new URL(process.argv[2] ?? 'http://127.0.0.1:3000').origin;
const database = process.env.F03_TEST_DATABASE_URL;
assert.ok(database, 'Isi F03_TEST_DATABASE_URL untuk database uji yang sama dengan server.');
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

const [admin, evaluator, leader] = await Promise.all(['admin', 'penilai', 'pimpinan'].map(login));
const root = '/kriteria';
const token = randomBytes(6).toString('hex').toUpperCase();
const current = () => sql("SELECT id FROM versi_kriteria WHERE status='aktif'");
const original = current();
assert.match(original, /^\d+$/);
assert.equal(sql('SELECT nomor FROM versi_kriteria WHERE id=' + original), '9001', 'Gunakan seed demo aktif 9001.');
const originalConfig = () => sql(`SELECT c.id,c.nama_tampil,c.jenis,c.bobot,s.id,s.label,s.nilai_numerik
    FROM konfigurasi_kriteria c JOIN skala_penilaian s ON s.konfigurasi_id=c.id
    WHERE c.versi_id=${original} ORDER BY c.urutan,s.id`);
const initial = originalConfig();
const create = async (name, source = '') => {
    const nama = token + name;
    await request(admin, root, { nama, sumber: source }, 303);
    const id = sql("SELECT id FROM versi_kriteria WHERE nama='" + nama + "'");
    assert.match(id, /^\d+$/);
    return id;
};
const input = (changes = {}, scales = [['R','Ringan','1'],['B','Berat','2.5']]) => [
    ...Object.entries({ kode: 'UJI-' + token, nama: 'Contoh sintetis', jenis: 'benefit', bobot: '2', urutan: '1', ...changes }),
    ...scales.flatMap(([code,label,value]) => [['kode_skala',code],['label',label],['nilai',value]]),
];
const post = (path, form, status = 303) => request(admin, root + '/' + path, form, status);
const itemId = id => sql('SELECT id FROM konfigurasi_kriteria WHERE urutan=1 AND versi_id=' + id);
const restore = id => sql(`BEGIN; UPDATE versi_kriteria SET status='nonaktif' WHERE status='aktif' AND id=${id};
    UPDATE versi_kriteria SET status='aktif' WHERE id=${original} AND status='nonaktif'; COMMIT;`);

test('F-03 · akses baca hanya versi aktif dan mutasi hanya Admin', async () => {
    const id = await create('AKSES');
    assert.equal((await request(null, root, null, 303)).headers.get('location'), '/masuk');
    await request(null, root, { nama: token }, 401);
    await request(admin, root, { nama: token }, 403, 'http://localhost:9');
    for (const user of [evaluator, leader]) {
        const html = await page(user, root);
        assert.ok(!html.includes(token) && html.includes('UJI-KERUSAKAN') && html.includes('Sangat tinggi'));
        await request(user, root + '/' + id, null, 403);
        await request(user, root + '/' + id + '/butir', null, 403);
        await request(user, root, { nama: token }, 403);
        for (const suffix of ['', '/butir', '/hapus', '/aktifkan']) {
            await request(user, root + '/' + id + suffix, { nama: token }, 403);
        }
    }
    await post(id + '/hapus', {});
});

test('F-03 · buat, ubah, validasi, dan hapus draf kosong dan isinya', async () => {
    const id = await create('EDIT');
    const path = id + '/butir';
    assert.equal(itemId(id), '');
    await post(id + '/aktifkan', {}, 422);
    await post(id, { nama: '  ' }, 422);
    await post(id, { nama: 'Revisi ' + token });
    for (const bobot of ['0', '-1', 'NaN', 'Infinity', '1e999']) await post(path, input({ bobot }), 422);
    for (const changes of [{ jenis:'lain' }, { urutan:'0' }, { nama:' ' }]) await post(path, input(changes), 422);
    for (const scales of [[['A','Satu','1']], [['A','Satu','1'],['A','Dua','2']],
        [['A','Satu','1'],['B','Dua','0']], [['A','Satu','1'],['B','Dua','NaN']]]) {
        await post(path, input({}, scales), 422);
    }
    await post(path, input());
    const cid = itemId(id);
    assert.match(cid, /^\d+$/);
    const codeError = await post(path, input({ urutan: '2' }), 409);
    assert.match(await codeError.text(), /<input[^>]*id="kode"[^>]*autofocus/);
    const orderError = await post(path, input({ kode: 'LAI-' + token }), 409);
    assert.match(await orderError.text(), /<input[^>]*id="urutan"[^>]*autofocus/);
    const add = await post(path, [...input(), ['aksi', 'tambah']], 200);
    assert.match(await add.text(), /<input[^>]*id="kode-2"[^>]*autofocus/);
    await post(path + '/' + cid, input({ jenis:'cost', bobot:'3,25', urutan:'2' }));
    assert.equal(sql('SELECT jenis,bobot,urutan FROM konfigurasi_kriteria WHERE id=' + cid), 'cost|3.25|2');
    const detail = await page(admin, root + '/' + id);
    for (const term of ['Revisi ' + token, 'Contoh sintetis', 'Berat', '2.5']) assert.ok(detail.includes(term));
    await post(path + '/' + cid + '/hapus', {});
    assert.equal(sql('SELECT count(*) FROM skala_penilaian WHERE konfigurasi_id=' + cid), '0');
    await post(id + '/hapus', {});
    assert.equal(sql('SELECT count(*) FROM versi_kriteria WHERE id=' + id), '0');
});

test('F-03 · aktivasi memeriksa ulang bobot, skala dan draf yang dirujuk', async () => {
    const id = await create('VALID', original);
    const cid = itemId(id);
    assert.match(cid, /^\d+$/);
    try {
        sql("UPDATE konfigurasi_kriteria SET bobot='NaN' WHERE id=" + cid);
        await post(id + '/aktifkan', {}, 422);
        sql(`UPDATE konfigurasi_kriteria SET bobot=3 WHERE id=${cid};
            UPDATE skala_penilaian SET nilai_numerik='Infinity' WHERE konfigurasi_id=${cid};`);
        await post(id + '/aktifkan', {}, 422);
        sql(`DELETE FROM skala_penilaian WHERE konfigurasi_id=${cid};`);
        await post(id + '/aktifkan', {}, 422);
        assert.equal(current(), original);
        sql(`INSERT INTO penilaian(perangkat_id,versi_id,pengguna_id)
             SELECT perangkat_id,${id},pengguna_id FROM penilaian WHERE versi_id=${original} LIMIT 1`);
        await post(id + '/hapus', {}, 409);
        await post(id, { nama:'Tidak boleh' }, 409);
        await post(id + '/butir/' + cid, input(), 409);
    } finally {
        restore(id);
        sql("DELETE FROM penilaian WHERE versi_id=" + id + " AND status='draft'");
    }
    await post(id + '/hapus', {});
});

test('F-03 · salin, aktifkan, dan buktikan riwayat tidak berubah', async () => {
    const id = await create('SALIN', original);
    const cid = itemId(id);
    assert.match(cid, /^\d+$/);
    await post(id + '/butir/' + itemId(original), input(), 404);
    await post(id + '/butir/' + cid, input({ bobot:'4', kode:'UJI-KERUSAKAN' }));
    try {
        await post(id + '/aktifkan', {});
        assert.equal(current(), id);
        assert.equal(originalConfig(), initial);
        assert.ok((await page(evaluator, root)).includes(token + 'SALIN'));
        assert.ok((await page(admin, root + '/' + original)).includes('Kerusakan uji sintesis'));
        await request(leader, root + '/' + original, null, 403);
        for (const locked of [original, id]) {
            await post(locked, { nama:'x' }, 409);
            await post(locked + '/aktifkan', {}, 409);
            await post(locked + '/hapus', {}, 409);
            await post(locked + '/butir/' + itemId(locked), input(), 409);
        }
    } finally {
        restore(id);
    }
});
