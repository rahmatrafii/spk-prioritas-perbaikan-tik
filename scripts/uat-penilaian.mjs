// Jalankan hanya pada server lokal dengan database uji dan akun demo.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { test } from 'node:test';

const origin = new URL(process.argv[2] ?? 'http://127.0.0.1:3000').origin;
const database = process.env.F04_TEST_DATABASE_URL;
assert.ok(database, 'Isi F04_TEST_DATABASE_URL untuk database uji yang sama dengan server.');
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
const root = '/penilaian';
const token = randomBytes(6).toString('hex');
const version = sql("SELECT id FROM versi_kriteria WHERE nomor=9001 AND status='aktif'");
const device = sql("SELECT id FROM perangkat WHERE kode='PC-UJI-002' AND status='aktif'");
assert.match(version, /^\d+$/, 'Gunakan versi demo aktif 9001.');
assert.match(device, /^\d+$/);
const scales = sql(`SELECT c.id,string_agg(s.id::text,',' ORDER BY s.nilai_numerik)
    FROM konfigurasi_kriteria c JOIN skala_penilaian s ON s.konfigurasi_id=c.id
    WHERE c.versi_id=${version} GROUP BY c.id,c.urutan ORDER BY c.urutan`)
    .split(/\r?\n/).map(row => row.split(/[|,]/));
assert.equal(scales.length, 3);
const form = (...values) => values.map((v,i) => ['c-' + scales[i][0], v ? scales[i][v] : '']);
const data = { perangkat_id:device, versi_id:version };
async function draft(name, user = evaluator) {
    const ref = token + name;
    await request(user, root, { ...data, referensi:ref }, 303);
    const id = sql("SELECT id FROM penilaian WHERE referensi='" + ref + "'");
    assert.match(id, /^\d+$/);
    return id;
}
const path = id => root + '/' + id;
const save = (id, fields, status = 303) => request(evaluator, path(id), fields, status);
const finish = (id, fields, status = 303) => request(evaluator, path(id) + '/final', fields, status);
const state = id => sql(`SELECT p.status,coalesce(string_agg(s.kode,',' ORDER BY c.urutan),'')
    FROM penilaian p LEFT JOIN nilai_penilaian n ON n.penilaian_id=p.id
    LEFT JOIN konfigurasi_kriteria c ON c.id=n.konfigurasi_id
    LEFT JOIN skala_penilaian s ON s.id=n.skala_id WHERE p.id=${id} GROUP BY p.status`);
async function entry(user, id) {
    const html = await page(user, root);
    const row = html.split('id="p' + id + '"')[1];
    assert.ok(row);
    return row.split('</li>')[0];
}

test('F-04 · tanggal pemeriksaan mengikuti catatan sumber atau hari WIB', async () => {
    const ref = token + 'date';
    const dated = { ...data, referensi:ref, tanggal_pemeriksaan:'2024-02-29' };
    await request(evaluator, root, dated, 303);
    const result = sql("SELECT id,to_char(tanggal_pemeriksaan,'DD-MM-YYYY') FROM penilaian WHERE referensi='" + ref + "'");
    const [id,date] = result.split('|');
    assert.equal(date, '29-02-2024');
    assert.ok((await entry(evaluator,id)).includes(date));
    for (const invalid of ['2025-02-29','2026-13-10','today','']) {
        await request(evaluator, root, { ...dated, tanggal_pemeriksaan:invalid }, 422);
    }
    const today = await draft('today');
    assert.equal(sql("SELECT tanggal_pemeriksaan=(dibuat_pada AT TIME ZONE 'Asia/Jakarta')::date FROM penilaian WHERE id=" + today), 't');
});

test('F-04 · simpan sebagian, buka kembali dan kosongkan pilihan', async () => {
    const id = await draft('partial');
    await save(id, form(1,0,4));
    assert.equal(state(id), 'draft|1,4');
    const row = await entry(evaluator, id);
    assert.ok(row.includes(token + 'partial'));
    assert.match(row, new RegExp('<option[^>]*value="' + scales[2][4] + '"[^>]*selected'));
    assert.ok(row.includes('formaction="' + path(id) + '/final"'));
    await save(id, form(0,2,0));
    assert.equal(state(id), 'draft|2');
    await save(id, form(0,0,0));
    assert.equal(state(id), 'draft|');
});

test('F-04 · finalisasi memakai nilai terbaru dan mengunci hasil', async () => {
    const id = await draft('final');
    await save(id, form(1,2,4));
    await finish(id, form(5,2,4));
    assert.equal(state(id), 'final|5,2,4');
    await save(id, form(1,1,1), 409);
    await finish(id, form(2,2,2), 409);
    assert.equal(state(id), 'final|5,2,4');
    assert.ok(!(await entry(evaluator, id)).includes('<form'));
});

test('F-04 · finalisasi tidak lengkap ditolak meski draf sebelumnya lengkap', async () => {
    const id = await draft('missing');
    await save(id, form(1,2,4));
    const r = await finish(id, form(5,0,3), 422);
    const html = await r.text();
    assert.match(html, /aria-invalid="true"/);
    assert.match(html, new RegExp('<option[^>]*value="' + scales[0][5] + '"[^>]*selected'));
    await finish(id, [], 422);
    await finish(id, form(5,2), 422);
    assert.equal(state(id), 'draft|1,2,4');
});

test('F-04 · skala silang, kolom asing, nilai rusak dan duplikat ditolak tanpa perubahan', async () => {
    const id = await draft('bad');
    await save(id, form(1,2,4));
    const key = form(1)[0][0];
    for (const fields of [
        [[key, scales[1][2]], ...form(1,2,4).slice(1)],
        [[key, 'teks']], [['c-999999999', '1']], [['lain', '1']], [...form(2,2,4), ...form(1)],
    ]) {
        await save(id, fields, 422);
        await finish(id, fields, 422);
        assert.equal(state(id), 'draft|1,2,4');
    }
});

test('F-04 · hak akses, asal permintaan dan draf milik pengguna lain', async () => {
    const id = await draft('access');
    await request(null, root, null, 303);
    await request(null, root, data, 401);
    await request(leader, root, null, 403);
    await request(leader, root, data, 403);
    await request(evaluator, root, data, 403, 'http://localhost:9');
    await request(evaluator, root, { ...data, referensi:'x'.repeat(201) }, 422);
    for (const suffix of ['', '/final']) {
        for (const actor of [admin, leader, null]) {
            await request(actor, path(id) + suffix, form(1,2,3), actor ? 403 : 401);
        }
        await request(evaluator, path(id) + suffix, form(1,2,3), 403, 'http://localhost:9');
    }
    assert.ok(!(await entry(admin,id)).includes('<form'));
    const own = await draft('admin', admin);
    assert.ok(!(await page(evaluator,root)).includes(token + 'admin'));
    await request(admin, path(own) + '/final', form(2,3,4), 303);
    assert.equal(state(own), 'final|2,3,4');
});

test('F-04 · tolak nilai dari versi berbeda dan pembuatan dengan versi draf', async () => {
    const id = await draft('version');
    const nama = token + 'copy';
    await request(admin, '/kriteria', { nama, sumber:version }, 303);
    const copy = sql("SELECT id FROM versi_kriteria WHERE nama='" + nama + "'");
    assert.match(copy, /^\d+$/);
    try {
        await request(evaluator, root, { ...data, versi_id:copy }, 422);
        const [cid,sid] = sql(`SELECT c.id,s.id FROM konfigurasi_kriteria c JOIN skala_penilaian s
            ON s.konfigurasi_id=c.id WHERE c.versi_id=${copy} ORDER BY c.urutan,s.id LIMIT 1`).split('|');
        await save(id, [['c-' + cid,sid]], 422);
        await finish(id, [['c-' + scales[0][0],sid], ...form(1,2,4).slice(1)], 422);
        assert.equal(state(id), 'draft|');
    } finally {
        await request(admin, '/kriteria/' + copy + '/hapus', {}, 303);
    }
});

test('F-04 · gagalkan penulisan lalu coba finalisasi dan simpan bersamaan', async () => {
    const id = await draft('race');
    await save(id, form(1,2,4));
    const trigger = 'uat_f04_' + token;
    sql(`CREATE FUNCTION ${trigger}() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN
        IF NEW.id=${id} AND NEW.status='final' THEN
            IF EXISTS (SELECT FROM nilai_penilaian WHERE penilaian_id=NEW.id AND skala_id=${scales[0][3]}) THEN
                RAISE EXCEPTION 'UAT F04 rollback';
            END IF;
            PERFORM pg_sleep(2);
        END IF;
        RETURN NEW;
    END $$;
    CREATE TRIGGER ${trigger} BEFORE UPDATE ON penilaian FOR EACH ROW EXECUTE FUNCTION ${trigger}();`);
    try {
        await finish(id, form(3,2,4), 500);
        assert.equal(state(id), 'draft|1,2,4');
        const final = finish(id, form(5,2,4));
        let waiting = false;
        for (let attempt=0; attempt<20; attempt++) {
            await new Promise(resolve => setTimeout(resolve, 50));
            if (sql("SELECT EXISTS(SELECT FROM pg_stat_activity WHERE datname=current_database() AND wait_event='PgSleep' AND query LIKE 'UPDATE penilaian%')") === 't') {
                waiting = true;
                break;
            }
        }
        await Promise.all([final, save(id, form(1,1,1), 409)]);
        assert.ok(waiting, 'Finalisasi harus masih berjalan saat penyimpanan dikirim.');
        assert.equal(state(id), 'final|5,2,4');
    } finally {
        sql(`DROP TRIGGER ${trigger} ON penilaian; DROP FUNCTION ${trigger}();`);
    }
});
