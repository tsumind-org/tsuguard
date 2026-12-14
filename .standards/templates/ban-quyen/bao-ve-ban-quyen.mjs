#!/usr/bin/env node
/**
 * Cổng "Bảo vệ bản quyền" - mọi thay đổi chạm tới quyền sở hữu của chủ dự án (giấy phép, NOTICE,
 * nhãn hiệu, logo, mô tả sở hữu, kênh ủng hộ, script cài) hoặc XOÁ một dòng thông báo bản quyền
 * ở BẤT KỲ tệp nào đều phải được PHÊ DUYỆT trên GitHub bởi tài khoản người duyệt
 * (`config/ban-quyen.json` > `nguoi_duyet`). Agent chỉ Approve thay qua `duyet-pr.py` (ADR-0023 + ADR-0024 bộ
 * quy ước): PR chạm giấy phép, dòng bản quyền, chính cổng, kênh ủng hộ đi làn C, bắt buộc `--da-ra` + `--ra-doc-lap`.
 *
 * Bản chuẩn: tsumind-standards `templates/ban-quyen/` (ADR-0001 của bộ quy ước). Repo con chép nguyên
 * văn vào `scripts/`; cấu hình riêng của repo chỉ nằm ở `config/ban-quyen.json`.
 *
 * Vì sao là phê duyệt GitHub chứ không phải "mã bí mật": một chuỗi mã phải nằm ở đâu đó agent
 * đọc được thì agent cũng gõ lại được. Phê duyệt gắn với tài khoản có 2FA của chủ sở hữu, do máy
 * chủ GitHub xác thực, và gắn với ĐÚNG commit đầu PR - sửa thêm sau khi duyệt là mất hiệu lực.
 *
 * Miễn trừ đổi tên máy móc (`doi_ten_duoc_phep`, từ bộ quy ước v10.9.0): một thay đổi KHÔNG cần duyệt
 * khi mỗi dòng bị xoá được thay bằng một dòng thêm BẰNG ĐÚNG TỪNG KÝ TỰ với dòng xoá sau khi áp bảng
 * cặp chuỗi cố định (không regexp, không ký tự đại diện, một chiều). Mọi khác biệt khác vẫn đòi duyệt.
 * Không bao giờ miễn trừ: LICENSE/NOTICE/COPYING/TRADEMARKS, chính cổng, cấu hình cổng, workflow cổng,
 * tệp thêm/xoá/đổi tên, tệp không có patch (nhị phân, quá lớn).
 *
 * Chạy trong workflow `pull_request_target`: mã cổng VÀ cấu hình lấy từ nhánh GỐC (main), KHÔNG
 * checkout mã của PR, chỉ ĐỌC dữ liệu PR qua API - PR không thể sửa cổng hay tự thêm cặp miễn trừ.
 *
 *   GITHUB_TOKEN=... GITHUB_REPOSITORY=<org>/<repo> PR_NUMBER=123 node scripts/bao-ve-ban-quyen.mjs
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const { GITHUB_TOKEN, GITHUB_REPOSITORY, PR_NUMBER } = process.env;

/** Không bao giờ miễn trừ, kể cả khi cấu hình nói khác. */
const KHONG_MIEN_TRU = [
  /(^|\/)(LICENSE|NOTICE|COPYING|TRADEMARKS)[^/]*$/i,
  /^scripts\/bao-ve-ban-quyen[^/]*$/,
  /^config\/ban-quyen\.json$/,
  /^\.github\/workflows\/bao-ve-ban-quyen[^/]*$/,
];

/** Đọc + kiểm cấu hình. Sai khuôn ⇒ ném lỗi (cổng thoát mã 2, không âm thầm cho qua). */
export function chuanHoaCauHinh(raw) {
  const cfg = { ...raw };
  for (const k of ['nguoi_duyet', 'duong_dan_bao_ve', 'dau_hieu_bao_ve'])
    if (!Array.isArray(cfg[k]) || cfg[k].some((x) => typeof x !== 'string' || !x))
      throw new Error(`config/ban-quyen.json: "${k}" phải là mảng chuỗi khác rỗng`);
  const pairs = cfg.doi_ten_duoc_phep ?? [];
  if (!Array.isArray(pairs)) throw new Error('config/ban-quyen.json: "doi_ten_duoc_phep" phải là mảng');
  for (const p of pairs) {
    if (!Array.isArray(p) || p.length !== 2 || p.some((x) => typeof x !== 'string' || x.length < 4))
      throw new Error(`doi_ten_duoc_phep: mỗi mục là cặp [cũ, mới], chuỗi >= 4 ký tự: ${JSON.stringify(p)}`);
    if (p[0] === p[1]) throw new Error(`doi_ten_duoc_phep: cặp không đổi gì: ${JSON.stringify(p)}`);
  }
  // Một chiều: không chuỗi "mới" nào được là chuỗi "cũ" của cặp khác (tránh đổi qua lại / dây chuyền).
  const olds = new Set(pairs.map((p) => p[0]));
  for (const p of pairs)
    if (olds.has(p[1])) throw new Error(`doi_ten_duoc_phep: không một chiều: ${JSON.stringify(p)}`);
  cfg.doi_ten_duoc_phep = pairs;
  return cfg;
}

let _cfg;
function cauHinhRepo() {
  _cfg ??= chuanHoaCauHinh(JSON.parse(fs.readFileSync(path.join(ROOT, 'config/ban-quyen.json'), 'utf8')));
  return _cfg;
}

const isProtected = (cfg, file) =>
  cfg.duong_dan_bao_ve.some((p) => (p.endsWith('/') || p.endsWith('.') ? file.startsWith(p) : file === p));
const neverExempt = (file) => KHONG_MIEN_TRU.some((re) => re.test(file));
const markerReOf = (cfg) =>
  new RegExp(cfg.dau_hieu_bao_ve.map((m) => m.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')).join('|'), 'i');

/**
 * Áp bảng cặp MỘT LƯỢT từ trái sang phải (không áp lại lên phần vừa thay ⇒ không dây chuyền).
 * Tại mỗi vị trí, cặp có chuỗi cũ DÀI NHẤT thắng. Chỉ so khớp nguyên văn.
 */
export function apDoiTen(line, pairs) {
  if (!pairs.length) return line;
  const sorted = [...pairs].sort((a, b) => b[0].length - a[0].length);
  let out = '';
  let i = 0;
  while (i < line.length) {
    const hit = sorted.find(([from]) => line.startsWith(from, i));
    if (hit) {
      out += hit[1];
      i += hit[0].length;
    } else {
      out += line[i++];
    }
  }
  return out;
}

/**
 * Tách patch của GitHub thành các hunk; mỗi hunk là danh sách "khối đổi" (chuỗi dòng -/+ liên tiếp giữa
 * hai dòng ngữ cảnh). Chỉ tính dòng SAU tiêu đề `@@` đầu tiên - dòng trước đó (nếu có) là tiêu đề diff,
 * nên dòng xoá bắt đầu bằng `--` (chú thích SQL/Lua) vẫn được tính là dòng xoá.
 */
export function tachPatch(patch) {
  const hunks = [];
  let hunk = null;
  let block = null;
  for (const line of (patch || '').split('\n')) {
    if (line.startsWith('@@')) {
      hunk = [];
      hunks.push(hunk);
      block = null;
      continue;
    }
    if (!hunk) continue;
    const c = line[0];
    if (c === '-' || c === '+') {
      if (!block) hunk.push((block = { xoa: [], them: [] }));
      (c === '-' ? block.xoa : block.them).push(line.slice(1));
    } else if (c === '\\') {
      // "\ No newline at end of file": đánh dấu khối có đổi ký tự cuối tệp ⇒ không miễn trừ được.
      if (block) block.coDauCuoiTep = true;
    } else {
      block = null;
    }
  }
  return hunks;
}

/** Cả tệp chỉ là đổi tên theo bảng: từng khối, dòng thêm = dòng xoá đã áp cặp, ĐÚNG THỨ TỰ, đổi thật. */
function chiDoiTenTheoBang(patch, pairs) {
  if (!pairs.length || !patch) return false;
  const hunks = tachPatch(patch);
  if (!hunks.length) return false;
  let doi = 0;
  for (const hunk of hunks)
    for (const b of hunk) {
      if (b.coDauCuoiTep || b.xoa.length !== b.them.length) return false;
      for (let k = 0; k < b.xoa.length; k++) {
        const mapped = apDoiTen(b.xoa[k], pairs);
        if (mapped === b.xoa[k] || mapped !== b.them[k]) return false;
        doi++;
      }
    }
  return doi > 0;
}

/**
 * Pure - test được không cần mạng. Trả về { reasons, mienTru }: lý do cần phê duyệt, và ghi chú những
 * thay đổi được miễn trừ theo `doi_ten_duoc_phep` (in ra log để chủ dự án soát lại được).
 */
export function phanTich(files, cfg = cauHinhRepo()) {
  const pairs = cfg.doi_ten_duoc_phep ?? [];
  const markerRe = markerReOf(cfg);
  const reasons = [];
  const mienTru = [];
  for (const f of files) {
    const names = [f.filename, f.previous_filename].filter(Boolean);
    const prot = names.some((n) => isProtected(cfg, n));
    if (prot) {
      const exempt =
        f.status === 'modified' &&
        !names.some(neverExempt) &&
        chiDoiTenTheoBang(f.patch, pairs);
      if (exempt) mienTru.push(`${f.filename}: tệp được bảo vệ, chỉ đổi tên theo bảng`);
      else reasons.push(`${f.filename}: tệp được bảo vệ (${f.status})`);
    }
    if (f.status === 'removed' && !prot) {
      // Xoá cả tệp: không có patch - chỉ cảnh báo nếu tệp là tài liệu/giấy phép.
      if (/(^|\/)(LICENSE|NOTICE|COPYING|TRADEMARKS)/i.test(f.filename))
        reasons.push(`${f.filename}: xoá tệp giấy phép/thông báo`);
    }
    if (prot) continue; // tệp bảo vệ đã xét trọn ở trên
    for (const hunk of tachPatch(f.patch)) {
      // Dòng thêm của CẢ hunk, mỗi dòng chỉ được dùng một lần cho một dòng xoá.
      const pool = hunk.flatMap((b) => b.them);
      for (const b of hunk)
        for (const line of b.xoa) {
          if (!markerRe.test(line)) continue;
          const mapped = apDoiTen(line, pairs);
          const idx = mapped !== line && !b.coDauCuoiTep ? pool.indexOf(mapped) : -1;
          if (idx >= 0) {
            pool.splice(idx, 1);
            mienTru.push(`${f.filename}: đổi tên theo bảng: ${line.trim().slice(0, 120)}`);
          } else {
            reasons.push(`${f.filename}: xoá dòng bản quyền: ${line.trim().slice(0, 120)}`);
          }
        }
    }
  }
  return { reasons, mienTru };
}

/** Giữ tương thích bản cũ: chỉ trả danh sách lý do. */
export function findIssues(files, cfg) {
  return phanTich(files, cfg).reasons;
}

async function api(p) {
  const res = await fetch(`https://api.github.com/repos/${GITHUB_REPOSITORY}/${p}`, {
    headers: {
      Authorization: `Bearer ${GITHUB_TOKEN}`,
      Accept: 'application/vnd.github+json',
      'X-GitHub-Api-Version': '2022-11-28',
    },
  });
  if (!res.ok) throw new Error(`GitHub API ${p}: ${res.status}`);
  return res.json();
}

async function all(p) {
  const out = [];
  for (let page = 1; page <= 30; page++) {
    const batch = await api(`${p}${p.includes('?') ? '&' : '?'}per_page=100&page=${page}`);
    out.push(...batch);
    if (batch.length < 100) return out;
  }
  // GitHub chỉ trả tối đa 3000 tệp/PR: không thấy hết thì không được kết luận "không chạm gì".
  throw new Error(`${p}: quá 3000 mục - không kiểm đủ, cần chủ sở hữu duyệt thủ công`);
}

async function main() {
  if (!GITHUB_TOKEN || !GITHUB_REPOSITORY || !PR_NUMBER) {
    console.error('Thiếu GITHUB_TOKEN / GITHUB_REPOSITORY / PR_NUMBER');
    process.exit(2);
  }
  const cfg = cauHinhRepo();
  const pr = await api(`pulls/${PR_NUMBER}`);
  const files = await all(`pulls/${PR_NUMBER}/files`);
  const { reasons, mienTru } = phanTich(files, cfg);
  if (mienTru.length)
    console.log(
      `Miễn trừ đổi tên theo bảng (${mienTru.length}):\n  - ${mienTru.slice(0, 50).join('\n  - ')}`
    );
  if (reasons.length === 0) {
    console.log('Bảo vệ bản quyền: PR không chạm nội dung sở hữu (ngoài đổi tên theo bảng) - ĐẠT.');
    return;
  }
  console.log(`PR #${PR_NUMBER} chạm nội dung sở hữu:\n  - ${reasons.slice(0, 50).join('\n  - ')}`);

  const reviews = await all(`pulls/${PR_NUMBER}/reviews`);
  // Phê duyệt hợp lệ: của người trong danh sách, trạng thái APPROVED, trên ĐÚNG commit đầu hiện tại,
  // và là đánh giá MỚI NHẤT của người đó (duyệt rồi "Request changes" thì không tính).
  const latest = new Map();
  for (const r of reviews)
    if (r.user && cfg.nguoi_duyet.includes(r.user.login)) latest.set(r.user.login, r);
  const ok = [...latest.values()].find((r) => r.state === 'APPROVED' && r.commit_id === pr.head.sha);
  if (ok) {
    console.log(`ĐẠT - chủ sở hữu ${ok.user.login} đã phê duyệt commit ${pr.head.sha.slice(0, 7)}.`);
    return;
  }
  if (cfg.nguoi_duyet.includes(pr.user.login))
    console.log(
      '(Tác giả PR là người duyệt - GitHub không cho tự duyệt PR của mình; cần tài khoản duyệt khác hoặc người duyệt mở PR từ tài khoản agent.)'
    );
  console.error(
    `\nKHÔNG ĐẠT: cần chủ sở hữu (${cfg.nguoi_duyet.join(', ')}) PHÊ DUYỆT PR này trên commit ${pr.head.sha.slice(0, 7)}.\n` +
      'Agent AI / lập trình viên: KHÔNG tự xoá hay đổi thông báo bản quyền, giấy phép, nhãn hiệu, mô tả sở hữu - hỏi chủ dự án.\n' +
      'Agent: KHÔNG Approve bằng lệnh gh trần. Chỉ qua duyet-pr.py (ADR-0023 + ADR-0024): PR chạm giấy phép, dòng bản quyền,\n' +
      'cổng, kênh ủng hộ đi làn C, bắt buộc --da-ra + --ra-doc-lap (rà độc lập opus).\n' +
      'Chủ sở hữu: duyệt PR (Approve) rồi gắn nhãn bất kỳ hoặc bấm "Re-run" để cổng chạy lại.'
  );
  process.exit(1);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  main().catch((e) => {
    console.error(e);
    process.exit(2);
  });
}
