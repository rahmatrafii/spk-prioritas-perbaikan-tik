import assert from 'node:assert/strict';
import { randomBytes } from 'node:crypto';
import { admin, evaluator, leader, page, request, sql } from './dukungan-ml.mjs';

const token = randomBytes(4).toString('hex');
const demo = sql('SELECT id FROM versi_kriteria WHERE nomor=9001');
const copy = await request(admin, '/kriteria', { nama: 'Uji teknis ' + token, sumber: demo }, 303);
const version = copy.headers.get('location').split('/').at(-1);
assert.match(version, /^\d+$/);
for (const i of [4, 5]) {
    await request(
        admin,
        '/kriteria/' + version + '/butir',
        [
            ['kode', 'UJI-' + token + i],
            ['nama', 'Uji ' + i],
            ['jenis', 'benefit'],
            ['urutan', i],
            ['bobot', 1],
            ['kode_skala', 'A'],
            ['label', 'A'],
            ['nilai', 1],
            ['kode_skala', 'B'],
            ['label', 'B'],
            ['nilai', 2],
        ],
        303,
    );
}
await request(admin, '/kriteria/' + version + '/aktifkan', {}, 303);
assert.ok((await page(leader, '/prediksi')).includes('Belum ada model aktif'));
await request(admin, '/prediksi', {}, 409);
// Fixture sementara untuk menguji batas jumlah data. Tidak digunakan untuk laporan lapangan.
sql(`INSERT INTO perangkat(kode,nama,lokasi_id)
    SELECT 'UJI-${token}-'||i,'Fixture UAT', (SELECT min(id) FROM lokasi) FROM generate_series(1,60) i;
    INSERT INTO penilaian(perangkat_id,versi_id,pengguna_id,status,referensi)
    SELECT id,${version},(SELECT id FROM pengguna WHERE username='demo-penilai'),'final','Fixture ${token}'
    FROM perangkat WHERE kode LIKE 'UJI-${token}-%';
    INSERT INTO nilai_penilaian(penilaian_id,konfigurasi_id,skala_id)
    SELECT p.id,c.id,(SELECT s.id FROM skala_penilaian s WHERE s.konfigurasi_id=c.id
        ORDER BY s.id OFFSET (CASE WHEN p.id % 2 = 0 AND c.urutan=1 THEN 4 ELSE 0 END) LIMIT 1)
    FROM penilaian p JOIN konfigurasi_kriteria c ON c.versi_id=p.versi_id WHERE p.versi_id=${version};`);
const ids = sql('SELECT id FROM penilaian WHERE versi_id=' + version + ' ORDER BY id').split(/\r?\n/);
assert.equal(ids.length, 60);
const run = async (n) =>
    (
        await request(
            evaluator,
            '/hasil-wp/hitung',
            [['versi', version], ...ids.slice(0, n).map((id) => ['penilaian', id])],
            303,
        )
    ).headers.get('location');
const small = await run(2);
const params = { batas: '0 = Uji A\n1 = Uji B', dasar: 'Fixture saja ' + token };
await request(null, small + '/label', null, 303);
for (const actor of [leader, evaluator]) {
    await request(actor, small + '/label', null, 403);
    await request(actor, small + '/label', params, 403);
    await request(actor, small + '/dataset', {}, 403);
}
await request(admin, small + '/dataset', { izin: 'ya' }, 422);
await request(admin, small + '/label', { ...params, batas: '0=A\n0=B' }, 422);
await request(admin, small + '/label', params, 303);
const rule = sql('SELECT id FROM aturan_label WHERE versi_id=' + version);
assert.match(rule, /^\d+$/);
const permit = { izin: 'ya', aturan: rule };
await request(admin, small + '/dataset', permit, 422);
const full = await run(60);
const processId = full.split('/').at(-1);
const csv = await page(leader, full + '/csv');
assert.match(csv, /aturan_label_id/);
assert.ok(csv.includes('Uji A') && csv.includes('Uji B'));
assert.equal(sql('SELECT count(*) FROM label_hasil_wp WHERE aturan_id=' + rule), '62');
await request(admin, full + '/dataset', { aturan: rule }, 422);
const ref = sql('SELECT referensi FROM penilaian WHERE id=' + ids[0]);
assert.match(ref, /^Fixture [a-f0-9]+$/);
sql("UPDATE penilaian SET referensi='' WHERE id=" + ids[0]);
try {
    await request(admin, full + '/dataset', permit, 422);
} finally {
    sql("UPDATE penilaian SET referensi='" + ref + "' WHERE id=" + ids[0]);
}
await request(admin, full + '/dataset', permit, 303);
await request(admin, full + '/dataset', permit, 303);
const dataset = sql('SELECT id FROM dataset_ml WHERE proses_id=' + processId);
assert.match(dataset, /^\d+$/);
const source = JSON.parse(sql('SELECT isi FROM dataset_ml WHERE id=' + dataset));
assert.equal(source.samples.length, 60);
assert.equal(source.features.length, 5);
assert.equal(source.samples[0].values.length, 5);
assert.equal(source.rule, Number(rule));
console.log('F-07 OK', { version, processId, rule, dataset });
