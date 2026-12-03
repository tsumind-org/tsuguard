// Terminal chạy thử của guard.tsumind.com (ARCHITECTURE mục 7).
// Dữ liệu GIẢ, chạy hoàn toàn trong trình duyệt: không gọi mạng nào (cổng check-dist chặn; CSP default-src 'none' chặn cả khi có lỗi). Chữ người dùng gõ chỉ đi vào
// textContent - không bao giờ thành HTML. Không JavaScript: trang vẫn hiện bản ghi tĩnh có sẵn trong <pre>.
(function () {
  'use strict';
  var KHOA_MAU = 'AKIA************MPLE';   // bản che của khoá mẫu chính thức trong tài liệu AWS (có chữ EXAMPLE)
  var VAN_TAY = '7f3c…e21a';
  var TOI_DA_DONG = 60;

  var KICH_BAN = {
    help: [
      ['', 'Bản chạy thử có: git commit, git push, npm publish, tsuguard scan, clear'],
      ['', 'Tất cả là dữ liệu giả. Tsu Guard thật chạy trên máy bạn, không trên trang này.']
    ],
    'git commit': [
      ['t-guard', 'Tsu Guard [pre-commit]: 1 phát hiện'],
      ['t-canh', '  cảnh báo [nghiêm trọng] aws-access-key - Khoá truy cập AWS  config/prod.js:3'],
      ['', '      ' + KHOA_MAU + '   vân tay ' + VAN_TAY],
      ['', '  Commit vẫn được tạo. Gỡ khoá trước khi push: thêm config/prod.js vào .gitignore hoặc dùng biến môi trường.'],
      ['', '[main 3e1f0a2] thêm cấu hình production']
    ],
    'git push': [
      ['t-guard', 'Tsu Guard [pre-push → github.com/ban/du-an-mau (public)]: 1 phát hiện'],
      ['t-chan', '  chặn [nghiêm trọng] aws-access-key - Khoá truy cập AWS  config/prod.js:3'],
      ['', '      ' + KHOA_MAU + '   vân tay ' + VAN_TAY],
      ['', '  Cách xử lý: thu hồi khoá trên AWS, xoá khỏi commit rồi push lại.'],
      ['', '  Cho qua đúng phát hiện này: TSUGUARD_ALLOW=' + VAN_TAY + ' git push'],
      ['t-chan', 'error: failed to push some refs (Tsu Guard đã chặn)']
    ],
    'npm publish': [
      ['t-guard', 'Tsu Guard [phát hành: npm pack --dry-run]: 1 phát hiện trong gói sắp đăng'],
      ['t-chan', '  chặn [cao] dotenv-file - Tệp .env nằm trong gói  package/.env'],
      ['', '  Thêm .env vào "files" loại trừ hoặc .npmignore rồi đăng lại. Gói chưa rời máy.']
    ],
    'tsuguard scan': [
      ['', 'Quét 214 tệp trong ~/du-an-mau (0,4 s)'],
      ['t-canh', '  cảnh báo [nghiêm trọng] aws-access-key  config/prod.js:3  ' + KHOA_MAU],
      ['', '1 phát hiện. Bản gốc không được lưu - chỉ bản che và vân tay.']
    ]
  };

  function khop(lenh) {
    var l = lenh.trim().replace(/\s+/g, ' ').toLowerCase();
    if (l === 'help' || l === 'trợ giúp') return 'help';
    if (/^git commit\b/.test(l)) return 'git commit';
    if (/^git push\b/.test(l)) return 'git push';
    if (/^(npm|pnpm|yarn) publish\b/.test(l)) return 'npm publish';
    if (/^tsuguard scan\b/.test(l)) return 'tsuguard scan';
    if (l === 'clear' || l === 'cls') return 'clear';
    return null;
  }

  function khoiDong() {
    var man = document.getElementById('terminal-man');
    var form = document.getElementById('terminal-nhap');
    var o = document.getElementById('terminal-lenh');
    if (!man || !form || !o) return;
    // Dòng nhắc trống cuối bản ghi tĩnh ("$ " + con trỏ) nhường chỗ cho ô nhập thật: gỡ từ dấu nhắc cuối cùng trở đi.
    var nhacCuoi = man.querySelectorAll('.t-nhac');
    var tu = nhacCuoi.length ? nhacCuoi[nhacCuoi.length - 1] : null;
    while (tu && tu.nextSibling) man.removeChild(tu.nextSibling);
    if (tu) man.removeChild(tu);
    form.hidden = false;

    function dong(lop, chu) {
      var s = document.createElement('span');
      if (lop) s.className = lop;
      s.textContent = chu + '\n';
      man.appendChild(s);
    }
    function catBot() {
      while (man.childNodes.length > TOI_DA_DONG * 2) man.removeChild(man.firstChild);
      man.scrollTop = man.scrollHeight;
    }

    form.addEventListener('submit', function (e) {
      e.preventDefault();
      var lenh = o.value.slice(0, 200);
      o.value = '';
      if (!lenh.trim()) return;
      var ma = khop(lenh);
      if (ma === 'clear') { man.textContent = ''; return; }
      var nhac = document.createElement('span');
      nhac.className = 't-nhac';
      nhac.textContent = '$ ';
      man.appendChild(nhac);
      dong('', lenh);
      var kb = ma ? KICH_BAN[ma] : [['', 'Lệnh này không có trong bản chạy thử. Gõ help để xem các lệnh thử được.']];
      for (var i = 0; i < kb.length; i++) dong(kb[i][0], kb[i][1]);
      catBot();
    });
  }

  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', khoiDong);
  else khoiDong();
})();
