# OpenSSF Best Practices - Tsu Guard

Hồ sơ tự chứng nhận mức passing trên bestpractices.dev, theo `.standards/docs/CERTIFICATION.md`. Nguồn để điền là
[`openssf-best-practices.json`](openssf-best-practices.json); bảng dưới là bản cho người đọc. Chỗ chưa đạt ghi `Unmet`.

- **Trạng thái**: passing 100% (nộp 26/12/2026), hồ sơ 18734: <https://www.bestpractices.dev/projects/18734>
- **Đối chiếu**: 26/12/2026, bản 26.12.2401
- **Còn `Unmet`**: `test_most` (chưa đo độ phủ), `build_floss_tools` (bản Windows liên kết bằng MSVC). Cả hai không chặn
  passing. Mức kế là silver (đang 15%)

| Tiêu chí | Trạng thái | Bằng chứng |
| --- | --- | --- |
| `description_good` | Met | The website and README.md say what Tsu Guard does in Vietnamese; CONTRIBUTING.md has an English summary: a Windows background app (including WSL) that warns before a secret leaves the machine: https://guard.tsumind.com/ and https://github.com/tsumind-org/tsuguard/blob/main/CONTRIBUTING.md#english |
| `interact` | Met | The website links to the download; CONTRIBUTING.md explains how to report bugs, propose features and contribute: https://github.com/tsumind-org/tsuguard/blob/main/CONTRIBUTING.md#english |
| `contribution` | Met | CONTRIBUTING.md describes the process: ask first with a feature request, branch from main, pull request, required CI checks, one approval, squash merge. Outside code needs a written relicensing agreement: https://github.com/tsumind-org/tsuguard/blob/main/CONTRIBUTING.md#english |
| `contribution_requirements` | Met | CONTRIBUTING.md lists the requirements: rustfmt, clippy with zero warnings, all tests, tests for every behaviour change, fuzz targets for parsers of untrusted input, no unsafe Rust outside one crate: https://github.com/tsumind-org/tsuguard/blob/main/CONTRIBUTING.md#english |
| `floss_license` | Met | GNU Affero General Public License v3.0 only: https://github.com/tsumind-org/tsuguard/blob/main/LICENSE |
| `floss_license_osi` | Met | AGPL-3.0-only is OSI approved; GitHub detects the license as AGPL-3.0. |
| `license_location` | Met | LICENSE at the repository root, notices in NOTICE: https://github.com/tsumind-org/tsuguard/blob/main/LICENSE |
| `documentation_basics` | Met | README.md (what it is, download, commands to try it), docs/ARCHITECTURE.md and docs/THREAT_MODEL.md, in Vietnamese; the command line lists its commands with --help: https://github.com/tsumind-org/tsuguard/blob/main/README.md |
| `documentation_interface` | Met | tsuguard --help lists the commands, their user-facing options and the exit codes; the design is in docs/ARCHITECTURE.md: https://github.com/tsumind-org/tsuguard/blob/main/docs/ARCHITECTURE.md |
| `sites_https` | Met | The website (https://guard.tsumind.com), the repository and the downloads on GitHub Releases are served over HTTPS; the website sends HSTS. |
| `discussion` | Met | GitHub Issues and pull requests are public, searchable and URL-addressable: https://github.com/tsumind-org/tsuguard/issues |
| `english` | Met | CONTRIBUTING.md has an English section (summary, bug reports, security reports, contributing) and the issue forms accept English. The product and the other documents are in Vietnamese: https://github.com/tsumind-org/tsuguard/blob/main/CONTRIBUTING.md#english |
| `maintained` | Met | Actively maintained: 88 merged pull requests as of 26/12/2026, first release 26.12.2401 on 24/12/2026: https://github.com/tsumind-org/tsuguard/pulls?q=is%3Apr+is%3Amerged |
| `repo_public` | Met | Public git repository on GitHub: https://github.com/tsumind-org/tsuguard |
| `repo_track` | Met | git records who changed what and when: https://github.com/tsumind-org/tsuguard/commits/main |
| `repo_interim` | Met | Changes are pushed to branches and merged into main through pull requests in the public repository between releases: https://github.com/tsumind-org/tsuguard/pulls?q=is%3Apr |
| `repo_distributed` | Met | git. |
| `version_unique` | Met | Each release has a unique version YY.M.DDNN (year, month, day and sequence number), e.g. 26.12.2401: https://github.com/tsumind-org/tsuguard/releases |
| `version_semver` | Met | Calendar Versioning: YY.M.DDNN. |
| `version_tags` | Met | Each release has a git tag vYY.M.DDNN: https://github.com/tsumind-org/tsuguard/tags |
| `release_notes` | Met | CHANGELOG.md has human-readable notes for each release: https://github.com/tsumind-org/tsuguard/blob/main/CHANGELOG.md |
| `release_notes_vulns` | N/A | No publicly known vulnerability with a CVE or similar identifier has been fixed in a release of this project. |
| `report_process` | Met | Bug reports use the GitHub issue form: https://github.com/tsumind-org/tsuguard/issues/new/choose |
| `report_tracker` | Met | GitHub Issues: https://github.com/tsumind-org/tsuguard/issues |
| `report_responses` | Met | No bug report has been filed by users so far, so none is unanswered. |
| `enhancement_responses` | Met | No enhancement request has been filed by users so far, so none is unanswered. |
| `report_archive` | Met | GitHub Issues are public and searchable: https://github.com/tsumind-org/tsuguard/issues?q=is%3Aissue |
| `vulnerability_report_process` | Met | Published on the website and in SECURITY.md, with an English summary in CONTRIBUTING.md: https://guard.tsumind.com/security/ and https://github.com/tsumind-org/tsuguard/blob/main/SECURITY.md |
| `vulnerability_report_private` | Met | Private email to security@tsumind.com (SECURITY.md); GitHub private vulnerability reporting is also enabled: https://github.com/tsumind-org/tsuguard/blob/main/SECURITY.md |
| `vulnerability_report_response` | Met | No vulnerability report was received in the last 6 months. SECURITY.md commits to an acknowledgement within 72 hours. |
| `build` | Met | cargo build for the engine and command line, npm and the Tauri CLI for the tray app; toolchain and dependencies are pinned. CI builds both on every relevant change: https://github.com/tsumind-org/tsuguard/blob/main/.github/workflows/ci.yml |
| `build_common_tools` | Met | cargo, npm, Tauri and NSIS. |
| `build_floss_tools` | Unmet | The released Windows binaries are linked with the Microsoft MSVC toolchain, which is not FLOSS. The other tools (Rust, Node.js, Tauri, NSIS) are, and the engine and command line build with FLOSS tools only on Linux. |
| `test` | Met | Automated tests: more than 250 Rust tests, plus Vitest and Playwright tests for the tray app, run by CI and documented in CONTRIBUTING.md: https://github.com/tsumind-org/tsuguard/blob/main/.github/workflows/ci.yml |
| `test_invocation` | Met | Standard commands: cargo test --workspace and npm test: https://github.com/tsumind-org/tsuguard/blob/main/CONTRIBUTING.md#english |
| `test_most` | Unmet | Tests cover each main component, but statement or branch coverage is not measured, so no figure is claimed. |
| `test_continuous_integration` | Met | GitHub Actions runs the checks on every pull request and every push to main; seven checks are required before merge: https://github.com/tsumind-org/tsuguard/actions/workflows/ci.yml |
| `test_policy` | Met | CONTRIBUTING.md: every new feature or behaviour change MUST add automated tests in the same pull request, every bug fix a regression test: https://github.com/tsumind-org/tsuguard/blob/main/CONTRIBUTING.md#english |
| `tests_are_added` | Met | Recent example: pull request 88 (signed update description and release workflow) added tests with the code: https://github.com/tsumind-org/tsuguard/pull/88 |
| `tests_documented_added` | Met | Written in CONTRIBUTING.md: https://github.com/tsumind-org/tsuguard/blob/main/CONTRIBUTING.md#english |
| `warnings` | Met | rustc and clippy run in CI with -D warnings on all targets; TypeScript is type-checked: https://github.com/tsumind-org/tsuguard/blob/main/.github/workflows/ci.yml |
| `warnings_fixed` | Met | CI fails on any rustc or clippy warning, so warnings are fixed before merge. |
| `warnings_strict` | Met | Every rustc and clippy warning is an error, and unsafe code is forbidden in the workspace except in one crate that wraps Windows API calls. |
| `know_secure_design` | Met | The threat model (STRIDE) records the design decisions: local processing, a local socket restricted to its owner, updates rejected without a valid signature, every scanned repository treated as hostile. The Git and agent hooks deliberately fail open on internal errors so that they never block work: https://github.com/tsumind-org/tsuguard/blob/main/docs/THREAT_MODEL.md |
| `know_common_errors` | Met | The threat model covers the errors common to this kind of software and their mitigations: secrets leaking into logs, hostile repository files, regular expression denial of service, update tampering and downgrade, script injection into the tray window: https://github.com/tsumind-org/tsuguard/blob/main/docs/THREAT_MODEL.md |
| `crypto_published` | Met | Published algorithms only: TLS, Ed25519, SHA-256, HMAC-SHA-256, Argon2id and XChaCha20-Poly1305. |
| `crypto_call` | Met | No cryptographic algorithm is implemented here: ring, rustls, sha2 and hmac are used directly, dryoc provides Argon2id and XChaCha20-Poly1305 through the tsubak crate, and Windows DPAPI protects the local key. |
| `crypto_floss` | Met | ring, rustls, sha2, hmac, dryoc and tsubak are FLOSS. |
| `crypto_keylength` | Met | Ed25519 (128-bit security), 256-bit HMAC and XChaCha20-Poly1305 keys and SHA-256 meet the NIST minimums through 2030. |
| `crypto_working` | Met | No broken algorithm is used by default or offered as an option. |
| `crypto_weaknesses` | Met | No algorithm or mode with known serious weaknesses such as SHA-1 or CBC in SSH is used by the project's security mechanisms. |
| `crypto_pfs` | Met | The only network protocol is HTTPS through rustls, which supports only ephemeral ECDHE key exchange. |
| `crypto_password_storage` | N/A | The software does not store passwords to authenticate users. |
| `crypto_random` | Met | Keys and nonces come from the operating system random number generator through getrandom. |
| `delivery_mitm` | Met | Downloads use HTTPS. The updater also checks an Ed25519 signature and the SHA-256 of the package before installing: https://github.com/tsumind-org/tsuguard/blob/main/docs/adr/0013-updater-chi-e1-e2.md |
| `delivery_unsigned` | Met | SHA256SUMS.txt is served over HTTPS from GitHub Releases, and the updater takes the hash from a signed description. |
| `vulnerabilities_fixed_60_days` | Met | No known unpatched vulnerability of medium or higher severity: 0 open Dependabot alerts and 0 open CodeQL alerts on 26/12/2026; cargo audit and npm audit run in CI. |
| `vulnerabilities_critical_fixed` | Met | No critical vulnerability has been reported; SECURITY.md commits to a fix within 14 days: https://github.com/tsumind-org/tsuguard/blob/main/SECURITY.md |
| `no_leaked_credentials` | Met | No valid credential of this project is in the repository. gitleaks scans the full history in CI; GitHub secret scanning and push protection are on: https://github.com/tsumind-org/tsuguard/blob/main/.github/workflows/ci.yml |
| `static_analysis` | Met | CodeQL (Rust, TypeScript, Python, GitHub Actions) and clippy: https://github.com/tsumind-org/tsuguard/blob/main/.github/workflows/ci.yml |
| `static_analysis_common_vulnerabilities` | Met | CodeQL runs its extended security query suite. |
| `static_analysis_fixed` | Met | 0 open CodeQL alerts on 26/12/2026. |
| `static_analysis_often` | Met | CodeQL and clippy run on every pull request and every push to main. |
| `dynamic_analysis` | Met | cargo-fuzz (libFuzzer with AddressSanitizer) runs 11 targets: scanned content, rules, patches, repository configuration, IPC requests, history lines, key file header, archive listings and .tsubak files. It runs on pull requests that change the related code and is scheduled weekly: https://github.com/tsumind-org/tsuguard/blob/main/.github/workflows/fuzz-git.yml |
| `dynamic_analysis_unsafe` | N/A | The project's own code contains no C or C++: it is Rust and TypeScript, with Python, JavaScript, PowerShell and shell scripts. Unsafe Rust is limited to one crate that wraps Windows API calls. SQLite is included as an unmodified third-party library. |
| `dynamic_analysis_enable_assertions` | Met | The fuzz targets are built with debug assertions (cargo fuzz -a): https://github.com/tsumind-org/tsuguard/blob/main/fuzz/run.sh |
| `dynamic_analysis_fixed` | Met | Dynamic analysis has found no unfixed vulnerability of medium or higher severity. |
