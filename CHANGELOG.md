# Changelog

All notable changes to this project are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html). Entries are generated from
[Conventional Commits](https://www.conventionalcommits.org/) by release-please and reviewed by a human.

## [0.7.2](https://github.com/Panacota96/rv-hashinv/compare/v0.7.1...v0.7.2) (2026-12-28)


### Bug Fixes

* **core:** also refuse linked log and report folders inside the evidence ([#58](https://github.com/Panacota96/rv-hashinv/issues/58)) ([750c61d](https://github.com/Panacota96/rv-hashinv/commit/750c61d4dec887c100c4d1aa756898d7d778e99b))
* **core:** follow links after a missing folder in the output path ([#59](https://github.com/Panacota96/rv-hashinv/issues/59)) ([845ec94](https://github.com/Panacota96/rv-hashinv/commit/845ec94039df7fa617c7ff8a805a51977c1fa8fe))
* **gui:** end the audit log when the window closes during a run ([#54](https://github.com/Panacota96/rv-hashinv/issues/54)) ([83dd80d](https://github.com/Panacota96/rv-hashinv/commit/83dd80df886955e339963ac44e28f89b46a2fd50))
* **gui:** show what was found and never write into the evidence ([#55](https://github.com/Panacota96/rv-hashinv/issues/55)) ([7f67a94](https://github.com/Panacota96/rv-hashinv/commit/7f67a941d9e628abe0ce8b41bb2feeea88b9a4f5))
* keep the review log and registered paths on the named folder ([#62](https://github.com/Panacota96/rv-hashinv/issues/62)) ([d1b5907](https://github.com/Panacota96/rv-hashinv/commit/d1b5907bd2dfc74a5153b0824520f57d1227167e))
* name an RV Triage package of an unknown format ([#61](https://github.com/Panacota96/rv-hashinv/issues/61)) ([697c778](https://github.com/Panacota96/rv-hashinv/commit/697c7787d86766dae2549961d257b3fe9b5ebf1a))
* stricter case-folder checks ([#60](https://github.com/Panacota96/rv-hashinv/issues/60)) ([35e2ca1](https://github.com/Panacota96/rv-hashinv/commit/35e2ca12a0b8de5f8f95c30ac3067d4064183701))

## [0.7.1](https://github.com/Panacota96/rv-hashinv/compare/v0.7.0...v0.7.1) (2026-12-23)


### Bug Fixes

* **gui:** never show a run under another case ([#53](https://github.com/Panacota96/rv-hashinv/issues/53)) ([d02b79e](https://github.com/Panacota96/rv-hashinv/commit/d02b79e6eda7ebe13cd53715144a1d6b45650868))
* report dead workers, skipped links and files dropped during a run ([#51](https://github.com/Panacota96/rv-hashinv/issues/51)) ([3b0c5ed](https://github.com/Panacota96/rv-hashinv/commit/3b0c5ed259451186531a14211787e86c091f9388))

## [0.7.0](https://github.com/Panacota96/rv-hashinv/compare/v0.6.5...v0.7.0) (2026-12-20)


### Features

* **core:** record missing Triage outputs in collection links ([#49](https://github.com/Panacota96/rv-hashinv/issues/49)) ([87637d6](https://github.com/Panacota96/rv-hashinv/commit/87637d6712243e0704617b1b751036adb216aac9))
* **gui:** in-app How to use help (R-045) ([#45](https://github.com/Panacota96/rv-hashinv/issues/45)) ([3cd3add](https://github.com/Panacota96/rv-hashinv/commit/3cd3addaaebded42f501385f435917aaff86a29d))

## [0.6.5](https://github.com/Panacota96/rv-hashinv/compare/v0.6.4...v0.6.5) (2026-12-15)


### Bug Fixes

* **core:** compare log paths case-insensitively on Windows (R-047) ([#44](https://github.com/Panacota96/rv-hashinv/issues/44)) ([3032e23](https://github.com/Panacota96/rv-hashinv/commit/3032e235cd4c465d8021299e9bbcd40d703769bb))
* **gui:** open links in the browser ([#41](https://github.com/Panacota96/rv-hashinv/issues/41)) ([57608fd](https://github.com/Panacota96/rv-hashinv/commit/57608fd1072e22e418930d0699a65bedd31f4d77))

## [0.6.4](https://github.com/Panacota96/rv-hashinv/compare/v0.6.3...v0.6.4) (2026-12-08)


### Bug Fixes

* **deps:** bump serde_json to 1.0.157 for RUSTSEC-2026-0649/0650 (R-036) ([#40](https://github.com/Panacota96/rv-hashinv/issues/40)) ([16e5757](https://github.com/Panacota96/rv-hashinv/commit/16e5757a5fe9ac944300b343209bcc85d41f5b9b))
* **deps:** bump yanked pin-project-lite 0.2.17 to 0.2.19 (R-034) ([#38](https://github.com/Panacota96/rv-hashinv/issues/38)) ([82233ba](https://github.com/Panacota96/rv-hashinv/commit/82233ba29cd4fa4de49893defa5cbf23959693c3))

## [0.6.3](https://github.com/Panacota96/rv-hashinv/compare/v0.6.2...v0.6.3) (2026-11-25)


### Bug Fixes

* **trust:** accept leap seconds only at 23:59:60; test imprint and nonce bounds ([#34](https://github.com/Panacota96/rv-hashinv/issues/34)) ([39c9dcb](https://github.com/Panacota96/rv-hashinv/commit/39c9dcb5438e653589ecd64dcf6e41c2de2b8a45))
* **trust:** reject malformed timestamp times instead of panicking; require the nonce ([#32](https://github.com/Panacota96/rv-hashinv/issues/32)) ([acf5386](https://github.com/Panacota96/rv-hashinv/commit/acf538699feb9c6b9d091573f0a5fe7a10fc9fb1))

## [0.6.2](https://github.com/Panacota96/rv-hashinv/compare/v0.6.1...v0.6.2) (2026-11-24)


### Performance Improvements

* **verify:** stream the audit log instead of holding every entry ([#29](https://github.com/Panacota96/rv-hashinv/issues/29)) ([e90bde3](https://github.com/Panacota96/rv-hashinv/commit/e90bde3744bebc58656b70f69c3a442ee28ce187))

## [0.6.1](https://github.com/Panacota96/rv-hashinv/compare/v0.6.0...v0.6.1) (2026-11-23)


### Bug Fixes

* **analyzer:** confirm the 2-byte MZ and GZIP signatures before reporting them ([#27](https://github.com/Panacota96/rv-hashinv/issues/27)) ([bf2b8c8](https://github.com/Panacota96/rv-hashinv/commit/bf2b8c819232048b509e92d34ba9083e3a7ee073))

## [0.6.0](https://github.com/Panacota96/rv-hashinv/compare/v0.5.1...v0.6.0) (2026-11-21)


### Features

* **update:** check for a newer release (update-check, start-up banner) ([#25](https://github.com/Panacota96/rv-hashinv/issues/25)) ([8fdedcb](https://github.com/Panacota96/rv-hashinv/commit/8fdedcbbc6c49d81bdf33984afc12c8d193fdd69))

## [0.5.1](https://github.com/Panacota96/rv-hashinv/compare/v0.5.0...v0.5.1) (2026-11-19)


### Bug Fixes

* **deps:** drop the unmaintained chrono dependency (RUSTSEC-2026-0543); every date written or read is golden-tested byte-identical ([4eba5c3](https://github.com/Panacota96/rv-hashinv/commit/4eba5c3074769acab1b361c4f85bc2c75c85f45d))

## [0.5.0](https://github.com/Panacota96/rv-hashinv/compare/v0.4.2...v0.5.0) (2026-11-17)


### Features

* **core:** link an RV Triage package to its collection at intake ([#21](https://github.com/Panacota96/rv-hashinv/issues/21)) ([50664c8](https://github.com/Panacota96/rv-hashinv/commit/50664c855e61b1421b34089f417bcaad3d691703))

## [0.4.2](https://github.com/Panacota96/rv-hashinv/compare/v0.4.1...v0.4.2) (2026-11-14)


### Bug Fixes

* **core:** late audit entries and redirected run folders cannot hide an edited output ([b134c05](https://github.com/Panacota96/rv-hashinv/commit/b134c0522c270a928031adde8d9e8254f82d13c7))
* **core:** re-hash the outputs a run's audit log records in verify-log and verify-case ([2473c71](https://github.com/Panacota96/rv-hashinv/commit/2473c71e12810b291e75d9fcc18faacaca049b20))
* verify-log and verify-case re-hash the outputs the audit log records ([e4c26ba](https://github.com/Panacota96/rv-hashinv/commit/e4c26bae4ed6412ea724459936499409fb37c015))

## [0.4.1](https://github.com/Panacota96/rv-hashinv/compare/v0.4.0...v0.4.1) (2026-11-10)


### Bug Fixes

* **security:** patch dependency advisories, blind RSA signing, check advisories in CI ([972f905](https://github.com/Panacota96/rv-hashinv/commit/972f905c61f5b4838c74d351ae759b37e8f899ee))
* **security:** patch dependency advisories, blind RSA signing, check advisories in CI ([ac7ed82](https://github.com/Panacota96/rv-hashinv/commit/ac7ed8286aff57ca6246cfac926d028d981ffd58))

## [0.4.0](https://github.com/Panacota96/rv-hashinv/compare/v0.3.1...v0.4.0) (2026-11-10)


### Features

* **cli:** describe --json prints the tool's self-description for RV Hub ([38067db](https://github.com/Panacota96/rv-hashinv/commit/38067dbe0535c4da73e1085a149f5a883589cdf6))
* **gui:** --case-dir DIR presets the case folder when RV Hub launches the app ([c9c8410](https://github.com/Panacota96/rv-hashinv/commit/c9c8410ce7382409a50c05de4a58e50f56423669))


### Bug Fixes

* **trust:** drive timestamp checks from the audit log; RFC 3161/5280 TSA path rules ([717a0dd](https://github.com/Panacota96/rv-hashinv/commit/717a0dd5ecf535a122294a3f48ea767cf931dca9))
* **trust:** verify the TSA CMS signature and, with --tsa-ca, its chain ([d600829](https://github.com/Panacota96/rv-hashinv/commit/d60082927de79a091d807205c01d184e9b01d8b9))
* **trust:** verify the TSA CMS signature and, with --tsa-ca, its chain ([09c8b33](https://github.com/Panacota96/rv-hashinv/commit/09c8b33b577c4214b76cf105c769c6d7bdf04586))

## [0.3.1](https://github.com/Panacota96/rv-hashinv/compare/v0.3.0...v0.3.1) (2026-10-27)


### Bug Fixes

* **windows:** Rakvor icon on the executables, shortcuts and window title bar ([b6bf710](https://github.com/Panacota96/rv-hashinv/commit/b6bf710ec8040ae84cb23430f013d09fff69e543))

## [0.3.0](https://github.com/Panacota96/rv-hashinv/compare/v0.2.0...v0.3.0) (2026-10-27)


### Features

* case folder, docs (theory, admissibility, installation, usage), source-auditable licence and review fixes ([7bdacf7](https://github.com/Panacota96/rv-hashinv/commit/7bdacf7551ab91b9cd2f2a2cb695a47075033b97))
* case folder, signed releases and full documentation set ([4254722](https://github.com/Panacota96/rv-hashinv/commit/42547223c9f94c807ef5302af4ec89832c0ee567))


### Bug Fixes

* **release:** keep the product version out of the lockfile ([0fe16c5](https://github.com/Panacota96/rv-hashinv/commit/0fe16c5fde58583e375b79fa218fa897bba8b315))

## [Unreleased]

### Fixed
- Timestamp verification (`verify-log`, `verify-case`) is driven by the audit log's `timestamp_obtained`
  entries: deleting a token's `timestamp-<SEQ>.json` no longer skips its signature and chain checks (with `--tsa-ca`
  an untrusted TSA passed that way). A recorded token whose `.tsr` or `.json` is missing, or whose metadata disagrees
  with the entry, is a problem (exit 3); a token file that nothing records is checked too, or is a problem when it
  cannot be.
- The TSA certificate's extended key usage must be critical and contain only `id-kp-timeStamping` (RFC 3161 §2.3),
  as in rv-certcheck.
- `--tsa-ca` path validation enforces `pathLenConstraint` (anchor included, self-issued certificates not counted),
  `keyCertSign` for issuers with keyUsage, directoryName name constraints, and rejects unsupported critical
  extensions on any certificate of the path (policy processing and other name forms are not implemented: such
  chains fail closed). Path building tries every candidate issuer and anchor (cross-signed intermediates, renewed
  anchors, self-issued key-rollover intermediates), at most 8 certificates deep, without loops. Tested against 34
  fixture chains cross-checked with `openssl verify -purpose timestampsign` (`tests/fixtures/tsa-chains`).
- Docs: the `openssl ts -verify` cross-check is labelled a signature/chain check; revocation of the TSA certificate
  is never checked by the tool and must be established from CRL/OCSP evidence covering genTime.
- `verify-log` and `verify-case` now verify the TSA's CMS signature on every RFC 3161 token (signer certificate
  in the token, ESS signing-certificate binding, message digest over TSTInfo, RSA PKCS#1 v1.5 signature,
  `timeStamping` key usage); before, a token with an altered signature was reported intact. `verify-log --tsa-ca
  <PEM>` also validates the TSA certificate chain at genTime; without it the output says "chain not checked".
  Unreadable bundle: exit 1; signature or chain failure: exit 3. Revocation is not checked; RSA signers only.

### Added
- `verify-log` checks truncation against the records kept outside the log: the RFC 3161 timestamp (`covers_seq`)
  and, for a run in a case folder, the audit head recorded at `run_finished` in the case log; it names the anchor
  or prints `truncation not detectable without a timestamp or case record`.
- `verify-case --rehash`: re-hashes every registered item still reachable and compares it with the registry (exit 3
  on a difference).
- Reports print the signer's certificate SHA-256 fingerprint next to the subject (`run.pdf_signer_certificate_sha256`
  in the JSON).
- `tests/golden/`: a case folder written by the other profile, verified in CI (`regenerate.py` rebuilds it).
- The trust test validates every signed PDF with pyHanko (`tests/validate_pdf_signature.py`).
- Shared case folder (`--case-dir DIR`, `--evidence E0001,…`): the run writes to `<CASE>/runs/rv-hashinv/<RUN-ID>/`,
  registers every hashed file in `evidence/registry.json` (evidence ids E0001…, intake role) and records
  `run_started` / `evidence_registered` / `run_finished` in the hash-chained `case-log.jsonl` under `case-log.lock`.
  Analysis role (for scaffolded tools, `CASE_ROLE`): verifies every item against the registry with findings
  `EVIDENCE_HASH_MISMATCH_WITH_CASE` (high) and `EVIDENCE_NOT_IN_CASE_REGISTRY` (medium). See docs/case-folder.md.
- `rv-hashinv verify-case <CASE>`: case log, registry digest, every run's audit chain and the cross-links (exit 0/3).
- Reports show the evidence id per item; custody forms use the case id and intake date; schemas for `case.json`
  and `registry.json`. GUI: "Case folder" field (output folder derived and locked) and evidence ids in the result.
- RFC 3161 trusted timestamp of the audit chain head on every run (`--tsa-url`, `--no-timestamp`); offline runs log
  `timestamp_pending` and `rv-hashinv timestamp <log folder>` adds the token later; `verify-log` checks tokens.
- PDF reports signed with the examiner's certificate (`--sign-cert`, `--sign-pass-env`); password never logged.
- Chain-of-custody form per item for Colombia (ES) or France (FR) plus English (`--jurisdiction co|fr`).
- Rakvor brand on reports, GUI and installer; GUI interface language ES/EN/FR switchable in the window.
- Code-signing step in the release workflow (runs when the signing secrets are set).

### Fixed
- `verify-log` help no longer claims it detects truncation on its own.
- Items are numbered identically in both profiles: sorted by the normalised path, bytewise (UTF-8).
- `timestamp` on a folder without `audit.jsonl` exits 3 with a clear message.
- `examples/sample/run.sh` and `run.ps1` compare the tool's `hashes.csv` with `expected_hashes.csv` and fail on a
  difference; `tests/verify_chain.py` reports a missing `hashes.csv` and still checks the chain.
- The certificate password prompt no longer echoes (rpassword).
- An `--input-list` file starting with a UTF-8 BOM is read correctly.
- The PDF signer locates its placeholder inside its own signature dictionary, never in page text.
- CI and release install the toolchain pinned in `rust-toolchain.toml` instead of `stable`.
- Item reports no longer list every duplicate partner (capped at 10), keeping 50k-file runs small.

### Documentation
- `docs/theory.md` (plain-language Part A, expert Part B with real computed values: dual hashing, magic bytes,
  duplicates, hash chain, case folder cross-links, RFC 3161 request layout, signed PDF byte range, custody forms,
  determinism), `docs/admissibility.md` (Colombia, France/EU, ISO/IEC, US/UK mapping from research pass 2, gap list G1–G26, examiner
  checklist), `docs/installation.md` (release verification, build from source for auditors) and `docs/usage.md`
  (case walkthrough from intake to `verify-case`). Domain sections are marked `<!-- forge:domain -->` for tools
  scaffolded from this template.

## [0.1.0] - 2026-10-19

### Added
- `rv-hashinv scan`: single-file, folder (bulk, `--recursive`) and list-file (`--input-list`) review.
- One or two hash algorithms per run (md5, sha1, sha256, sha512, sha3-256, blake3) computed in one read.
- File-type detection from signatures; findings EMPTY_FILE, EXTENSION_MISMATCH, EXECUTABLE_CONTENT, DUPLICATE, UNREADABLE.
- Hash-chained audit log (`audit.jsonl` + `audit.log`), `hashes.csv`, `environment.json` per run.
- Statistics report and, per item, a technical review and a customer summary in JSON, HTML and PDF (EN/ES/FR).
- `rv-hashinv verify-log` and `rv-hashinv self-test`.
- Desktop GUI for Windows 10/11 with progress, elapsed time, ETA and cancel.
- CI on Linux and Windows; release workflow with portable zip, installer, SHA256SUMS, SBOM and build provenance.

[Unreleased]: https://github.com/Panacota96/rv-hashinv/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Panacota96/rv-hashinv/releases/tag/v0.1.0
