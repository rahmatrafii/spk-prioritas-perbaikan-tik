import assert from 'node:assert/strict';
import { admin, evaluator, leader, page, request, sql } from './dukungan-ml.mjs';
const dataset = sql('SELECT max(id) FROM dataset_ml');
assert.match(dataset, /^\d+$/);
const source = JSON.parse(sql('SELECT isi FROM dataset_ml WHERE id=' + dataset));
const runs = sql(
    'SELECT e.id FROM eksperimen_ml e JOIN pelatihan p ON p.id=e.pelatihan_id WHERE p.dataset_id=' +
        dataset +
        ' ORDER BY e.id DESC LIMIT 4',
).split(/\r?\n/);
assert.equal(runs.length, 4);
const splits = sql(
    "SELECT split,count(*),count(DISTINCT model),count(DISTINCT (evaluasi->'train')),count(DISTINCT (evaluasi->'test')),max(jsonb_array_length(evaluasi->'test')) FROM eksperimen_ml WHERE id IN (" +
        runs.join(',') +
        ') GROUP BY split ORDER BY split',
);
assert.deepEqual(splits.split(/\r?\n/), ['70|2|2|1|1|18', '80|2|2|1|1|12']);
const href = (id) => '/evaluasi/' + id;
const activate = (id) => href(id) + '/aktifkan';
const reason = { alasan: 'Khusus uji teknis.' };
const predict = '/prediksi';
assert.ok((await page(leader, '/evaluasi?dataset=' + dataset)).includes('Dataset #' + dataset));
const missing = await page(leader, '/evaluasi?dataset=0');
assert.ok(missing.includes('Tidak ada eksperimen') && !missing.includes('Dataset #' + dataset));
for (const url of [predict, '/evaluasi', href(runs[0])]) await request(null, url, null, 303);
await request(null, predict, {}, 401);
await request(null, activate(runs[0]), reason, 401);
await request(admin, activate(runs[0]), reason, 403, 'http://localhost:9');
await request(admin, activate(runs[0]), { alasan: ' ' }, 422);
for (const who of [evaluator, leader]) await request(who, activate(runs[0]), reason, 403);
const input = source.features.map((id) => [
    'c-' + id,
    sql('SELECT min(id) FROM skala_penilaian WHERE konfigurasi_id=' + id),
]);
let last;
for (const id of runs) {
    assert.match(await page(leader, href(id)), /Confusion matrix/);
    await request(admin, activate(id), reason, 303);
    const key = sql('SELECT id FROM model_klasifikasi WHERE aktif');
    assert.match(key, /^\d+$/);
    if (last) await request(admin, predict, last, 409);
    last = [['model', key], ...input];
    for (const who of [admin, evaluator, leader]) {
        assert.ok((await page(who, predict)).includes('Prediksi prioritas'));
        const html = await (await request(who, predict, last, 200)).text();
        assert.ok(
            html.includes('Hasil prediksi') &&
                html.includes('Uji B') &&
                html.includes('Prediksi perangkat lain'),
        );
    }
    for (const invalid of [
        last.slice(0, -1),
        [...last, input[0]],
        [...last.slice(0, -1), [input.at(-1)[0], input[0][1]]],
    ]) {
        await request(admin, predict, invalid, 422);
    }
}
console.log('F-08/F-09 OK, empat eksperimen, dua algoritme, tiga peran, model lama dan input salah ditolak.');
const compare = href(runs[0]) + '/pembanding';
const manual = (i) => ({
    hasil: source.samples[i].result,
    kategori: source.labels[i === 1 ? 1 - source.samples[i].class : source.samples[i].class],
    referensi: 'Fixture ' + i,
    catatan: i === 1 ? 'Selisih uji' : '',
});
for (const who of [evaluator, leader]) await request(who, compare, manual(0), 403);
await request(null, compare, manual(0), 401);
await request(admin, compare, { ...manual(0), hasil: 0 }, 422);
await request(admin, compare, { ...manual(0), kategori: 'unknown' }, 422);
await request(admin, compare, { ...manual(0), referensi: ' ' }, 422);
for (let i = 0; i < 10; i++) await request(admin, compare, manual(i), 303);
await request(admin, compare, manual(0), 303);
assert.equal(sql('SELECT count(*) FROM pembanding_narasumber WHERE dataset_id=' + dataset), '10');
const summary = await page(leader, href(runs[0]));
assert.ok(summary.includes('9 dari 10') && summary.includes('Selisih uji'));
console.log('F-10 OK, 10 pembanding unik, 9 cocok dengan WP.');
assert.ok(!summary.includes('Fixture 0'));
assert.ok((await page(admin, href(runs[1]))).includes('Fixture 0'));

const times = [];
for (let i = 0; i < 10; i++) {
    const start = performance.now();
    const response = await request(leader, predict, last, 200);
    assert.ok((await response.text()).includes('Hasil prediksi'));
    times.push(Math.ceil(performance.now() - start));
}
console.log('NF-02 prediksi, ms', times.join(', '));
assert.ok(times.filter((ms) => ms <= 2000).length >= 9);

// Invalidate the active model only after exercising all compatible runs.
if (process.argv.includes('--ganti-versi')) {
    const response = await request(
        admin,
        '/kriteria',
        { nama: 'Versi uji ' + dataset, sumber: source.version },
        303,
    );
    await request(admin, response.headers.get('location') + '/aktifkan', {}, 303);
} else {
    const report = '/hasil-wp/' + source.process;
    await request(
        admin,
        report + '/label',
        { batas: '0 = Baru A\n1 = Baru B', dasar: 'Ganti aturan uji' },
        303,
    );
    await request(admin, report + '/dataset', { izin: 'ya', aturan: source.rule }, 422);
    assert.ok((await page(admin, report + '/csv')).includes('Baru A'));
    assert.deepEqual(JSON.parse(sql('SELECT isi FROM dataset_ml WHERE id=' + dataset)), source);
    assert.equal(sql('SELECT count(*) FROM label_hasil_wp WHERE aturan_id=' + source.rule), '62');
}
assert.ok((await page(leader, predict)).includes('Belum ada model aktif'));
await request(leader, predict, last, 409);
await request(admin, activate(runs[0]), reason, 409);
const history = await page(admin, href(runs[0]));
assert.ok(history.includes('Tidak cocok') && history.includes('9 dari 10') && history.includes('Uji A'));
console.log('F-09 OK, model kedaluwarsa ditolak dan hasil lama tetap terbaca.');
