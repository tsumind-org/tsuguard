// Kiểm phần quyết định của cổng Bảo vệ bản quyền (không cần mạng): node --test scripts/bao-ve-ban-quyen.test.mjs
// Bản chuẩn: tsumind-standards templates/ban-quyen/. Dùng cấu hình mẫu cố định trong tệp, không đọc config của repo.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { findIssues, phanTich, apDoiTen, chuanHoaCauHinh } from './bao-ve-ban-quyen.mjs';

const CFG = chuanHoaCauHinh({
  nguoi_duyet: ['chu-so-huu-that'],
  duong_dan_bao_ve: [
    'LICENSE',
    'NOTICE',
    'config/ban-quyen.json',
    'scripts/bao-ve-ban-quyen.mjs',
    '.github/workflows/',
    '.github/CODEOWNERS',
    'public/install.',
  ],
  dau_hieu_bao_ve: ['Copyright', '©', 'SPDX-License-Identifier', 'All rights reserved'],
  doi_ten_duoc_phep: [
    ['github.com/tsudev-org/', 'github.com/tsumind-org/'],
    ['@tsudev-org/chu-so-huu', '@tsumind-org/maintainers'],
    ['@tsudev-tsudev', '@tsumind-org/maintainers'],
    ['@tsumind-org/chu-so-huu', '@tsumind-org/maintainers'],
  ],
});
const KHONG_BANG = { ...CFG, doi_ten_duoc_phep: [] };
const f = (filename, patch, status = 'modified', extra = {}) => ({ filename, status, patch, ...extra });
const issues = (files, cfg = CFG) => findIssues(files, cfg);

// ---------------- Hành vi gốc (giữ nguyên) ----------------

test('sửa tệp được bảo vệ ⇒ cần phê duyệt', () => {
  assert.equal(issues([f('LICENSE', '@@ -1 +1 @@\n+x')]).length, 1);
  assert.equal(issues([f('.github/CODEOWNERS', undefined)]).length, 1);
  assert.equal(issues([f('.github/workflows/ci.yml', '')]).length, 1);
  assert.equal(issues([f('public/install.sh', '')]).length, 1);
});

test('THÊM workflow mới (có thể giả mạo tên check) ⇒ cần phê duyệt', () => {
  assert.equal(issues([f('.github/workflows/gia-mao.yml', '@@ -0,0 +1 @@\n+name: x', 'added')]).length, 1);
});

test('đổi tên tệp được bảo vệ (previous_filename) vẫn bị bắt', () => {
  assert.equal(issues([f('LICENSE.old', undefined, 'renamed', { previous_filename: 'LICENSE' })]).length, 1);
});

test('XOÁ dòng bản quyền ở tệp bất kỳ ⇒ cần phê duyệt; THÊM thì không', () => {
  const removed = issues([f('src/a.ts', '@@ -1 +1 @@\n-// Copyright 2026 tsudev\n+// hi')]);
  assert.equal(removed.length, 1);
  assert.match(removed[0], /xoá dòng bản quyền/);
  assert.equal(issues([f('src/a.ts', '@@ -0,0 +1 @@\n+// Copyright 2026 tsudev')]).length, 0);
  assert.equal(issues([f('x.tsx', '@@ -1 +0,0 @@\n-<span>© tsudev</span>')]).length, 1);
});

test('dòng tiêu đề diff "---" trước hunk không bị coi là xoá', () => {
  assert.equal(issues([f('a.md', '--- a/Copyright.md')]).length, 0);
});

test('LỖ CŨ đã vá: xoá dòng chú thích "-- Copyright" (SQL/Lua) trong hunk vẫn bị bắt', () => {
  assert.equal(issues([f('db/schema.sql', '@@ -1,2 +1 @@\n--- Copyright 2026 tsudev\n select 1;')]).length, 1);
});

test('thay đổi thường không chạm gì ⇒ không cần phê duyệt', () => {
  assert.deepEqual(issues([f('README.md', '@@ -1 +1 @@\n-a\n+b')]), []);
});

test('xoá tệp NOTICE ở thư mục con cũng bị bắt', () => {
  assert.equal(issues([f('packages/x/NOTICE', undefined, 'removed')]).length, 1);
});

// ---------------- Miễn trừ đổi tên (DUY1) - DƯƠNG ----------------

test('áp bảng: một lượt, khớp dài nhất, không dây chuyền', () => {
  assert.equal(
    apDoiTen('* @tsudev-org/chu-so-huu @tsudev-tsudev', CFG.doi_ten_duoc_phep),
    '* @tsumind-org/maintainers @tsumind-org/maintainers'
  );
  assert.equal(apDoiTen('không đổi', CFG.doi_ten_duoc_phep), 'không đổi');
});

test('DƯƠNG: đổi đúng URL trong dòng bản quyền ⇒ đạt, có ghi miễn trừ', () => {
  const r = phanTich(
    [f('README.md', '@@ -3 +3 @@\n-© 2026 tsudev - https://github.com/tsudev-org/x\n+© 2026 tsudev - https://github.com/tsumind-org/x')],
    CFG
  );
  assert.deepEqual(r.reasons, []);
  assert.equal(r.mienTru.length, 1);
});

test('DƯƠNG: CODEOWNERS chỉ đổi người/team theo bảng, đúng thứ tự ⇒ đạt', () => {
  const patch =
    '@@ -1,4 +1,4 @@\n # chủ sở hữu\n-*  @tsudev-tsudev\n-/scripts/  @tsudev-org/chu-so-huu\n+*  @tsumind-org/maintainers\n+/scripts/  @tsumind-org/maintainers\n \n';
  assert.deepEqual(issues([f('.github/CODEOWNERS', patch)]), []);
});

test('DƯƠNG: đổi team chuyển tiếp chu-so-huu ⇒ maintainers (TEN1) ⇒ đạt', () => {
  const patch = '@@ -1,2 +1,2 @@\n-*  @tsumind-org/chu-so-huu\n-/scripts/  @tsumind-org/chu-so-huu\n+*  @tsumind-org/maintainers\n+/scripts/  @tsumind-org/maintainers';
  assert.deepEqual(issues([f('.github/CODEOWNERS', patch)]), []);
});

test('ÂM: đổi chu-so-huu sang team khác bảng (TEN1)', () => {
  const p = '@@ -1 +1 @@\n-*  @tsumind-org/chu-so-huu\n+*  @tsumind-org/admins';
  assert.equal(issues([f('.github/CODEOWNERS', p)]).length, 1);
});

test('DƯƠNG: workflow thường chỉ đổi URL org ⇒ đạt', () => {
  const patch = '@@ -5 +5 @@\n-      url: https://github.com/tsudev-org/a\n+      url: https://github.com/tsumind-org/a';
  assert.deepEqual(issues([f('.github/workflows/ci.yml', patch)]), []);
});

// ---------------- Miễn trừ đổi tên - ÂM (đều phải KHÔNG đạt) ----------------

test('ÂM: đổi URL + sửa chữ cùng dòng', () => {
  const p = '@@ -1 +1 @@\n-© 2026 tsudev https://github.com/tsudev-org/x\n+© 2026 ai đó https://github.com/tsumind-org/x';
  assert.equal(issues([f('README.md', p)]).length, 1);
});

test('ÂM: xoá dòng bản quyền không có dòng thay thế', () => {
  assert.equal(issues([f('README.md', '@@ -1 +0,0 @@\n-© 2026 https://github.com/tsudev-org/x')]).length, 1);
});

test('ÂM: thêm người vào CODEOWNERS (kèm đổi tên hợp lệ)', () => {
  const p = '@@ -1 +1,2 @@\n-*  @tsudev-tsudev\n+*  @tsumind-org/maintainers\n+/docs/  @ke-la';
  assert.equal(issues([f('.github/CODEOWNERS', p)]).length, 1);
});

test('ÂM: đảo thứ tự dòng CODEOWNERS (dòng sau thắng) dù từng dòng đúng bảng', () => {
  const p = '@@ -1,2 +1,2 @@\n-*  @tsudev-tsudev\n-/a/  @tsudev-org/chu-so-huu\n+/a/  @tsumind-org/maintainers\n+*  @tsumind-org/maintainers';
  assert.equal(issues([f('.github/CODEOWNERS', p)]).length, 1);
});

test('ÂM: sửa NOTICE / LICENSE / chính cổng / cấu hình / workflow cổng dù chỉ đổi URL', () => {
  const p = '@@ -1 +1 @@\n-https://github.com/tsudev-org/x\n+https://github.com/tsumind-org/x';
  for (const name of [
    'NOTICE',
    'LICENSE',
    'scripts/bao-ve-ban-quyen.mjs',
    'config/ban-quyen.json',
    '.github/workflows/bao-ve-ban-quyen.yml',
  ])
    assert.equal(issues([f(name, p)]).length, 1, name);
});

test('ÂM: cặp không có trong bảng', () => {
  const p = '@@ -1 +1 @@\n-© 2026 https://github.com/tsudev-org/x\n+© 2026 https://github.com/ke-la/x';
  assert.equal(issues([f('README.md', p)]).length, 1);
  const q = '@@ -1 +1 @@\n-*  @tsudev-tsudev\n+*  @ke-la';
  assert.equal(issues([f('.github/CODEOWNERS', q)]).length, 1);
});

test('ÂM: một dòng thêm dùng cho hai dòng xoá', () => {
  const p =
    '@@ -1,2 +1 @@\n-© 2026 https://github.com/tsudev-org/x\n-© 2026 https://github.com/tsudev-org/x\n+© 2026 https://github.com/tsumind-org/x';
  assert.equal(issues([f('README.md', p)]).length, 1);
});

test('ÂM: dòng thêm ở hunk KHÁC không được tính', () => {
  const p =
    '@@ -1 +0,0 @@\n-© 2026 https://github.com/tsudev-org/x\n@@ -9 +8 @@\n+© 2026 https://github.com/tsumind-org/x';
  assert.equal(issues([f('README.md', p)]).length, 1);
});

test('ÂM: không có bảng ⇒ hành vi như bản cũ', () => {
  const p = '@@ -1 +1 @@\n-© 2026 https://github.com/tsudev-org/x\n+© 2026 https://github.com/tsumind-org/x';
  assert.equal(issues([f('README.md', p)], KHONG_BANG).length, 1);
  const q = '@@ -1 +1 @@\n-*  @tsudev-tsudev\n+*  @tsumind-org/maintainers';
  assert.equal(issues([f('.github/CODEOWNERS', q)], KHONG_BANG).length, 1);
});

test('ÂM: tệp bảo vệ không có patch (nhị phân/quá lớn), thêm mới, đổi tên tệp', () => {
  assert.equal(issues([f('.github/workflows/ci.yml', undefined)]).length, 1);
  const p = '@@ -0,0 +1 @@\n+url: https://github.com/tsumind-org/x';
  assert.equal(issues([f('.github/workflows/moi.yml', p, 'added')]).length, 1);
  assert.equal(
    issues([f('.github/workflows/b.yml', p, 'renamed', { previous_filename: '.github/workflows/a.yml' })]).length,
    1
  );
});

test('ÂM: xoá rồi thêm lại y nguyên (không đổi gì) trong tệp bảo vệ ⇒ không miễn trừ', () => {
  assert.equal(issues([f('.github/CODEOWNERS', '@@ -1 +1 @@\n-*  @tsumind-org/maintainers\n+*  @tsumind-org/maintainers')]).length, 1);
});

test('ÂM: chỉ khác ký tự xuống dòng cuối tệp', () => {
  const p = '@@ -1 +1 @@\n-*  @tsudev-tsudev\n\\ No newline at end of file\n+*  @tsumind-org/maintainers';
  assert.equal(issues([f('.github/CODEOWNERS', p)]).length, 1);
});

test('cấu hình sai khuôn bị từ chối (không âm thầm cho qua)', () => {
  const base = { nguoi_duyet: ['a'], duong_dan_bao_ve: ['LICENSE'], dau_hieu_bao_ve: ['©'] };
  assert.throws(() => chuanHoaCauHinh({ ...base, doi_ten_duoc_phep: [['abcd', 'abcd']] }));
  assert.throws(() => chuanHoaCauHinh({ ...base, doi_ten_duoc_phep: [['abcd']] }));
  assert.throws(() => chuanHoaCauHinh({ ...base, doi_ten_duoc_phep: [['ab', 'xyzw']] }));
  assert.throws(() => chuanHoaCauHinh({ ...base, doi_ten_duoc_phep: [['abcd', 'efgh'], ['efgh', 'ijkl']] }));
  assert.throws(() => chuanHoaCauHinh({ ...base, doi_ten_duoc_phep: 'abcd' }));
  assert.throws(() => chuanHoaCauHinh({ ...base, nguoi_duyet: [] , dau_hieu_bao_ve: 'x' }));
  assert.doesNotThrow(() => chuanHoaCauHinh(base));
});
