// Mẫu test (PROJECT_STRUCTURE.md mục 2.1, phiếu KN-0052): tài nguyên tĩnh mà package giao diện dùng chung tham chiếu bằng đường
// gốc (`/<thư mục>/...`) phải có đủ ở public/ của MỌI app/host dùng package đó, sau bước chép lúc dựng.
//
// Chép vào `apps/<app>/test/shared-assets.test.ts` (Vitest hoặc Jest), sửa 4 hằng số bên dưới. Test tự dò tham chiếu mới: thêm
// `/<thư mục>/` vào mã package mà quên chép sang app phụ là đỏ ở đây, không đợi tới production. Bản gốc: website chính
// `apps/id/test/sharedAssets.test.ts` (lỗi ảnh đại diện vỡ ở id./console. ngày 10/12/2026).
import { execFileSync } from 'child_process';
import fs from 'fs';
import path from 'path';

// --- Sửa cho repo ---
const ROOT = path.resolve(__dirname, '../../..'); // gốc monorepo
const SOURCE_PUBLIC = path.join(ROOT, 'apps/frontend-main/public'); // nơi duy nhất giữ tệp gốc
const SHARED_SRC = path.join(ROOT, 'packages/ui/src'); // mã package dùng chung
// App phụ + script chép tài nguyên của từng app (đường tương đối từ apps/<app>/). Script `null` = app dùng thẳng SOURCE_PUBLIC.
const CONSUMERS: Record<string, string | null> = {
  id: 'scripts/copy-shared-assets.js',
  console: 'scripts/copy-shared-assets.js',
};
// --- Hết phần sửa ---

const walk = (dir: string): string[] =>
  fs.readdirSync(dir, { withFileTypes: true }).flatMap((e) => {
    const p = path.join(dir, e.name);
    return e.isDirectory() ? walk(p) : [p];
  });

const sharedSource = walk(SHARED_SRC)
  .filter((f) => /\.(tsx?|jsx?|css|scss)$/.test(f) && !f.includes(`${path.sep}test${path.sep}`))
  .map((f) => fs.readFileSync(f, 'utf8'))
  .join('\n');

const escapeRe = (s: string): string => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

const referencedDirs = fs
  .readdirSync(SOURCE_PUBLIC, { withFileTypes: true })
  // `.well-known/*` thường do route phục vụ (JWKS, bản kê), không phải tệp tĩnh chép sang app khác.
  .filter((e) => e.isDirectory() && !e.name.startsWith('.'))
  .map((e) => e.name)
  .filter((d) => new RegExp(`['"\`(]/${escapeRe(d)}/`).test(sharedSource));

describe('tài nguyên tĩnh của package dùng chung có ở mọi app', () => {
  test('package có tham chiếu ít nhất một thư mục (bộ canh không rỗng)', () => {
    // Đổi thành thư mục chắc chắn có, vd. expect(referencedDirs).toContain('avatars').
    expect(referencedDirs.length).toBeGreaterThan(0);
  });

  test.each(Object.keys(CONSUMERS))('%s: có đủ mọi tệp của các thư mục được tham chiếu', (app) => {
    const appDir = path.join(ROOT, 'apps', app);
    const copyScript = CONSUMERS[app];
    if (copyScript) {
      execFileSync(process.execPath, [path.join(appDir, copyScript)], { stdio: 'pipe' });
    }
    const appPublic = copyScript ? path.join(appDir, 'public') : SOURCE_PUBLIC;
    for (const d of referencedDirs) {
      const want = walk(path.join(SOURCE_PUBLIC, d)).map((f) => path.relative(SOURCE_PUBLIC, f));
      const missing = want.filter((f) => !fs.existsSync(path.join(appPublic, f)));
      expect({ app, dir: d, missing }).toEqual({ app, dir: d, missing: [] });
    }
  });
});
