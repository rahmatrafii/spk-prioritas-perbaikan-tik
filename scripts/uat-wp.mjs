import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';

const origin = new URL(process.argv[2] ?? 'http://127.0.0.1:3000').origin;
const database = process.env.WP_TEST_DATABASE_URL;
assert.ok(database, 'Isi WP_TEST_DATABASE_URL dengan URL database uji khusus yang sudah di-seed.');

function sql(statement) {
    const process = spawnSync('psql', ['-X', '-At', '-v', 'ON_ERROR_STOP=1', '-d', database], {
        input: statement, encoding: 'utf8', env: { ...globalThis.process.env, PGCLIENTENCODING: 'UTF8' },
    });
    if (process.error) throw process.error;
    assert.equal(process.status, 0, process.stderr);
    return process.stdout.trim();
}

function request(path, { cookie, form, requestOrigin = origin } = {}) {
    const headers = new Headers();
    if (cookie) headers.set('Cookie', cookie);
    if (form) headers.set('Origin', requestOrigin);
    return fetch(new URL(path, origin), { headers, redirect: 'manual', method: form ? 'POST' : 'GET', body: form });
}

async function login(role) {
    const password = process.env[`DEMO_${role.toUpperCase()}_PASSWORD`];
    assert.ok(password, `Isi kata sandi demo ${role}.`);
    const form = new URLSearchParams({ username: `demo-${role}`, password });
    const response = await request('/masuk', { form });
    assert.equal(response.status, 303);
    return response.headers.get('set-cookie').split(';')[0];
}

function selection(version, ...ids) {
    return new URLSearchParams([['versi', version], ...ids.map(id => ['penilaian', id])]);
}

function csvRows(csv) {
    const rows = [];
    let row = [];
    let consumed = 0;
    for (const token of csv.matchAll(/"((?:[^"]|"")*)"(,|\r\n)/g)) {
        assert.equal(token.index, consumed);
        consumed += token[0].length;
        row.push(token[1].replaceAll('""', '"'));
        if (token[2] === '\r\n') {
            rows.push(row);
            row = [];
        }
    }
    assert.equal(consumed, csv.length);
    assert.equal(row.length, 0);
    return rows;
}

function savedCounts() {
    return sql(`SELECT (SELECT count(*) FROM proses_wp), (SELECT count(*) FROM hasil_wp),
                      (SELECT count(*) FROM kriteria_proses_wp), (SELECT count(*) FROM nilai_hasil_wp);`);
}

const version = Number(sql("SELECT id FROM versi_kriteria WHERE nomor=9001 AND status='aktif';"));
assert.ok(version > 0, 'Jalankan buat-akun-demo pada database uji.');
const originalDevice = JSON.parse(sql(`SELECT json_build_object('name', nama, 'status', status)
    FROM perangkat WHERE kode='PC-UJI-001';`));
const [first, second] = sql(`SELECT DISTINCT ON (p.perangkat_id) p.id FROM penilaian p
    JOIN perangkat d ON d.id=p.perangkat_id WHERE p.versi_id=${version} AND p.status='final'
    AND d.kode IN ('PC-UJI-001', 'PC-UJI-002') ORDER BY p.perangkat_id, p.id;`).split(/\r?\n/).map(Number);
assert.ok(first > 0 && second > 0);

const admin = await login('admin');
const evaluator = await login('penilai');
const leader = await login('pimpinan');
const valid = selection(version, first, second);
for (const path of ['/hasil-wp', '/hasil-wp/hitung', '/hasil-wp/1', '/hasil-wp/1/cetak']) {
    const response = await request(path);
    assert.equal(response.status, 303);
    assert.equal(response.headers.get('location'), '/masuk');
}
assert.equal((await request('/hasil-wp/1/csv')).status, 401);
assert.equal((await request('/hasil-wp/hitung', { form: valid })).status, 401);
assert.equal((await request('/hasil-wp/hitung', { cookie: leader })).status, 403);
assert.equal((await request('/hasil-wp/hitung', { cookie: leader, form: valid })).status, 403);
assert.equal((await request('/hasil-wp/hitung', { cookie: admin, form: valid, requestOrigin: 'http://localhost:9' })).status, 403);
const picker = await request(`/hasil-wp/hitung?versi=${version}`, { cookie: evaluator });
assert.equal(picker.status, 200);
assert.match(await picker.text(), /Penilaian final lengkap/);

function copyAssessment(id, status, versionSelect = 'versi_id') {
    return Number(sql(`INSERT INTO penilaian(perangkat_id, versi_id, pengguna_id, status, referensi)
        SELECT perangkat_id, ${versionSelect}, pengguna_id, '${status}', 'UAT WP sementara' FROM penilaian WHERE id=${id}
        RETURNING id;`).split(/\r?\n/)[0]);
}

const newVersion = Number(sql(`INSERT INTO versi_kriteria(nama, nomor, dibuat_oleh)
    SELECT 'UAT WP versi berikutnya', (SELECT max(nomor)+1 FROM versi_kriteria), dibuat_oleh
    FROM versi_kriteria WHERE id=${version} RETURNING id;`).split(/\r?\n/)[0]);
sql(`INSERT INTO konfigurasi_kriteria(versi_id, kriteria_id, nama_tampil, jenis, bobot, urutan)
    SELECT ${newVersion}, kriteria_id, nama_tampil, jenis, bobot+1, urutan FROM konfigurasi_kriteria WHERE versi_id=${version};
    INSERT INTO skala_penilaian(konfigurasi_id, kode, label, nilai_numerik)
    SELECT next.id, s.kode, s.label, s.nilai_numerik FROM skala_penilaian s
    JOIN konfigurasi_kriteria old ON old.id=s.konfigurasi_id JOIN konfigurasi_kriteria next
    ON next.kriteria_id=old.kriteria_id AND next.versi_id=${newVersion} WHERE old.versi_id=${version};`);
const draft = copyAssessment(second, 'draft');
const duplicateDevice = copyAssessment(first, 'final');
const incomplete = copyAssessment(second, 'final');
const mixed = copyAssessment(second, 'final', newVersion);
const scale = Number(sql(`SELECT n.skala_id FROM nilai_penilaian n JOIN konfigurasi_kriteria c ON c.id=n.konfigurasi_id
    WHERE n.penilaian_id=${second} AND c.urutan=3;`));
const originalScale = sql(`SELECT nilai_numerik::text FROM skala_penilaian WHERE id=${scale};`);

try {
    const counts = savedCounts();
    const invalid = [
        [[first], /minimal dua/],
        [[first, first], /satu kali/],
        [[first, duplicateDevice], /lebih dari sekali/],
        [[first, draft], /masih draf/],
        [[first, incomplete], /satu nilai untuk setiap kriteria/],
        [[first, mixed], /versi kriteria yang dipilih/],
        [[first, '9223372036854775807'], /tidak ditemukan/],
    ];
    for (const [ids, message] of invalid) {
        const response = await request('/hasil-wp/hitung', { cookie: evaluator, form: selection(version, ...ids) });
        assert.equal(response.status, 422);
        assert.match(await response.text(), message);
    }
    try {
        sql(`UPDATE skala_penilaian SET nilai_numerik='NaN' WHERE id=${scale};`);
        const response = await request('/hasil-wp/hitung', { cookie: evaluator, form: valid });
        assert.equal(response.status, 422);
        assert.match(await response.text(), /positif dan terhingga/);
    } finally {
        sql(`UPDATE skala_penilaian SET nilai_numerik='${originalScale}'::numeric WHERE id=${scale};`);
    }
    assert.equal(savedCounts(), counts);
    console.log('F-05 lulus: input tidak sah dan akses ditolak tanpa menyimpan proses.');

    sql(`CREATE FUNCTION uat_wp_gagalkan_nilai() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN
        IF EXISTS (SELECT 1 FROM hasil_wp WHERE id=NEW.hasil_id AND perangkat_kode='PC-UJI-002') THEN
            RAISE EXCEPTION 'UAT WP: simulasikan kegagalan penyimpanan';
        END IF;
        RETURN NEW;
    END $$;
    CREATE TRIGGER uat_wp_gagalkan_nilai BEFORE INSERT ON nilai_hasil_wp
        FOR EACH ROW EXECUTE FUNCTION uat_wp_gagalkan_nilai();`);
    try {
        const response = await request('/hasil-wp/hitung', { cookie: evaluator, form: valid });
        assert.equal(response.status, 500);
        assert.equal(savedCounts(), counts);
    } finally {
        sql('DROP TRIGGER uat_wp_gagalkan_nilai ON nilai_hasil_wp; DROP FUNCTION uat_wp_gagalkan_nilai();');
    }
    console.log('F-05 lulus: kegagalan pada tahap nilai mengembalikan seluruh transaksi.');

    const specialName = 'Komputer, "É"';
    sql(`UPDATE perangkat SET nama='${specialName}' WHERE kode='PC-UJI-001';`);
    const response = await request('/hasil-wp/hitung', { cookie: evaluator, form: valid });
    assert.equal(response.status, 303);
    const url = response.headers.get('location');
    assert.match(url, /^\/hasil-wp\/\d+$/);
    const processId = Number(url.split('/').at(-1));

    const open = await request(url, { cookie: leader });
    assert.equal(open.status, 200);
    const detail = await open.text();
    const visibleDetail = detail.replace(/<!--.*?-->|<!>/gs, '');
    assert.match(detail, /Belum dikategorikan/);
    const download = await request(`${url}/csv`, { cookie: leader });
    assert.equal(download.status, 200);
    assert.match(download.headers.get('content-type'), /text\/csv; charset=utf-8/);
    assert.equal(download.headers.get('content-disposition'), `attachment; filename="hasil-wp-${processId}.csv"`);
    const csv = await download.text();
    const [header, ...rows] = csvRows(csv);
    const scores = [1 ** (-3 / 8) * 2 ** (-2 / 8) * 4 ** (3 / 8), 3 ** (-3 / 8) * 2 ** (-2 / 8) * 5 ** (3 / 8)];
    const total = scores[0] + scores[1];
    assert.equal(rows.length, 2);
    for (const [index, cells] of rows.entries()) {
        assert.equal(cells.length, header.length);
        const row = Object.fromEntries(header.map((column, columnIndex) => [column, cells[columnIndex]]));
        assert.equal(row.proses_id, String(processId));
        assert.equal(row.versi_nomor, '9001');
        assert.equal(row.peringkat, String(index + 1));
        assert.equal(row.perangkat_kode, `PC-UJI-00${index + 1}`);
        assert.equal(row.S, scores[index].toFixed(6));
        assert.equal(row.V, (scores[index] / total).toFixed(6));
        assert.equal(row['nilai UJI-DAMPAK'], String(4 + index));
        assert.match(visibleDetail, new RegExp(`S ${row.S}.*V ${row.V}`, 's'));
    }
    assert.equal(rows[0][header.indexOf('perangkat_nama')], specialName);

    const archive = await request(`/lokasi-perangkat/perangkat/${rows[0][header.indexOf('perangkat_id')]}/arsip`, { cookie: admin, form: new URLSearchParams() });
    assert.equal(archive.status, 303);
    // F-03 mengunci draf yang masih dirujuk oleh penilaian uji versi campuran.
    const locked = await request(`/kriteria/${newVersion}/aktifkan`, { cookie: admin, form: new URLSearchParams() });
    assert.equal(locked.status, 409);
    sql(`DELETE FROM penilaian WHERE id=${mixed} AND versi_id=${newVersion};`);
    const activate = await request(`/kriteria/${newVersion}/aktifkan`, { cookie: admin, form: new URLSearchParams() });
    assert.equal(activate.status, 303);
    sql("UPDATE perangkat SET nama='Nama setelah pengarsipan' WHERE kode='PC-UJI-001';");
    assert.equal(await (await request(url, { cookie: leader })).text(), detail);
    assert.equal(await (await request(`${url}/csv`, { cookie: leader })).text(), csv);
    const print = await request(`${url}/cetak`, { cookie: leader });
    assert.equal(print.status, 200);
    assert.match(await print.text(), /Peringkat perangkat.*Bobot kriteria.*Nilai penilaian/s);
    sql(`UPDATE hasil_wp SET kategori='Tinggi' WHERE proses_id=${processId} AND peringkat=1;`);
    try {
        const labeledDetail = await (await request(url, { cookie: leader })).text();
        assert.match(labeledDetail.replace(/<!--.*?-->|<!>/gs, ''), /<td>Tinggi<\/td>/);
        const labeled = csvRows(await (await request(`${url}/csv`, { cookie: leader })).text());
        assert.equal(labeled[1][header.indexOf('kategori')], 'Tinggi');
    } finally {
        sql(`UPDATE hasil_wp SET kategori=NULL WHERE proses_id=${processId};`);
    }

    console.log(`F-05–F-06 lulus: rincian, CSV dan tampilan cetak HTTP cocok untuk ${origin}${url}.`);
    console.log('Uji ini mencakup HTML cetak. Periksa pratinjau dan keyboard di browser.');
} finally {
    sql(`DELETE FROM penilaian WHERE id IN (${draft}, ${duplicateDevice}, ${incomplete}, ${mixed});
        DELETE FROM versi_kriteria WHERE id=${newVersion};
        UPDATE versi_kriteria SET status='aktif' WHERE id=${version};
        UPDATE perangkat SET nama='${originalDevice.name.replaceAll("'", "''")}',
            status='${originalDevice.status}' WHERE kode='PC-UJI-001';`);
}
