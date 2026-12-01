#!/usr/bin/env bash
# Dựng Git >= 2.54 cho test cổng Git (tests/gate.rs, scripts/p2-acceptance.sh) khi Git hệ thống còn cũ.
# Nguồn: kernel.org; kiểm chữ ký GPG của sha256sums.asc (Kernel.org checksum autosigner) + sha256 của tarball.
# Cài vào ~/.local/opt/git-<bản> (không cần sudo, không đụng Git hệ thống). Dùng: scripts/build-test-git.sh [bản]
set -euo pipefail

VERSION=${1:-2.56.1}
PREFIX="$HOME/.local/opt/git-$VERSION"
BASE="https://mirrors.edge.kernel.org/pub/software/scm/git"
# Khoá "Kernel.org checksum autosigner" (công khai, https://www.kernel.org/signature.html).
AUTOSIGNER=B8868C80BA62A1FFFAF5FDA9632D3A06589DA6B1

if [ -x "$PREFIX/bin/git" ]; then
    echo "đã có: $("$PREFIX/bin/git" --version) ở $PREFIX"
    exit 0
fi
for tool in curl gpg sha256sum make cc; do
    command -v "$tool" >/dev/null || { echo "thiếu công cụ: $tool" >&2; exit 2; }
done

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
gnupg="$work/gnupg"
mkdir -m 700 "$gnupg"

curl -fsSL --proto '=https' --tlsv1.2 -o "$work/git-$VERSION.tar.xz" "$BASE/git-$VERSION.tar.xz"
curl -fsSL --proto '=https' --tlsv1.2 -o "$work/sha256sums.asc" "$BASE/sha256sums.asc"
curl -fsSL --proto '=https' --tlsv1.2 -o "$work/autosigner.asc" \
    "https://git.kernel.org/pub/scm/docs/kernel/pgpkeys.git/plain/keys/632D3A06589DA6B1.asc"

GNUPGHOME="$gnupg" gpg --batch --quiet --import "$work/autosigner.asc"
fpr=$(GNUPGHOME="$gnupg" gpg --batch --with-colons --fingerprint 2>/dev/null | awk -F: '/^fpr/ {print $10; exit}')
[ "$fpr" = "$AUTOSIGNER" ] || { echo "vân tay khoá ký không khớp: $fpr" >&2; exit 3; }
GNUPGHOME="$gnupg" gpg --batch --quiet --verify "$work/sha256sums.asc" 2>/dev/null \
    || { echo "chữ ký sha256sums.asc SAI" >&2; exit 3; }
(cd "$work" && grep " git-$VERSION.tar.xz\$" sha256sums.asc | sha256sum -c --quiet -) \
    || { echo "sha256 tarball SAI" >&2; exit 3; }
echo "chữ ký + sha256 khớp (git-$VERSION)"

tar -C "$work" -xf "$work/git-$VERSION.tar.xz"
make -C "$work/git-$VERSION" -j"$(nproc)" prefix="$PREFIX" \
    NO_TCLTK=1 NO_GETTEXT=1 NO_PERL=1 NO_PYTHON=1 NO_EXPAT=1 NO_CURL=1 NO_OPENSSL=1 \
    all install >"$work/build.log" 2>&1 || { tail -30 "$work/build.log" >&2; exit 4; }
"$PREFIX/bin/git" --version
