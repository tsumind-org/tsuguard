#!/usr/bin/env bash
# check-dau-vet-ai.sh - cổng "không dấu vết AI" (AGENT_PROTOCOL.md 6.1, HD-0017). Logic ở check-dau-vet-ai.py cùng thư mục.
exec python3 -I -X utf8 "$(dirname "${BASH_SOURCE[0]}")/check-dau-vet-ai.py" "$@"
