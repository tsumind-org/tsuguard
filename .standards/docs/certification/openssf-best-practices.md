# OpenSSF Best Practices - tsumind-standards

Hồ sơ tự chứng nhận mức _passing_ trên [bestpractices.dev](https://www.bestpractices.dev/) theo `docs/CERTIFICATION.md` (ADR-0012).
Nguồn sự thật: [`openssf-best-practices.json`](openssf-best-practices.json) (công cụ `bp.cjs` điền từ tệp này); tệp này là bản cho người đọc.
Mỗi `Met` có bằng chứng kiểm được trên `main`; chỗ chưa đạt ghi `Unmet`/`N/A` trung thực.

_English: self-certification answers for the OpenSSF Best Practices passing level; every `Met` links to evidence on `main`._

- Hồ sơ: [17429](https://www.bestpractices.dev/projects/17429) (chủ hồ sơ: user 61041 = GitHub `tsumind-tsudev`)
- Đối chiếu: 03/12/2026, bộ quy ước 13.2.0
- **Kết quả**: NỘP 03/12/2026 sau khi PR #204 gộp vào `main` (`7843967`) ⇒ được cấp **passing** (100%; silver 15%)

| Tiêu chí | Trạng thái | Bằng chứng / justification |
| --- | --- | --- |
| `description_good` | Met | README.md has an English summary: the shared engineering conventions, design tokens, agent protocol and the sync/gate scripts used by every TsuMIND repository: https://github.com/tsumind-org/tsumind-standards/blob/main/README.md |
| `interact` | Met | README.md explains how to obtain the files (scripts/sync-standards.sh); CONTRIBUTING.md and the issue forms explain how to report bugs, propose changes and contribute: https://github.com/tsumind-org/tsumind-standards/blob/main/CONTRIBUTING.md |
| `contribution` | Met | CONTRIBUTING.md describes the pull request process (branch from main, tests, VERSION/CHANGELOG/MANIFEST, review): https://github.com/tsumind-org/tsumind-standards/blob/main/CONTRIBUTING.md |
| `contribution_requirements` | Met | CONTRIBUTING.md (section English) lists the acceptance requirements: tests for every behaviour change, check-standards.sh passing (including shellcheck with zero warnings), version and changelog updated, CI green and one approving review: https://github.com/tsumind-org/tsumind-standards/blob/main/CONTRIBUTING.md#english |
| `floss_license` | Met | GNU AGPL-3.0: https://github.com/tsumind-org/tsumind-standards/blob/main/LICENSE |
| `floss_license_osi` | Met | AGPL-3.0 is OSI approved; GitHub detects the license as AGPL-3.0. |
| `license_location` | Met | The license is in the standard location LICENSE at the repository root: https://github.com/tsumind-org/tsumind-standards/blob/main/LICENSE |
| `documentation_basics` | Met | docs/00-INDEX.md is the documentation map (by role), SYNC.md explains installation into a repository: https://github.com/tsumind-org/tsumind-standards/blob/main/docs/00-INDEX.md |
| `documentation_interface` | Met | The external interface is the set of scripts and files consumed by other repositories; usage is documented in docs/SYNC.md and in the header of each script (e.g. scripts/check-standards.sh, scripts/sync-standards.sh): https://github.com/tsumind-org/tsumind-standards/blob/main/docs/SYNC.md |
| `sites_https` | Met | The project home is the GitHub repository (https://github.com/tsumind-org/tsumind-standards), served only over HTTPS; the ecosystem site https://tsumind.com is HTTPS only. |
| `discussion` | Met | GitHub Issues and pull requests are public, searchable, URL-addressable and open to anyone with a GitHub account: https://github.com/tsumind-org/tsumind-standards/issues |
| `english` | Met | README.md, CONTRIBUTING.md and SECURITY.md have English sections and the bug report form accepts reports in English or Vietnamese: https://github.com/tsumind-org/tsumind-standards/blob/main/SECURITY.md#english-summary |
| `maintained` | Met | Actively maintained: more than 180 merged pull requests, several releases per week (latest v13.x): https://github.com/tsumind-org/tsumind-standards/pulls?q=is%3Apr+is%3Amerged |
| `repo_public` | Met | Public git repository on GitHub: https://github.com/tsumind-org/tsumind-standards |
| `repo_track` | Met | git records who changed what and when; every change goes through a pull request: https://github.com/tsumind-org/tsumind-standards/commits/main |
| `repo_interim` | Met | Every change, including work in progress, is pushed to branches and merged into main through pull requests in the public repository: https://github.com/tsumind-org/tsumind-standards/pulls?q=is%3Apr |
| `repo_distributed` | Met | git (a distributed version control system) on GitHub. |
| `version_unique` | Met | Each release has a unique version in VERSION and a git tag, e.g. 13.0.0, 13.0.1, 13.1.0: https://github.com/tsumind-org/tsumind-standards/releases |
| `version_semver` | Met | Semantic Versioning MAJOR.MINOR.PATCH, rules in docs/VERSIONING.md: https://github.com/tsumind-org/tsumind-standards/blob/main/docs/VERSIONING.md |
| `version_tags` | Met | Every release is an annotated git tag vX.Y.Z: https://github.com/tsumind-org/tsumind-standards/tags |
| `release_notes` | Met | CHANGELOG.md has human-readable notes for every version (breaking changes include upgrade steps) and each GitHub release repeats them: https://github.com/tsumind-org/tsumind-standards/blob/main/CHANGELOG.md |
| `release_notes_vulns` | N/A | No vulnerability with a CVE or similar public identifier has been fixed in this project. Such fixes would be named in CHANGELOG.md and published as a GitHub Security Advisory (SECURITY.md). |
| `report_process` | Met | Bug reports go to GitHub Issues using the bug report form: https://github.com/tsumind-org/tsumind-standards/issues/new/choose |
| `report_tracker` | Met | GitHub Issues with bug report, proposal and exception forms: https://github.com/tsumind-org/tsumind-standards/issues |
| `report_responses` | Met | No external bug report has been filed so far (all issues were opened by the maintainers); the maintainer reads every issue and acknowledges reports within days. |
| `enhancement_responses` | Met | No external enhancement request has been filed so far; the proposal form routes them to the maintainer, who answers each one (CONTRIBUTING.md). |
| `report_archive` | Met | GitHub Issues are public and searchable: https://github.com/tsumind-org/tsumind-standards/issues?q=is%3Aissue |
| `vulnerability_report_process` | Met | SECURITY.md describes how to report vulnerabilities (English summary included): https://github.com/tsumind-org/tsumind-standards/blob/main/SECURITY.md |
| `vulnerability_report_private` | Met | GitHub private vulnerability reporting is enabled: https://github.com/tsumind-org/tsumind-standards/security/advisories/new |
| `vulnerability_report_response` | Met | No vulnerability report was received in the last 6 months. SECURITY.md commits to an acknowledgement within 72 hours and an initial assessment within 7 days. |
| `build` | Met | The only generated artefacts are built with scripts in the repository: node scripts/build-tokens.mjs (design tokens to CSS), node assets/brand/tsumind/build.mjs (logo set) and scripts/make-manifest.sh (MANIFEST.sha256); CI checks they are up to date: https://github.com/tsumind-org/tsumind-standards/actions/workflows/standards.yml |
| `build_common_tools` | Met | Standard tools only: bash, Node.js (no npm dependencies), Python 3 and coreutils sha256sum. |
| `build_floss_tools` | Met | bash, Node.js, Python and GNU coreutils are FLOSS. |
| `test` | Met | Automated test suites for every gate and tool: scripts/test-*.sh (naming, network egress, CI waiter, security scan, inventory, machine accounts, CODEOWNERS, upstream exemption, ignored source, app integrity, central login), Python tests for the agent hooks and node --test for the copyright gate: https://github.com/tsumind-org/tsumind-standards/blob/main/scripts |
| `test_invocation` | Met | Each suite is a standard executable (./scripts/test-<name>.sh, python3 scripts/agent-hooks/test-<name>.py, node --test); the full list is the CI workflow: https://github.com/tsumind-org/tsumind-standards/blob/main/.github/workflows/standards.yml |
| `test_most` | Met | Every gate in scripts/check-standards.sh and every reusable tool (ci-cho, gh-ra-quet, kiem-tai-khoan-may, projects-inventory, agent hooks) has a test suite with positive and negative cases; only one-off migration helpers in scripts/b11 are untested. |
| `test_continuous_integration` | Met | GitHub Actions runs every test suite and the gate on every pull request and push to main; the checks are required before merge: https://github.com/tsumind-org/tsumind-standards/actions/workflows/standards.yml |
| `test_policy` | Met | CONTRIBUTING.md: changes to the behaviour of a script or gate MUST come with a test case in the same pull request, and bug fixes with a regression test: https://github.com/tsumind-org/tsumind-standards/blob/main/CONTRIBUTING.md |
| `tests_are_added` | Met | Recent changes added tests with the code, e.g. #202 (ghi-github-guard hook, 29 cases), the RQ1 security scan (test-gh-ra-quet.sh) and the CI waiter fixes (test-ci-cho.sh, 22 cases): https://github.com/tsumind-org/tsumind-standards/pull/202 |
| `tests_documented_added` | Met | The test requirement is written in CONTRIBUTING.md and the pull request template: https://github.com/tsumind-org/tsumind-standards/blob/main/CONTRIBUTING.md |
| `warnings` | Met | scripts/check-standards.sh section 6e runs shellcheck -S warning on every shell script in CI; scripts are also syntax-checked with bash -n; JavaScript and GitHub Actions are analysed by CodeQL: https://github.com/tsumind-org/tsumind-standards/blob/main/scripts/check-standards.sh |
| `warnings_fixed` | Met | All shellcheck warnings were fixed (0 warnings) and the gate fails on any new one, so warnings are fixed before merge. |
| `warnings_strict` | Met | shellcheck runs at severity warning and any finding fails the gate (zero tolerance). |
| `know_secure_design` | Met | The maintainer documents the threat model and secure design principles (least privilege, defence in depth, fail closed, pinned dependencies, no secrets in repositories): https://github.com/tsumind-org/tsumind-standards/blob/main/docs/THREAT_MODEL.md and https://github.com/tsumind-org/tsumind-standards/blob/main/docs/SECURITY_BASELINE.md |
| `know_common_errors` | Met | docs/SECURITY_BASELINE.md covers the common errors relevant to this project and their mitigations: secret leakage (Zero Secret Exposure hook, gitleaks, push protection), supply chain (actions pinned by SHA, checksum-verified binaries, no curl-pipe-to-shell), shell injection and quoting (shellcheck), over-privileged tokens: https://github.com/tsumind-org/tsumind-standards/blob/main/docs/SECURITY_BASELINE.md |
| `crypto_published` | Met | The only cryptographic operation is SHA-256 (FIPS 180-4) for file integrity (MANIFEST.sha256). |
| `crypto_call` | Met | No cryptography is implemented: the scripts call sha256sum/shasum from the system: https://github.com/tsumind-org/tsumind-standards/blob/main/scripts/sync-standards.sh |
| `crypto_floss` | Met | sha256sum (GNU coreutils) and shasum (Perl) are FLOSS. |
| `crypto_keylength` | N/A | The project does not create or use cryptographic keys; it only computes SHA-256 digests. |
| `crypto_working` | Met | No broken algorithm is used; SHA-256 only. |
| `crypto_weaknesses` | Met | No algorithm with known serious weaknesses (SHA-1, MD5) is used; SHA-256 only. |
| `crypto_pfs` | N/A | The project does not implement network protocols; downloads go over HTTPS provided by GitHub. |
| `crypto_password_storage` | N/A | The project does not store passwords. |
| `crypto_random` | N/A | The project does not generate keys, nonces or other security-sensitive random values. |
| `delivery_mitm` | Met | Delivery is over HTTPS only (GitHub, codeload.github.com, raw.githubusercontent.com) and sync-standards.sh verifies the download against MANIFEST.sha256 before use: https://github.com/tsumind-org/tsumind-standards/blob/main/scripts/sync-standards.sh |
| `delivery_unsigned` | Met | Hashes are never retrieved over plain HTTP: MANIFEST.sha256 comes inside the same HTTPS download from GitHub. |
| `vulnerabilities_fixed_60_days` | Met | No unpatched vulnerability of medium or higher severity: 0 open Dependabot alerts, 0 open CodeQL alerts and 0 open secret scanning alerts (checked 03/12/2026). |
| `vulnerabilities_critical_fixed` | Met | No critical vulnerability has been reported; SECURITY.md commits to a fix within 14 days for critical/high issues. |
| `no_leaked_credentials` | Met | No valid credentials in the repository: gitleaks scans the full history on every push and pull request, GitHub secret scanning with push protection is enabled: https://github.com/tsumind-org/tsumind-standards/actions/workflows/security.yml |
| `static_analysis` | Met | CodeQL (javascript-typescript and actions) on every push, pull request and weekly, shellcheck in the gate, and OpenSSF Scorecard: https://github.com/tsumind-org/tsumind-standards/actions/workflows/security.yml |
| `static_analysis_common_vulnerabilities` | Met | CodeQL security queries look for injection, path traversal, insecure workflow patterns (actions) and similar vulnerabilities. |
| `static_analysis_fixed` | Met | 0 open CodeQL alerts; findings are fixed or dismissed with a written reason (docs/THREAT_MODEL.md, accepted residual risks): https://github.com/tsumind-org/tsumind-standards/security/code-scanning |
| `static_analysis_often` | Met | CodeQL runs on every push and pull request and weekly; shellcheck runs on every pull request. |
| `dynamic_analysis` | Unmet | No fuzzer or dynamic analysis tool is run. The project ships shell/Node/Python scripts without parsing untrusted binary input; behaviour is covered by the test suites instead (docs/THREAT_MODEL.md, accepted residual risks). |
| `dynamic_analysis_unsafe` | N/A | No memory-unsafe language (C/C++) is used; all code is bash, Node.js and Python. |
| `dynamic_analysis_enable_assertions` | Met | The scripts validate their inputs and exit non-zero on any failed check (most run with set -euo pipefail; the gate collects every failure and then exits 1); the test suites assert these checks with negative cases. |
| `dynamic_analysis_fixed` | Met | No exploitable medium or higher vulnerability has been found by testing; any finding would be fixed and turned into a regression test (CONTRIBUTING.md). |

Tổng: 60 Met, 6 N/A, 1 Unmet (`dynamic_analysis` là SUGGESTED, không chặn mức passing).
