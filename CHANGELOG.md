# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

## [0.4.9](https://github.com/adversitydotdev/ogrl-rs/compare/v0.4.8...v0.4.9) - 2026-12-19

### Other

- updated the following local packages: ogrl-core, ogrl-oscal

## [0.4.9](https://github.com/adversitydotdev/ogrl-rs/compare/ogrl-py-v0.4.8...ogrl-py-v0.4.9) - 2026-12-19

### Added

- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))

### Fixed

- *(ogrl-py)* take wheel version from Cargo workspace via maturin dynamic
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- fail the release if a wheel version does not match the tag ([#19](https://github.com/adversitydotdev/ogrl-rs/pull/19))
- Release 0.3.0: SP 800-171 Rev 2 importer
- cap formatted YAML at 68 columns and preserve trailing newlines
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.9](https://github.com/adversitydotdev/ogrl-rs/compare/ogrl-oscal-v0.4.8...ogrl-oscal-v0.4.9) - 2026-12-19

### Added

- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- *(render)* add responsibility matrix (SRM) renderer ([#27](https://github.com/adversitydotdev/ogrl-rs/pull/27))

### Fixed

- *(oscal)* map organization control-origination from origin ([#28](https://github.com/adversitydotdev/ogrl-rs/pull/28))
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.9](https://github.com/adversitydotdev/ogrl-rs/compare/ogrl-core-v0.4.8...ogrl-core-v0.4.9) - 2026-12-19

### Added

- warn on implementation external_references without description ([#42](https://github.com/adversitydotdev/ogrl-rs/pull/42))
- add bundle snapshot with document bodies and placeholder checks ([#34](https://github.com/adversitydotdev/ogrl-rs/pull/34))
- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))
- *(lint,eval)* warn on org customer rows and break down out_of_scope ([#18](https://github.com/adversitydotdev/ogrl-rs/pull/18))
- add ogrl rule eval CEL harness ([#36](https://github.com/adversitydotdev/ogrl-rs/pull/36))
- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- *(eval)* surface shared provider halves in eval output ([#32](https://github.com/adversitydotdev/ogrl-rs/pull/32))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- add bundle merge command (RFC 0002 §7) ([#30](https://github.com/adversitydotdev/ogrl-rs/pull/30))

### Fixed

- bump SPEC_VERSION default to 0.3.0 ([#40](https://github.com/adversitydotdev/ogrl-rs/pull/40))
- *(fmt)* refuse to drop YAML comments, and preserve them through reorder
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- quote resource.digest.value in canonical YAML ([#38](https://github.com/adversitydotdev/ogrl-rs/pull/38))
- Merge pull request #17 from adversitydotdev/fix/4-fmt-comments
- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Use Open Governance Reference Language in crate metadata and docs
- cap formatted YAML at 68 columns and preserve trailing newlines
- Fix CI clippy result_large_err and maturin virtualenv setup
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.8](https://github.com/adversitydotdev/ogrl-rs/releases/tag/ogrl-py-v0.4.8) - 2026-12-19

### Added

- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))

### Fixed

- *(ogrl-py)* take wheel version from Cargo workspace via maturin dynamic
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- fail the release if a wheel version does not match the tag ([#19](https://github.com/adversitydotdev/ogrl-rs/pull/19))
- Release 0.3.0: SP 800-171 Rev 2 importer
- cap formatted YAML at 68 columns and preserve trailing newlines
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.8](https://github.com/adversitydotdev/ogrl-rs/compare/v0.4.7...v0.4.8) - 2026-12-19

### Other

- update Cargo.lock dependencies

## [0.4.8](https://github.com/adversitydotdev/ogrl-rs/releases/tag/ogrl-oscal-v0.4.8) - 2026-12-19

### Added

- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- *(render)* add responsibility matrix (SRM) renderer ([#27](https://github.com/adversitydotdev/ogrl-rs/pull/27))

### Fixed

- *(oscal)* map organization control-origination from origin ([#28](https://github.com/adversitydotdev/ogrl-rs/pull/28))
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.8](https://github.com/adversitydotdev/ogrl-rs/releases/tag/ogrl-core-v0.4.8) - 2026-12-19

### Added

- warn on implementation external_references without description ([#42](https://github.com/adversitydotdev/ogrl-rs/pull/42))
- add bundle snapshot with document bodies and placeholder checks ([#34](https://github.com/adversitydotdev/ogrl-rs/pull/34))
- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))
- *(lint,eval)* warn on org customer rows and break down out_of_scope ([#18](https://github.com/adversitydotdev/ogrl-rs/pull/18))
- add ogrl rule eval CEL harness ([#36](https://github.com/adversitydotdev/ogrl-rs/pull/36))
- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- *(eval)* surface shared provider halves in eval output ([#32](https://github.com/adversitydotdev/ogrl-rs/pull/32))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- add bundle merge command (RFC 0002 §7) ([#30](https://github.com/adversitydotdev/ogrl-rs/pull/30))

### Fixed

- bump SPEC_VERSION default to 0.3.0 ([#40](https://github.com/adversitydotdev/ogrl-rs/pull/40))
- *(fmt)* refuse to drop YAML comments, and preserve them through reorder
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- quote resource.digest.value in canonical YAML ([#38](https://github.com/adversitydotdev/ogrl-rs/pull/38))
- Merge pull request #17 from adversitydotdev/fix/4-fmt-comments
- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Use Open Governance Reference Language in crate metadata and docs
- cap formatted YAML at 68 columns and preserve trailing newlines
- Fix CI clippy result_large_err and maturin virtualenv setup
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.8](https://github.com/adversitydotdev/ogrl-rs/compare/v0.4.7...v0.4.8) - 2026-12-19

### Other

- updated the following local packages: ogrl-core, ogrl-oscal

## [0.4.8](https://github.com/adversitydotdev/ogrl-rs/compare/ogrl-py-v0.4.7...ogrl-py-v0.4.8) - 2026-12-19

### Added

- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))

### Fixed

- *(ogrl-py)* take wheel version from Cargo workspace via maturin dynamic
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- fail the release if a wheel version does not match the tag ([#19](https://github.com/adversitydotdev/ogrl-rs/pull/19))
- Release 0.3.0: SP 800-171 Rev 2 importer
- cap formatted YAML at 68 columns and preserve trailing newlines
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.8](https://github.com/adversitydotdev/ogrl-rs/compare/ogrl-oscal-v0.4.7...ogrl-oscal-v0.4.8) - 2026-12-19

### Added

- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- *(render)* add responsibility matrix (SRM) renderer ([#27](https://github.com/adversitydotdev/ogrl-rs/pull/27))

### Fixed

- *(oscal)* map organization control-origination from origin ([#28](https://github.com/adversitydotdev/ogrl-rs/pull/28))
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.8](https://github.com/adversitydotdev/ogrl-rs/compare/ogrl-core-v0.4.7...ogrl-core-v0.4.8) - 2026-12-19

### Added

- warn on implementation external_references without description ([#42](https://github.com/adversitydotdev/ogrl-rs/pull/42))
- add bundle snapshot with document bodies and placeholder checks ([#34](https://github.com/adversitydotdev/ogrl-rs/pull/34))
- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))
- *(lint,eval)* warn on org customer rows and break down out_of_scope ([#18](https://github.com/adversitydotdev/ogrl-rs/pull/18))
- add ogrl rule eval CEL harness ([#36](https://github.com/adversitydotdev/ogrl-rs/pull/36))
- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- *(eval)* surface shared provider halves in eval output ([#32](https://github.com/adversitydotdev/ogrl-rs/pull/32))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- add bundle merge command (RFC 0002 §7) ([#30](https://github.com/adversitydotdev/ogrl-rs/pull/30))

### Fixed

- bump SPEC_VERSION default to 0.3.0 ([#40](https://github.com/adversitydotdev/ogrl-rs/pull/40))
- *(fmt)* refuse to drop YAML comments, and preserve them through reorder
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- quote resource.digest.value in canonical YAML ([#38](https://github.com/adversitydotdev/ogrl-rs/pull/38))
- Merge pull request #17 from adversitydotdev/fix/4-fmt-comments
- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Use Open Governance Reference Language in crate metadata and docs
- cap formatted YAML at 68 columns and preserve trailing newlines
- Fix CI clippy result_large_err and maturin virtualenv setup
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.7](https://github.com/adversitydotdev/ogrl-rs/releases/tag/ogrl-py-v0.4.7) - 2026-12-19

### Added

- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))

### Fixed

- *(ogrl-py)* take wheel version from Cargo workspace via maturin dynamic
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- fail the release if a wheel version does not match the tag ([#19](https://github.com/adversitydotdev/ogrl-rs/pull/19))
- Release 0.3.0: SP 800-171 Rev 2 importer
- cap formatted YAML at 68 columns and preserve trailing newlines
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.7](https://github.com/adversitydotdev/ogrl-rs/compare/v0.4.6...v0.4.7) - 2026-12-19

### Other

- update Cargo.lock dependencies

## [0.4.7](https://github.com/adversitydotdev/ogrl-rs/releases/tag/ogrl-oscal-v0.4.7) - 2026-12-19

### Added

- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- *(render)* add responsibility matrix (SRM) renderer ([#27](https://github.com/adversitydotdev/ogrl-rs/pull/27))

### Fixed

- *(oscal)* map organization control-origination from origin ([#28](https://github.com/adversitydotdev/ogrl-rs/pull/28))
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.7](https://github.com/adversitydotdev/ogrl-rs/releases/tag/ogrl-core-v0.4.7) - 2026-12-19

### Added

- warn on implementation external_references without description ([#42](https://github.com/adversitydotdev/ogrl-rs/pull/42))
- add bundle snapshot with document bodies and placeholder checks ([#34](https://github.com/adversitydotdev/ogrl-rs/pull/34))
- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))
- *(lint,eval)* warn on org customer rows and break down out_of_scope ([#18](https://github.com/adversitydotdev/ogrl-rs/pull/18))
- add ogrl rule eval CEL harness ([#36](https://github.com/adversitydotdev/ogrl-rs/pull/36))
- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- *(eval)* surface shared provider halves in eval output ([#32](https://github.com/adversitydotdev/ogrl-rs/pull/32))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- add bundle merge command (RFC 0002 §7) ([#30](https://github.com/adversitydotdev/ogrl-rs/pull/30))

### Fixed

- bump SPEC_VERSION default to 0.3.0 ([#40](https://github.com/adversitydotdev/ogrl-rs/pull/40))
- *(fmt)* refuse to drop YAML comments, and preserve them through reorder
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- quote resource.digest.value in canonical YAML ([#38](https://github.com/adversitydotdev/ogrl-rs/pull/38))
- Merge pull request #17 from adversitydotdev/fix/4-fmt-comments
- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Use Open Governance Reference Language in crate metadata and docs
- cap formatted YAML at 68 columns and preserve trailing newlines
- Fix CI clippy result_large_err and maturin virtualenv setup
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.7](https://github.com/adversitydotdev/ogrl-rs/compare/v0.4.6...v0.4.7) - 2026-12-19

### Other

- updated the following local packages: ogrl-core, ogrl-oscal

## [0.4.7](https://github.com/adversitydotdev/ogrl-rs/compare/ogrl-py-v0.4.6...ogrl-py-v0.4.7) - 2026-12-19

### Added

- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))

### Fixed

- *(ogrl-py)* take wheel version from Cargo workspace via maturin dynamic
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- fail the release if a wheel version does not match the tag ([#19](https://github.com/adversitydotdev/ogrl-rs/pull/19))
- Release 0.3.0: SP 800-171 Rev 2 importer
- cap formatted YAML at 68 columns and preserve trailing newlines
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.7](https://github.com/adversitydotdev/ogrl-rs/compare/ogrl-oscal-v0.4.6...ogrl-oscal-v0.4.7) - 2026-12-19

### Added

- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- *(render)* add responsibility matrix (SRM) renderer ([#27](https://github.com/adversitydotdev/ogrl-rs/pull/27))

### Fixed

- *(oscal)* map organization control-origination from origin ([#28](https://github.com/adversitydotdev/ogrl-rs/pull/28))
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.7](https://github.com/adversitydotdev/ogrl-rs/compare/ogrl-core-v0.4.6...ogrl-core-v0.4.7) - 2026-12-19

### Added

- warn on implementation external_references without description ([#42](https://github.com/adversitydotdev/ogrl-rs/pull/42))
- add bundle snapshot with document bodies and placeholder checks ([#34](https://github.com/adversitydotdev/ogrl-rs/pull/34))
- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))
- *(lint,eval)* warn on org customer rows and break down out_of_scope ([#18](https://github.com/adversitydotdev/ogrl-rs/pull/18))
- add ogrl rule eval CEL harness ([#36](https://github.com/adversitydotdev/ogrl-rs/pull/36))
- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- *(eval)* surface shared provider halves in eval output ([#32](https://github.com/adversitydotdev/ogrl-rs/pull/32))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- add bundle merge command (RFC 0002 §7) ([#30](https://github.com/adversitydotdev/ogrl-rs/pull/30))

### Fixed

- bump SPEC_VERSION default to 0.3.0 ([#40](https://github.com/adversitydotdev/ogrl-rs/pull/40))
- *(fmt)* refuse to drop YAML comments, and preserve them through reorder
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- quote resource.digest.value in canonical YAML ([#38](https://github.com/adversitydotdev/ogrl-rs/pull/38))
- Merge pull request #17 from adversitydotdev/fix/4-fmt-comments
- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Use Open Governance Reference Language in crate metadata and docs
- cap formatted YAML at 68 columns and preserve trailing newlines
- Fix CI clippy result_large_err and maturin virtualenv setup
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.6](https://github.com/adversitydotdev/ogrl-rs/releases/tag/ogrl-py-v0.4.6) - 2026-12-19

### Added

- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))

### Fixed

- *(ogrl-py)* take wheel version from Cargo workspace via maturin dynamic
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- fail the release if a wheel version does not match the tag ([#19](https://github.com/adversitydotdev/ogrl-rs/pull/19))
- Release 0.3.0: SP 800-171 Rev 2 importer
- cap formatted YAML at 68 columns and preserve trailing newlines
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.6](https://github.com/adversitydotdev/ogrl-rs/compare/v0.4.5...v0.4.6) - 2026-12-19

### Other

- update Cargo.lock dependencies

## [0.4.6](https://github.com/adversitydotdev/ogrl-rs/releases/tag/ogrl-oscal-v0.4.6) - 2026-12-19

### Added

- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- *(render)* add responsibility matrix (SRM) renderer ([#27](https://github.com/adversitydotdev/ogrl-rs/pull/27))

### Fixed

- *(oscal)* map organization control-origination from origin ([#28](https://github.com/adversitydotdev/ogrl-rs/pull/28))
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.6](https://github.com/adversitydotdev/ogrl-rs/releases/tag/ogrl-core-v0.4.6) - 2026-12-19

### Added

- warn on implementation external_references without description ([#42](https://github.com/adversitydotdev/ogrl-rs/pull/42))
- add bundle snapshot with document bodies and placeholder checks ([#34](https://github.com/adversitydotdev/ogrl-rs/pull/34))
- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))
- *(lint,eval)* warn on org customer rows and break down out_of_scope ([#18](https://github.com/adversitydotdev/ogrl-rs/pull/18))
- add ogrl rule eval CEL harness ([#36](https://github.com/adversitydotdev/ogrl-rs/pull/36))
- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- *(eval)* surface shared provider halves in eval output ([#32](https://github.com/adversitydotdev/ogrl-rs/pull/32))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- add bundle merge command (RFC 0002 §7) ([#30](https://github.com/adversitydotdev/ogrl-rs/pull/30))

### Fixed

- bump SPEC_VERSION default to 0.3.0 ([#40](https://github.com/adversitydotdev/ogrl-rs/pull/40))
- *(fmt)* refuse to drop YAML comments, and preserve them through reorder
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- quote resource.digest.value in canonical YAML ([#38](https://github.com/adversitydotdev/ogrl-rs/pull/38))
- Merge pull request #17 from adversitydotdev/fix/4-fmt-comments
- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Use Open Governance Reference Language in crate metadata and docs
- cap formatted YAML at 68 columns and preserve trailing newlines
- Fix CI clippy result_large_err and maturin virtualenv setup
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.6](https://github.com/adversitydotdev/ogrl-rs/compare/v0.4.5...v0.4.6) - 2026-12-19

### Other

- updated the following local packages: ogrl-core, ogrl-oscal

## [0.4.6](https://github.com/adversitydotdev/ogrl-rs/compare/ogrl-py-v0.4.5...ogrl-py-v0.4.6) - 2026-12-19

### Added

- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))

### Fixed

- *(ogrl-py)* take wheel version from Cargo workspace via maturin dynamic
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- fail the release if a wheel version does not match the tag ([#19](https://github.com/adversitydotdev/ogrl-rs/pull/19))
- Release 0.3.0: SP 800-171 Rev 2 importer
- cap formatted YAML at 68 columns and preserve trailing newlines
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.6](https://github.com/adversitydotdev/ogrl-rs/compare/ogrl-oscal-v0.4.5...ogrl-oscal-v0.4.6) - 2026-12-19

### Added

- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- *(render)* add responsibility matrix (SRM) renderer ([#27](https://github.com/adversitydotdev/ogrl-rs/pull/27))

### Fixed

- *(oscal)* map organization control-origination from origin ([#28](https://github.com/adversitydotdev/ogrl-rs/pull/28))
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.6](https://github.com/adversitydotdev/ogrl-rs/compare/ogrl-core-v0.4.5...ogrl-core-v0.4.6) - 2026-12-19

### Added

- warn on implementation external_references without description ([#42](https://github.com/adversitydotdev/ogrl-rs/pull/42))
- add bundle snapshot with document bodies and placeholder checks ([#34](https://github.com/adversitydotdev/ogrl-rs/pull/34))
- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))
- *(lint,eval)* warn on org customer rows and break down out_of_scope ([#18](https://github.com/adversitydotdev/ogrl-rs/pull/18))
- add ogrl rule eval CEL harness ([#36](https://github.com/adversitydotdev/ogrl-rs/pull/36))
- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- *(eval)* surface shared provider halves in eval output ([#32](https://github.com/adversitydotdev/ogrl-rs/pull/32))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- add bundle merge command (RFC 0002 §7) ([#30](https://github.com/adversitydotdev/ogrl-rs/pull/30))

### Fixed

- bump SPEC_VERSION default to 0.3.0 ([#40](https://github.com/adversitydotdev/ogrl-rs/pull/40))
- *(fmt)* refuse to drop YAML comments, and preserve them through reorder
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- quote resource.digest.value in canonical YAML ([#38](https://github.com/adversitydotdev/ogrl-rs/pull/38))
- Merge pull request #17 from adversitydotdev/fix/4-fmt-comments
- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Use Open Governance Reference Language in crate metadata and docs
- cap formatted YAML at 68 columns and preserve trailing newlines
- Fix CI clippy result_large_err and maturin virtualenv setup
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.5](https://github.com/adversitydotdev/ogrl-rs/releases/tag/ogrl-py-v0.4.5) - 2026-12-19

### Added

- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))

### Fixed

- *(ogrl-py)* take wheel version from Cargo workspace via maturin dynamic
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- fail the release if a wheel version does not match the tag ([#19](https://github.com/adversitydotdev/ogrl-rs/pull/19))
- Release 0.3.0: SP 800-171 Rev 2 importer
- cap formatted YAML at 68 columns and preserve trailing newlines
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.5](https://github.com/adversitydotdev/ogrl-rs/compare/v0.4.4...v0.4.5) - 2026-12-19

### Other

- update Cargo.lock dependencies

## [0.4.5](https://github.com/adversitydotdev/ogrl-rs/releases/tag/ogrl-oscal-v0.4.5) - 2026-12-19

### Added

- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- *(render)* add responsibility matrix (SRM) renderer ([#27](https://github.com/adversitydotdev/ogrl-rs/pull/27))

### Fixed

- *(oscal)* map organization control-origination from origin ([#28](https://github.com/adversitydotdev/ogrl-rs/pull/28))
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.5](https://github.com/adversitydotdev/ogrl-rs/releases/tag/ogrl-core-v0.4.5) - 2026-12-19

### Added

- warn on implementation external_references without description ([#42](https://github.com/adversitydotdev/ogrl-rs/pull/42))
- add bundle snapshot with document bodies and placeholder checks ([#34](https://github.com/adversitydotdev/ogrl-rs/pull/34))
- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))
- *(lint,eval)* warn on org customer rows and break down out_of_scope ([#18](https://github.com/adversitydotdev/ogrl-rs/pull/18))
- add ogrl rule eval CEL harness ([#36](https://github.com/adversitydotdev/ogrl-rs/pull/36))
- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- *(eval)* surface shared provider halves in eval output ([#32](https://github.com/adversitydotdev/ogrl-rs/pull/32))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- add bundle merge command (RFC 0002 §7) ([#30](https://github.com/adversitydotdev/ogrl-rs/pull/30))

### Fixed

- bump SPEC_VERSION default to 0.3.0 ([#40](https://github.com/adversitydotdev/ogrl-rs/pull/40))
- *(fmt)* refuse to drop YAML comments, and preserve them through reorder
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- quote resource.digest.value in canonical YAML ([#38](https://github.com/adversitydotdev/ogrl-rs/pull/38))
- Merge pull request #17 from adversitydotdev/fix/4-fmt-comments
- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Use Open Governance Reference Language in crate metadata and docs
- cap formatted YAML at 68 columns and preserve trailing newlines
- Fix CI clippy result_large_err and maturin virtualenv setup
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.5](https://github.com/adversitydotdev/ogrl-rs/compare/v0.4.4...v0.4.5) - 2026-12-19

### Other

- updated the following local packages: ogrl-core, ogrl-oscal

## [0.4.5](https://github.com/adversitydotdev/ogrl-rs/compare/ogrl-py-v0.4.4...ogrl-py-v0.4.5) - 2026-12-19

### Added

- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))

### Fixed

- *(ogrl-py)* take wheel version from Cargo workspace via maturin dynamic
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- fail the release if a wheel version does not match the tag ([#19](https://github.com/adversitydotdev/ogrl-rs/pull/19))
- Release 0.3.0: SP 800-171 Rev 2 importer
- cap formatted YAML at 68 columns and preserve trailing newlines
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.5](https://github.com/adversitydotdev/ogrl-rs/compare/ogrl-oscal-v0.4.4...ogrl-oscal-v0.4.5) - 2026-12-19

### Added

- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- *(render)* add responsibility matrix (SRM) renderer ([#27](https://github.com/adversitydotdev/ogrl-rs/pull/27))

### Fixed

- *(oscal)* map organization control-origination from origin ([#28](https://github.com/adversitydotdev/ogrl-rs/pull/28))
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.5](https://github.com/adversitydotdev/ogrl-rs/compare/ogrl-core-v0.4.4...ogrl-core-v0.4.5) - 2026-12-19

### Added

- warn on implementation external_references without description ([#42](https://github.com/adversitydotdev/ogrl-rs/pull/42))
- add bundle snapshot with document bodies and placeholder checks ([#34](https://github.com/adversitydotdev/ogrl-rs/pull/34))
- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))
- *(lint,eval)* warn on org customer rows and break down out_of_scope ([#18](https://github.com/adversitydotdev/ogrl-rs/pull/18))
- add ogrl rule eval CEL harness ([#36](https://github.com/adversitydotdev/ogrl-rs/pull/36))
- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- *(eval)* surface shared provider halves in eval output ([#32](https://github.com/adversitydotdev/ogrl-rs/pull/32))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- add bundle merge command (RFC 0002 §7) ([#30](https://github.com/adversitydotdev/ogrl-rs/pull/30))

### Fixed

- bump SPEC_VERSION default to 0.3.0 ([#40](https://github.com/adversitydotdev/ogrl-rs/pull/40))
- *(fmt)* refuse to drop YAML comments, and preserve them through reorder
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- quote resource.digest.value in canonical YAML ([#38](https://github.com/adversitydotdev/ogrl-rs/pull/38))
- Merge pull request #17 from adversitydotdev/fix/4-fmt-comments
- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Use Open Governance Reference Language in crate metadata and docs
- cap formatted YAML at 68 columns and preserve trailing newlines
- Fix CI clippy result_large_err and maturin virtualenv setup
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.4](https://github.com/adversitydotdev/ogrl-rs/compare/v0.4.3...v0.4.4) - 2026-12-19

### Other

- updated the following local packages: ogrl-core, ogrl-oscal

## [0.4.4](https://github.com/adversitydotdev/ogrl-rs/compare/ogrl-py-v0.4.3...ogrl-py-v0.4.4) - 2026-12-19

### Added

- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))

### Fixed

- *(ogrl-py)* take wheel version from Cargo workspace via maturin dynamic
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- fail the release if a wheel version does not match the tag ([#19](https://github.com/adversitydotdev/ogrl-rs/pull/19))
- Release 0.3.0: SP 800-171 Rev 2 importer
- cap formatted YAML at 68 columns and preserve trailing newlines
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.4](https://github.com/adversitydotdev/ogrl-rs/compare/ogrl-oscal-v0.4.3...ogrl-oscal-v0.4.4) - 2026-12-19

### Added

- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- *(render)* add responsibility matrix (SRM) renderer ([#27](https://github.com/adversitydotdev/ogrl-rs/pull/27))

### Fixed

- *(oscal)* map organization control-origination from origin ([#28](https://github.com/adversitydotdev/ogrl-rs/pull/28))
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.4](https://github.com/adversitydotdev/ogrl-rs/compare/ogrl-core-v0.4.3...ogrl-core-v0.4.4) - 2026-12-19

### Added

- warn on implementation external_references without description ([#42](https://github.com/adversitydotdev/ogrl-rs/pull/42))
- add bundle snapshot with document bodies and placeholder checks ([#34](https://github.com/adversitydotdev/ogrl-rs/pull/34))
- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))
- *(lint,eval)* warn on org customer rows and break down out_of_scope ([#18](https://github.com/adversitydotdev/ogrl-rs/pull/18))
- add ogrl rule eval CEL harness ([#36](https://github.com/adversitydotdev/ogrl-rs/pull/36))
- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- *(eval)* surface shared provider halves in eval output ([#32](https://github.com/adversitydotdev/ogrl-rs/pull/32))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- add bundle merge command (RFC 0002 §7) ([#30](https://github.com/adversitydotdev/ogrl-rs/pull/30))

### Fixed

- bump SPEC_VERSION default to 0.3.0 ([#40](https://github.com/adversitydotdev/ogrl-rs/pull/40))
- *(fmt)* refuse to drop YAML comments, and preserve them through reorder
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- quote resource.digest.value in canonical YAML ([#38](https://github.com/adversitydotdev/ogrl-rs/pull/38))
- Merge pull request #17 from adversitydotdev/fix/4-fmt-comments
- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Use Open Governance Reference Language in crate metadata and docs
- cap formatted YAML at 68 columns and preserve trailing newlines
- Fix CI clippy result_large_err and maturin virtualenv setup
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.3](https://github.com/adversitydotdev/ogrl-rs/releases/tag/ogrl-py-v0.4.3) - 2026-12-16

### Added

- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))

### Fixed

- *(ogrl-py)* take wheel version from Cargo workspace via maturin dynamic
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- fail the release if a wheel version does not match the tag ([#19](https://github.com/adversitydotdev/ogrl-rs/pull/19))
- Release 0.3.0: SP 800-171 Rev 2 importer
- cap formatted YAML at 68 columns and preserve trailing newlines
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.3](https://github.com/adversitydotdev/ogrl-rs/compare/v0.4.2...v0.4.3) - 2026-12-16

### Other

- update Cargo.lock dependencies

## [0.4.3](https://github.com/adversitydotdev/ogrl-rs/releases/tag/ogrl-oscal-v0.4.3) - 2026-12-16

### Added

- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- *(render)* add responsibility matrix (SRM) renderer ([#27](https://github.com/adversitydotdev/ogrl-rs/pull/27))

### Fixed

- *(oscal)* map organization control-origination from origin ([#28](https://github.com/adversitydotdev/ogrl-rs/pull/28))
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.3](https://github.com/adversitydotdev/ogrl-rs/releases/tag/ogrl-core-v0.4.3) - 2026-12-16

### Added

- warn on implementation external_references without description ([#42](https://github.com/adversitydotdev/ogrl-rs/pull/42))
- add bundle snapshot with document bodies and placeholder checks ([#34](https://github.com/adversitydotdev/ogrl-rs/pull/34))
- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))
- *(lint,eval)* warn on org customer rows and break down out_of_scope ([#18](https://github.com/adversitydotdev/ogrl-rs/pull/18))
- add ogrl rule eval CEL harness ([#36](https://github.com/adversitydotdev/ogrl-rs/pull/36))
- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- *(eval)* surface shared provider halves in eval output ([#32](https://github.com/adversitydotdev/ogrl-rs/pull/32))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- add bundle merge command (RFC 0002 §7) ([#30](https://github.com/adversitydotdev/ogrl-rs/pull/30))

### Fixed

- bump SPEC_VERSION default to 0.3.0 ([#40](https://github.com/adversitydotdev/ogrl-rs/pull/40))
- *(fmt)* refuse to drop YAML comments, and preserve them through reorder
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- quote resource.digest.value in canonical YAML ([#38](https://github.com/adversitydotdev/ogrl-rs/pull/38))
- Merge pull request #17 from adversitydotdev/fix/4-fmt-comments
- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Use Open Governance Reference Language in crate metadata and docs
- cap formatted YAML at 68 columns and preserve trailing newlines
- Fix CI clippy result_large_err and maturin virtualenv setup
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.3](https://github.com/adversitydotdev/ogrl-rs/compare/v0.4.2...v0.4.3) - 2026-12-16

### Other

- updated the following local packages: ogrl-core, ogrl-oscal

## [0.4.3](https://github.com/adversitydotdev/ogrl-rs/compare/ogrl-py-v0.4.2...ogrl-py-v0.4.3) - 2026-12-16

### Added

- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))

### Fixed

- *(ogrl-py)* take wheel version from Cargo workspace via maturin dynamic
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- fail the release if a wheel version does not match the tag ([#19](https://github.com/adversitydotdev/ogrl-rs/pull/19))
- Release 0.3.0: SP 800-171 Rev 2 importer
- cap formatted YAML at 68 columns and preserve trailing newlines
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.3](https://github.com/adversitydotdev/ogrl-rs/compare/ogrl-oscal-v0.4.2...ogrl-oscal-v0.4.3) - 2026-12-16

### Added

- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- *(render)* add responsibility matrix (SRM) renderer ([#27](https://github.com/adversitydotdev/ogrl-rs/pull/27))

### Fixed

- *(oscal)* map organization control-origination from origin ([#28](https://github.com/adversitydotdev/ogrl-rs/pull/28))
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.3](https://github.com/adversitydotdev/ogrl-rs/compare/ogrl-core-v0.4.2...ogrl-core-v0.4.3) - 2026-12-16

### Added

- warn on implementation external_references without description ([#42](https://github.com/adversitydotdev/ogrl-rs/pull/42))
- add bundle snapshot with document bodies and placeholder checks ([#34](https://github.com/adversitydotdev/ogrl-rs/pull/34))
- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))
- *(lint,eval)* warn on org customer rows and break down out_of_scope ([#18](https://github.com/adversitydotdev/ogrl-rs/pull/18))
- add ogrl rule eval CEL harness ([#36](https://github.com/adversitydotdev/ogrl-rs/pull/36))
- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- *(eval)* surface shared provider halves in eval output ([#32](https://github.com/adversitydotdev/ogrl-rs/pull/32))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- add bundle merge command (RFC 0002 §7) ([#30](https://github.com/adversitydotdev/ogrl-rs/pull/30))

### Fixed

- bump SPEC_VERSION default to 0.3.0 ([#40](https://github.com/adversitydotdev/ogrl-rs/pull/40))
- *(fmt)* refuse to drop YAML comments, and preserve them through reorder
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- quote resource.digest.value in canonical YAML ([#38](https://github.com/adversitydotdev/ogrl-rs/pull/38))
- Merge pull request #17 from adversitydotdev/fix/4-fmt-comments
- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Use Open Governance Reference Language in crate metadata and docs
- cap formatted YAML at 68 columns and preserve trailing newlines
- Fix CI clippy result_large_err and maturin virtualenv setup
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.2](https://github.com/adversitydotdev/ogrl-rs/releases/tag/ogrl-py-v0.4.2) - 2026-12-15

### Added

- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))

### Fixed

- *(ogrl-py)* take wheel version from Cargo workspace via maturin dynamic
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- fail the release if a wheel version does not match the tag ([#19](https://github.com/adversitydotdev/ogrl-rs/pull/19))
- Release 0.3.0: SP 800-171 Rev 2 importer
- cap formatted YAML at 68 columns and preserve trailing newlines
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.2](https://github.com/adversitydotdev/ogrl-rs/compare/v0.4.1...v0.4.2) - 2026-12-15

### Other

- update Cargo.lock dependencies

## [0.4.2](https://github.com/adversitydotdev/ogrl-rs/releases/tag/ogrl-oscal-v0.4.2) - 2026-12-15

### Added

- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- *(render)* add responsibility matrix (SRM) renderer ([#27](https://github.com/adversitydotdev/ogrl-rs/pull/27))

### Fixed

- *(oscal)* map organization control-origination from origin ([#28](https://github.com/adversitydotdev/ogrl-rs/pull/28))
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.2](https://github.com/adversitydotdev/ogrl-rs/releases/tag/ogrl-core-v0.4.2) - 2026-12-15

### Added

- warn on implementation external_references without description ([#42](https://github.com/adversitydotdev/ogrl-rs/pull/42))
- add bundle snapshot with document bodies and placeholder checks ([#34](https://github.com/adversitydotdev/ogrl-rs/pull/34))
- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))
- *(lint,eval)* warn on org customer rows and break down out_of_scope ([#18](https://github.com/adversitydotdev/ogrl-rs/pull/18))
- add ogrl rule eval CEL harness ([#36](https://github.com/adversitydotdev/ogrl-rs/pull/36))
- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- *(eval)* surface shared provider halves in eval output ([#32](https://github.com/adversitydotdev/ogrl-rs/pull/32))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- add bundle merge command (RFC 0002 §7) ([#30](https://github.com/adversitydotdev/ogrl-rs/pull/30))

### Fixed

- bump SPEC_VERSION default to 0.3.0 ([#40](https://github.com/adversitydotdev/ogrl-rs/pull/40))
- *(fmt)* refuse to drop YAML comments, and preserve them through reorder
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- quote resource.digest.value in canonical YAML ([#38](https://github.com/adversitydotdev/ogrl-rs/pull/38))
- Merge pull request #17 from adversitydotdev/fix/4-fmt-comments
- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Use Open Governance Reference Language in crate metadata and docs
- cap formatted YAML at 68 columns and preserve trailing newlines
- Fix CI clippy result_large_err and maturin virtualenv setup
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.2](https://github.com/adversitydotdev/ogrl-rs/compare/v0.4.1...v0.4.2) - 2026-12-15

### Other

- updated the following local packages: ogrl-core, ogrl-oscal

## [0.4.2](https://github.com/adversitydotdev/ogrl-rs/compare/ogrl-py-v0.4.1...ogrl-py-v0.4.2) - 2026-12-15

### Added

- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))

### Fixed

- *(ogrl-py)* take wheel version from Cargo workspace via maturin dynamic
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- fail the release if a wheel version does not match the tag ([#19](https://github.com/adversitydotdev/ogrl-rs/pull/19))
- Release 0.3.0: SP 800-171 Rev 2 importer
- cap formatted YAML at 68 columns and preserve trailing newlines
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.2](https://github.com/adversitydotdev/ogrl-rs/compare/ogrl-oscal-v0.4.1...ogrl-oscal-v0.4.2) - 2026-12-15

### Added

- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- *(render)* add responsibility matrix (SRM) renderer ([#27](https://github.com/adversitydotdev/ogrl-rs/pull/27))

### Fixed

- *(oscal)* map organization control-origination from origin ([#28](https://github.com/adversitydotdev/ogrl-rs/pull/28))
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.2](https://github.com/adversitydotdev/ogrl-rs/compare/ogrl-core-v0.4.1...ogrl-core-v0.4.2) - 2026-12-15

### Added

- warn on implementation external_references without description ([#42](https://github.com/adversitydotdev/ogrl-rs/pull/42))
- add bundle snapshot with document bodies and placeholder checks ([#34](https://github.com/adversitydotdev/ogrl-rs/pull/34))
- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))
- *(lint,eval)* warn on org customer rows and break down out_of_scope ([#18](https://github.com/adversitydotdev/ogrl-rs/pull/18))
- add ogrl rule eval CEL harness ([#36](https://github.com/adversitydotdev/ogrl-rs/pull/36))
- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- *(eval)* surface shared provider halves in eval output ([#32](https://github.com/adversitydotdev/ogrl-rs/pull/32))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- add bundle merge command (RFC 0002 §7) ([#30](https://github.com/adversitydotdev/ogrl-rs/pull/30))

### Fixed

- bump SPEC_VERSION default to 0.3.0 ([#40](https://github.com/adversitydotdev/ogrl-rs/pull/40))
- *(fmt)* refuse to drop YAML comments, and preserve them through reorder
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- quote resource.digest.value in canonical YAML ([#38](https://github.com/adversitydotdev/ogrl-rs/pull/38))
- Merge pull request #17 from adversitydotdev/fix/4-fmt-comments
- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Use Open Governance Reference Language in crate metadata and docs
- cap formatted YAML at 68 columns and preserve trailing newlines
- Fix CI clippy result_large_err and maturin virtualenv setup
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.1](https://github.com/adversitydotdev/ogrl-rs/releases/tag/ogrl-py-v0.4.1) - 2026-12-14

### Added

- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))

### Fixed

- *(ogrl-py)* take wheel version from Cargo workspace via maturin dynamic
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- fail the release if a wheel version does not match the tag ([#19](https://github.com/adversitydotdev/ogrl-rs/pull/19))
- Release 0.3.0: SP 800-171 Rev 2 importer
- cap formatted YAML at 68 columns and preserve trailing newlines
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.1](https://github.com/adversitydotdev/ogrl-rs/compare/v0.4.0...v0.4.1) - 2026-12-14

### Added

- add bundle snapshot with document bodies and placeholder checks ([#34](https://github.com/adversitydotdev/ogrl-rs/pull/34))
- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))
- *(lint,eval)* warn on org customer rows and break down out_of_scope ([#18](https://github.com/adversitydotdev/ogrl-rs/pull/18))
- *(fmt)* list changed files and add --quiet ([#10](https://github.com/adversitydotdev/ogrl-rs/pull/10))
- add ogrl rule eval CEL harness ([#36](https://github.com/adversitydotdev/ogrl-rs/pull/36))
- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- *(eval)* surface shared provider halves in eval output ([#32](https://github.com/adversitydotdev/ogrl-rs/pull/32))
- add bundle merge command (RFC 0002 §7) ([#30](https://github.com/adversitydotdev/ogrl-rs/pull/30))
- *(render)* add responsibility matrix (SRM) renderer ([#27](https://github.com/adversitydotdev/ogrl-rs/pull/27))

### Fixed

- *(fmt)* refuse to drop YAML comments, and preserve them through reorder

### Other

- add CLI integration tests for bundle snapshot ([#41](https://github.com/adversitydotdev/ogrl-rs/pull/41))
- quote resource.digest.value in canonical YAML ([#38](https://github.com/adversitydotdev/ogrl-rs/pull/38))
- Merge pull request #17 from adversitydotdev/fix/4-fmt-comments

## [0.4.1](https://github.com/adversitydotdev/ogrl-rs/releases/tag/ogrl-oscal-v0.4.1) - 2026-12-14

### Added

- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- *(render)* add responsibility matrix (SRM) renderer ([#27](https://github.com/adversitydotdev/ogrl-rs/pull/27))

### Fixed

- *(oscal)* map organization control-origination from origin ([#28](https://github.com/adversitydotdev/ogrl-rs/pull/28))
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.1](https://github.com/adversitydotdev/ogrl-rs/releases/tag/ogrl-core-v0.4.1) - 2026-12-14

### Added

- warn on implementation external_references without description ([#42](https://github.com/adversitydotdev/ogrl-rs/pull/42))
- add bundle snapshot with document bodies and placeholder checks ([#34](https://github.com/adversitydotdev/ogrl-rs/pull/34))
- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))
- *(lint,eval)* warn on org customer rows and break down out_of_scope ([#18](https://github.com/adversitydotdev/ogrl-rs/pull/18))
- add ogrl rule eval CEL harness ([#36](https://github.com/adversitydotdev/ogrl-rs/pull/36))
- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- *(eval)* surface shared provider halves in eval output ([#32](https://github.com/adversitydotdev/ogrl-rs/pull/32))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- add bundle merge command (RFC 0002 §7) ([#30](https://github.com/adversitydotdev/ogrl-rs/pull/30))

### Fixed

- bump SPEC_VERSION default to 0.3.0 ([#40](https://github.com/adversitydotdev/ogrl-rs/pull/40))
- *(fmt)* refuse to drop YAML comments, and preserve them through reorder
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- quote resource.digest.value in canonical YAML ([#38](https://github.com/adversitydotdev/ogrl-rs/pull/38))
- Merge pull request #17 from adversitydotdev/fix/4-fmt-comments
- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Use Open Governance Reference Language in crate metadata and docs
- cap formatted YAML at 68 columns and preserve trailing newlines
- Fix CI clippy result_large_err and maturin virtualenv setup
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.1](https://github.com/adversitydotdev/ogrl-rs/compare/ogrl-py-v0.4.0...ogrl-py-v0.4.1) - 2026-12-14

### Added

- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))

### Fixed

- *(ogrl-py)* take wheel version from Cargo workspace via maturin dynamic
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- fail the release if a wheel version does not match the tag ([#19](https://github.com/adversitydotdev/ogrl-rs/pull/19))
- Release 0.3.0: SP 800-171 Rev 2 importer
- cap formatted YAML at 68 columns and preserve trailing newlines
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.1](https://github.com/adversitydotdev/ogrl-rs/compare/v0.4.0...v0.4.1) - 2026-12-14

### Added

- add bundle snapshot with document bodies and placeholder checks ([#34](https://github.com/adversitydotdev/ogrl-rs/pull/34))
- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))
- *(lint,eval)* warn on org customer rows and break down out_of_scope ([#18](https://github.com/adversitydotdev/ogrl-rs/pull/18))
- *(fmt)* list changed files and add --quiet ([#10](https://github.com/adversitydotdev/ogrl-rs/pull/10))
- add ogrl rule eval CEL harness ([#36](https://github.com/adversitydotdev/ogrl-rs/pull/36))
- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- *(eval)* surface shared provider halves in eval output ([#32](https://github.com/adversitydotdev/ogrl-rs/pull/32))
- add bundle merge command (RFC 0002 §7) ([#30](https://github.com/adversitydotdev/ogrl-rs/pull/30))
- *(render)* add responsibility matrix (SRM) renderer ([#27](https://github.com/adversitydotdev/ogrl-rs/pull/27))

### Fixed

- *(fmt)* refuse to drop YAML comments, and preserve them through reorder

### Other

- add CLI integration tests for bundle snapshot ([#41](https://github.com/adversitydotdev/ogrl-rs/pull/41))
- quote resource.digest.value in canonical YAML ([#38](https://github.com/adversitydotdev/ogrl-rs/pull/38))
- Merge pull request #17 from adversitydotdev/fix/4-fmt-comments

## [0.4.1](https://github.com/adversitydotdev/ogrl-rs/compare/ogrl-oscal-v0.4.0...ogrl-oscal-v0.4.1) - 2026-12-14

### Added

- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- *(render)* add responsibility matrix (SRM) renderer ([#27](https://github.com/adversitydotdev/ogrl-rs/pull/27))

### Fixed

- *(oscal)* map organization control-origination from origin ([#28](https://github.com/adversitydotdev/ogrl-rs/pull/28))
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.1](https://github.com/adversitydotdev/ogrl-rs/compare/ogrl-core-v0.4.0...ogrl-core-v0.4.1) - 2026-12-14

### Added

- warn on implementation external_references without description ([#42](https://github.com/adversitydotdev/ogrl-rs/pull/42))
- add bundle snapshot with document bodies and placeholder checks ([#34](https://github.com/adversitydotdev/ogrl-rs/pull/34))
- lint policy and procedure resource files and digests ([#26](https://github.com/adversitydotdev/ogrl-rs/pull/26))
- *(eval)* structured gap reasons and --explain ([#29](https://github.com/adversitydotdev/ogrl-rs/pull/29))
- *(lint,eval)* warn on org customer rows and break down out_of_scope ([#18](https://github.com/adversitydotdev/ogrl-rs/pull/18))
- add ogrl rule eval CEL harness ([#36](https://github.com/adversitydotdev/ogrl-rs/pull/36))
- RFC 0001 0.3.0 authorization review_by and alerts ([#37](https://github.com/adversitydotdev/ogrl-rs/pull/37))
- *(eval)* surface shared provider halves in eval output ([#32](https://github.com/adversitydotdev/ogrl-rs/pull/32))
- SPRS score and POA&M eligibility in SSP and OSCAL render ([#33](https://github.com/adversitydotdev/ogrl-rs/pull/33))
- add bundle merge command (RFC 0002 §7) ([#30](https://github.com/adversitydotdev/ogrl-rs/pull/30))

### Fixed

- bump SPEC_VERSION default to 0.3.0 ([#40](https://github.com/adversitydotdev/ogrl-rs/pull/40))
- *(fmt)* refuse to drop YAML comments, and preserve them through reorder
- RFC 0001 conformance for test runners, mapping constraints, and library IDs ([#1](https://github.com/adversitydotdev/ogrl-rs/pull/1))

### Other

- quote resource.digest.value in canonical YAML ([#38](https://github.com/adversitydotdev/ogrl-rs/pull/38))
- Merge pull request #17 from adversitydotdev/fix/4-fmt-comments
- compile NIST SP 800-171 Rev 2 from the SP 800-171A CSV
- Use Open Governance Reference Language in crate metadata and docs
- cap formatted YAML at 68 columns and preserve trailing newlines
- Fix CI clippy result_large_err and maturin virtualenv setup
- Initial OGRL Rust workspace (ogrl-core, ogrl-oscal, ogrl-cli, ogrl-py)

## [0.4.0] - 2026-11-23

OGRL 0.4.0 release (baseline before release-plz automation).

See [GitHub releases](https://github.com/adversitydotdev/ogrl-rs/releases) for binaries and Python wheels from this line.