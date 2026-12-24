// Gói mã nguồn tương ứng (AGPL-3.0) của bản đang phát hành, đặt trong dist/download/. Đóng gói từ đúng commit ghi ở ban-phat-hanh.json;
// CI checkout nông nên tự tải thẻ (repo công khai, không cần token). Trang không chuyển hướng sang kho mã (PRODUCT_POLICY 3.10 điểm 5).
import { execFileSync } from 'node:child_process';
import { mkdirSync, readFileSync, statSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const web = join(dirname(fileURLToPath(import.meta.url)), '..');
const { phienBan, commit } = JSON.parse(readFileSync(join(web, 'ban-phat-hanh.json'), 'utf8'));
if (!/^\d{2}\.\d{1,2}\.\d{4}$/.test(phienBan) || !/^[0-9a-f]{40}$/.test(commit)) throw new Error('ban-phat-hanh.json: phienBan hoặc commit sai khuôn');
const git = (...a) => execFileSync('git', a, { cwd: join(web, '..'), encoding: 'utf8' }).trim();
const the = `refs/tags/v${phienBan}`;
try { git('rev-parse', '--verify', '--quiet', `${the}^{commit}`); } catch { git('fetch', '--quiet', '--depth=1', 'origin', `${the}:${the}`); }
const that = git('rev-parse', `${the}^{commit}`);
if (that !== commit) throw new Error(`Thẻ v${phienBan} trỏ ${that}, khác commit đã ghi ${commit}`);
mkdirSync(join(web, 'dist/download'), { recursive: true });
const tep = join(web, `dist/download/tsuguard_${phienBan}_source.tar.gz`);
git('archive', '--format=tar.gz', `--prefix=tsuguard-${phienBan}/`, `--output=${tep}`, commit);
const mb = statSync(tep).size / 1048576;
if (mb > 24) throw new Error(`Gói mã nguồn ${mb.toFixed(1)} MB, gần giới hạn 25 MiB mỗi tệp của Workers Static Assets`);
console.log(`[ma-nguon] v${phienBan} @ ${commit.slice(0, 7)}: ${mb.toFixed(1)} MB`);
