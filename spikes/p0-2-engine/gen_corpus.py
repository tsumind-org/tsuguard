#!/usr/bin/env python3
"""Spike P0-2: sinh bộ dữ liệu GIẢ có hình dạng thật để đo độ phủ (recall) và báo nhầm.

Mọi giá trị sinh ngẫu nhiên tại chỗ (seed cố định), KHÔNG phải bí mật thật, KHÔNG in ra màn hình.
Bộ dữ liệu ghi vào thư mục đích (ngoài repo, vd. scratchpad); `truth.json` chỉ chứa tệp/dòng/loại.

Dùng: python3 -I gen_corpus.py <thư mục đích> [số mẫu mỗi loại]
"""
import base64
import json
import random
import string
import sys
import zlib
from pathlib import Path

AL = string.ascii_letters + string.digits
UP = string.ascii_uppercase
HEX = "0123456789abcdef"
B32 = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567"
B62 = string.digits + string.ascii_uppercase + string.ascii_lowercase


def r(chars, n):
    return "".join(random.choice(chars) for _ in range(n))


def b62(num, width):
    out = ""
    while num:
        num, rem = divmod(num, 62)
        out = B62[rem] + out
    return out.rjust(width, "0")


def github(prefix):
    body = r(AL, 30)
    return f"{prefix}_{body}{b62(zlib.crc32(body.encode()), 6)}"


def b64(n):
    return base64.b64encode(random.randbytes(n)).decode()


def jwt():
    seg = lambda d: base64.urlsafe_b64encode(json.dumps(d).encode()).decode().rstrip("=")
    return f"{seg({'alg': 'HS256', 'typ': 'JWT'})}.{seg({'sub': r(string.digits, 10), 'name': r(AL, 8), 'iat': random.randint(1600000000, 1800000000)})}.{r(AL + '-_', 43)}"


def pem():
    body = "\n".join(b64(48) for _ in range(12))
    return f"-----BEGIN RSA PRIVATE KEY-----\n{body}\n-----END RSA PRIVATE KEY-----"


# (loại, hàm sinh dòng). Dòng mô phỏng mã/cấu hình thật, có ngữ cảnh tên biến.
TYPES = {
    "aws-access-key-id": lambda: f'aws_access_key_id = "AKIA{r(B32, 16)}"',
    "aws-secret-key": lambda: f'aws_secret_access_key = "{r(AL + "+/", 40)}"',
    "github-pat-classic": lambda: f'GITHUB_TOKEN={github("ghp")}',
    "github-oauth": lambda: f'token: "{github("gho")}"',
    "github-fine-grained": lambda: f'GH_PAT="github_pat_{r(AL, 22)}_{r(AL, 59)}"',
    "gitlab-pat": lambda: f'GITLAB_TOKEN="glpat-{r(AL + "-_", 20)}"',
    "slack-bot": lambda: f'SLACK_BOT_TOKEN=xoxb-{r(string.digits, 12)}-{r(string.digits, 13)}-{r(AL, 24)}',
    "slack-webhook": lambda: f'url = "https://hooks.slack.com/services/T{r(UP + string.digits, 10)}/B{r(UP + string.digits, 10)}/{r(AL, 24)}"',
    "stripe-live": lambda: f'stripe.api_key = "sk_live_{r(AL, 24)}"',
    "google-api-key": lambda: f'const apiKey = "AIza{r(AL + "-_", 35)}";',
    "openai-project": lambda: f'OPENAI_API_KEY=sk-proj-{r(AL + "-_", 58)}T3BlbkFJ{r(AL + "-_", 58)}',
    "anthropic": lambda: f'ANTHROPIC_API_KEY=sk-ant-api03-{r(AL + "-_", 93)}AA',
    "npm": lambda: f'//registry.npmjs.org/:_authToken=npm_{r(AL, 36)}',
    "sendgrid": lambda: f'SENDGRID_API_KEY="SG.{r(AL + "-_", 22)}.{r(AL + "-_", 43)}"',
    "twilio": lambda: f'twilio_api_key = "SK{r(HEX, 32)}"',
    "telegram-bot": lambda: f'TELEGRAM_BOT_TOKEN={random.randint(1000000000, 7999999999)}:AA{r(AL + "-_", 33)}',
    "digitalocean": lambda: f'DO_TOKEN="dop_v1_{r(HEX, 64)}"',
    "shopify": lambda: f'SHOPIFY_TOKEN="shpat_{r(HEX, 32)}"',
    "huggingface": lambda: f'HF_TOKEN="hf_{r(string.ascii_letters, 34)}"',
    "postgres-uri": lambda: f'DATABASE_URL=postgres://app:{r(AL, 20)}@db.internal:5432/app',
    "jwt": lambda: f'Authorization: Bearer {jwt()}',
    "private-key": pem,
    "generic-password": lambda: f'db_password = "{r(AL + "!@#%^&*", 18)}"',
    "azure-storage": lambda: f'DefaultEndpointsProtocol=https;AccountName={r(string.ascii_lowercase, 10)};AccountKey={b64(64)};EndpointSuffix=core.windows.net',
    "pypi": lambda: f'password = pypi-AgEIcHlwaS5vcmc{r(AL + "-_", 70)}',
}

# Chuỗi trông ngẫu nhiên nhưng KHÔNG phải bí mật: mọi phát hiện ở đây là báo nhầm.
NEGATIVES = [
    lambda: f'sha256 = "{r(HEX, 64)}"',
    lambda: f'commit {r(HEX, 40)}',
    lambda: f'id = "{r(HEX, 8)}-{r(HEX, 4)}-{r(HEX, 4)}-{r(HEX, 4)}-{r(HEX, 12)}"',
    lambda: f'integrity="sha512-{b64(64)}"',
    lambda: f'checksum: {r(HEX, 32)}',
    lambda: f'let cache_key = format!("{{}}-{{}}", "{r(string.ascii_lowercase, 12)}", {random.randint(1, 99999)});',
    lambda: f'image: ghcr.io/example/app@sha256:{r(HEX, 64)}',
    lambda: f'password = os.environ["DB_PASSWORD"]',
    lambda: f'token = get_token()  # đọc từ kho khoá',
    lambda: f'"{r(string.ascii_lowercase, 6)}": "{b64(24)}",  # dữ liệu test nhị phân',
]

FILLER = [
    "fn main() {{ println!(\"{}\"); }}",
    "def handler(event):\n    return {{'status': '{}'}}",
    "# cấu hình mẫu cho {}",
    "const value = compute('{}');",
    "log.info(\"processed {}\")",
]
EXT = [".rs", ".py", ".env", ".yaml", ".js", ".toml", ".json", ".sh"]


def main():
    dest = Path(sys.argv[1])
    per_type = int(sys.argv[2]) if len(sys.argv) > 2 else 40
    random.seed(20261126)
    (dest / "planted").mkdir(parents=True, exist_ok=True)
    (dest / "negative").mkdir(parents=True, exist_ok=True)
    truth = []
    for t, gen in TYPES.items():
        for i in range(per_type):
            ext = random.choice(EXT)
            rel = f"planted/{t}-{i:03d}{ext}"
            lines = [random.choice(FILLER).format(r(string.ascii_lowercase, 8)) for _ in range(random.randint(3, 30))]
            pos = len(lines)
            lines.append(gen())
            lines += [random.choice(FILLER).format(r(string.ascii_lowercase, 8)) for _ in range(random.randint(3, 30))]
            text = "\n".join(lines) + "\n"
            line_no = text.split("\n").index(lines[pos].split("\n")[0]) + 1
            (dest / rel).write_text(text)
            truth.append({"file": rel, "line": line_no, "type": t})
    neg_lines = 0
    for i in range(per_type * 5):
        rel = f"negative/n-{i:04d}{random.choice(EXT)}"
        lines = [random.choice(NEGATIVES)() for _ in range(20)]
        neg_lines += len(lines)
        (dest / rel).write_text("\n".join(lines) + "\n")
    (dest.parent / f"{dest.name}-truth.json").write_text(json.dumps({"planted": truth, "negative_lines": neg_lines}))
    print(f"đã sinh {len(truth)} mẫu ({len(TYPES)} loại x {per_type}), {neg_lines} dòng âm tính")


if __name__ == "__main__":
    main()
