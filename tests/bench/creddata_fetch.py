#!/usr/bin/env python3
"""Tải TỐI THIỂU bộ dữ liệu CredData (Samsung, Apache-2.0 cho metadata; mỗi tệp giữ giấy phép gốc) để đo F1.

Khác `download_data.py` chính thức (clone đủ 297 repo): mỗi repo chỉ lấy CÂY thư mục ở commit đã ghim
(`fetch --depth 1 --filter=blob:none`), tính `FileID = sha256(đường dẫn)[:8]` như script gốc, rồi chỉ checkout đúng các
tệp có trong metadata và chép tới `FilePath` của metadata. Repo tạm bị xoá ngay sau khi chép.

An toàn: chỉ tải dữ liệu công khai, không gửi gì đi; git chạy với cấu hình toàn cục rỗng, không hook, đường dẫn
literal; không chạy mã nào của repo tải về. Dừng nếu ổ chứa VHDX (mặc định /mnt/c) còn ít hơn --min-free-gb.

Dùng: python3 -I creddata_fetch.py <thư mục CredData đã clone> <thư mục đích data> [--jobs 4] [--min-free-gb 12]
Ra: <đích>/../fetched.json (danh sách repo lấy đủ tệp; repo thiếu tệp bị loại khỏi chấm điểm, như script gốc).
"""
import binascii
import csv
import hashlib
import json
import os
import shutil
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path

GIT_ENV = {
    **os.environ,
    "GIT_CONFIG_GLOBAL": os.devnull,
    "GIT_CONFIG_NOSYSTEM": "1",
    "GIT_TERMINAL_PROMPT": "0",
    "GIT_LFS_SKIP_SMUDGE": "1",
}
GIT_SAFE = ["-c", "core.hooksPath=" + os.devnull, "-c", "protocol.file.allow=never",
            "-c", "advice.detachedHead=false", "-c", "core.symlinks=false", "--literal-pathspecs"]


def git(cwd, *args, stdin=None):
    return subprocess.run(["git", *GIT_SAFE, *args], cwd=cwd, env=GIT_ENV, input=stdin,
                          capture_output=True, check=True)


def new_repo_id(repo_id):
    return f"{binascii.crc32(binascii.unhexlify(repo_id)):08x}"


def free_gb(path):
    return shutil.disk_usage(path).free / 1e9


def fetch_one(meta_dir, out, tmp_root, repo_id, url):
    rid = new_repo_id(repo_id)
    rows = list(csv.DictReader(open(meta_dir / "meta" / f"{rid}.csv", encoding="utf-8")))
    if not rows:
        return rid, "bỏ: không có nhãn"
    wanted = {r["FileID"]: r["FilePath"] for r in rows}
    if all((out.parent / p).exists() for p in wanted.values()):
        return rid, "ok (đã có)"
    tmp = tmp_root / rid
    shutil.rmtree(tmp, ignore_errors=True)
    tmp.mkdir(parents=True)
    try:
        git(tmp, "init", "-q")
        git(tmp, "remote", "add", "origin", url)
        git(tmp, "fetch", "-q", "--depth", "1", "--filter=blob:none", "origin", repo_id[:40])
        listing = git(tmp, "ls-tree", "-r", "-z", "--full-tree", repo_id[:40]).stdout
        chosen = {}
        for entry in listing.split(b"\0"):
            if not entry:
                continue
            meta, path = entry.split(b"\t", 1)
            mode = meta.split()[0]
            if mode not in (b"100644", b"100755"):  # bỏ symlink, submodule (như script gốc)
                continue
            p = path.decode("utf-8", "surrogateescape")
            if "/.git/" in p or p.endswith(".xml"):
                continue
            fid = hashlib.sha256(p.encode("utf-8", "surrogateescape")).hexdigest()[:8]
            if fid in wanted:
                chosen[fid] = p
        if set(chosen) != set(wanted):
            return rid, f"loại: thiếu {len(set(wanted) - set(chosen))} tệp"
        paths = b"\0".join(p.encode("utf-8", "surrogateescape") for p in chosen.values())
        git(tmp, "checkout", "-q", repo_id[:40], "--pathspec-from-file=-", "--pathspec-file-nul", stdin=paths)
        for fid, p in chosen.items():
            dst = out.parent / wanted[fid]
            dst.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(tmp / p, dst)
        return rid, "ok"
    except subprocess.CalledProcessError as e:
        msg = (e.stderr or b"").decode("utf-8", "replace").strip().splitlines()
        return rid, f"lỗi git: {msg[-1] if msg else e.returncode}"
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def main():
    args = sys.argv[1:]
    if len(args) < 2:
        print(__doc__)
        return 2
    meta_dir, out = Path(args[0]).resolve(), Path(args[1]).resolve()
    jobs = int(args[args.index("--jobs") + 1]) if "--jobs" in args else 4
    min_free = float(args[args.index("--min-free-gb") + 1]) if "--min-free-gb" in args else 12.0
    guard = "/mnt/c" if os.path.isdir("/mnt/c") else str(out.parent)
    if out.name != "data":
        print("thư mục đích phải tên `data` (FilePath trong metadata bắt đầu bằng data/)")
        return 2
    snapshot = json.load(open(meta_dir / "snapshot.json", encoding="utf-8"))
    tmp_root = out.parent / "tmp"
    results, stopped = {}, False
    with ThreadPoolExecutor(max_workers=jobs) as pool:
        pending = iter(snapshot.items())
        running = {}

        def submit():
            nonlocal stopped
            if stopped:
                return False
            if free_gb(guard) < min_free:
                print(f"DỪNG: {guard} còn {free_gb(guard):.1f} GB < {min_free} GB")
                stopped = True
                return False
            item = next(pending, None)
            if item is None:
                return False
            running[pool.submit(fetch_one, meta_dir, out, tmp_root, *item)] = item
            return True

        for _ in range(jobs):
            submit()
        while running:
            done = next(as_completed(running))
            running.pop(done)
            rid, status = done.result()
            results[rid] = status
            print(f"[{len(results)}/{len(snapshot)}] {rid}: {status}", flush=True)
            submit()
    ok = sorted(r for r, s in results.items() if s.startswith("ok"))
    (out.parent / "fetched.json").write_text(json.dumps({"ok": ok, "status": results}, indent=1))
    print(f"xong: {len(ok)} repo đủ tệp; {guard} còn {free_gb(guard):.1f} GB; dừng sớm: {stopped}")
    return 1 if stopped else 0


if __name__ == "__main__":
    sys.exit(main())
