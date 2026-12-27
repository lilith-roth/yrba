# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [3.1.0](https://github.com/lilith-roth/yrba/compare/v3.0.0...v3.1.0) - 2026-12-27

### Added

- configurable compression level ([#166](https://github.com/lilith-roth/yrba/pull/166))

### Fixed

- clippy pkg missing in dev shell

### Other

- SFTP module rework ([#187](https://github.com/lilith-roth/yrba/pull/187))
- *(deps)* bump taiki-e/install-action from 2.91.0 to 2.91.4 ([#188](https://github.com/lilith-roth/yrba/pull/188))
- *(deps)* bump taiki-e/install-action from 2.90.2 to 2.91.0 ([#185](https://github.com/lilith-roth/yrba/pull/185))
- fix macos builds ([#186](https://github.com/lilith-roth/yrba/pull/186))
- *(deps)* bump taiki-e/install-action from 2.88.1 to 2.90.2 ([#180](https://github.com/lilith-roth/yrba/pull/180))
- *(deps)* bump docker/login-action from 4.7.0 to 4.8.0 ([#179](https://github.com/lilith-roth/yrba/pull/179))
- *(deps)* bump taiki-e/install-action from 2.87.31 to 2.88.1 ([#178](https://github.com/lilith-roth/yrba/pull/178))
- *(deps)* bump docker/login-action from 4.6.0 to 4.7.0 ([#177](https://github.com/lilith-roth/yrba/pull/177))
- *(deps)* bump taiki-e/install-action from 2.87.20 to 2.87.31 ([#176](https://github.com/lilith-roth/yrba/pull/176))
- *(deps)* bump taiki-e/install-action from 2.87.11 to 2.87.20 ([#172](https://github.com/lilith-roth/yrba/pull/172))
- *(deps)* bump docker/build-push-action from 7.3.0 to 7.4.0 ([#170](https://github.com/lilith-roth/yrba/pull/170))
- *(deps)* bump taiki-e/install-action from 2.87.0 to 2.87.11 ([#168](https://github.com/lilith-roth/yrba/pull/168))
- *(deps)* bump taiki-e/install-action from 2.86.5 to 2.87.0 ([#164](https://github.com/lilith-roth/yrba/pull/164))
- *(deps)* bump taiki-e/install-action from 2.85.10 to 2.86.5 ([#163](https://github.com/lilith-roth/yrba/pull/163))
- *(deps)* bump taiki-e/install-action from 2.85.5 to 2.85.10 ([#161](https://github.com/lilith-roth/yrba/pull/161))
- *(deps)* bump taiki-e/install-action from 2 to 2.85.5 ([#157](https://github.com/lilith-roth/yrba/pull/157))
- *(deps)* bump docker/login-action from 4.5.1 to 4.6.0 ([#156](https://github.com/lilith-roth/yrba/pull/156))

## [3.0.0](https://github.com/lilith-roth/yrba/compare/v2.4.0...v3.0.0) - 2026-08-01

### Added

- [**breaking**] config file rework ([#151](https://github.com/lilith-roth/yrba/pull/151))
- parse YRBA_LOG environment variable ([#152](https://github.com/lilith-roth/yrba/pull/152))
- nixos module ([#144](https://github.com/lilith-roth/yrba/pull/144))
- Use ISO 8601 datetime strings in backup names ([#131](https://github.com/lilith-roth/yrba/pull/131))

### Fixed

- change systemd unit type to oneshot ([#147](https://github.com/lilith-roth/yrba/pull/147))
- fix

### Other

- config file rework
- config file rework ([#155](https://github.com/lilith-roth/yrba/pull/155))
- *(deps)* bump docker/login-action from 4.4.0 to 4.5.1 ([#150](https://github.com/lilith-roth/yrba/pull/150))
- removed Patreon funding
- dep update ([#146](https://github.com/lilith-roth/yrba/pull/146))
- *(deps)* bump actions/checkout from 7.0.0 to 7.0.1 ([#145](https://github.com/lilith-roth/yrba/pull/145))
- *(deps)* bump docker/login-action from 4.2.0 to 4.4.0 ([#143](https://github.com/lilith-roth/yrba/pull/143))
- *(deps)* bump docker/build-push-action from 7.2.0 to 7.3.0 ([#142](https://github.com/lilith-roth/yrba/pull/142))
- *(deps)* bump docker/metadata-action from 6.1.0 to 6.2.0 ([#141](https://github.com/lilith-roth/yrba/pull/141))
- *(deps)* bump actions/checkout from 6.0.3 to 7.0.0 ([#140](https://github.com/lilith-roth/yrba/pull/140))
- *(deps)* bump actions/checkout from 6.0.2 to 6.0.3 ([#139](https://github.com/lilith-roth/yrba/pull/139))
- SFTP module ([#136](https://github.com/lilith-roth/yrba/pull/136))
- fix nix deps ([#137](https://github.com/lilith-roth/yrba/pull/137))
- *(deps)* bump docker/build-push-action from 7.1.0 to 7.2.0 ([#134](https://github.com/lilith-roth/yrba/pull/134))
- *(deps)* bump docker/metadata-action from 6.0.0 to 6.1.0 ([#133](https://github.com/lilith-roth/yrba/pull/133))
- *(deps)* bump docker/login-action from 4.1.0 to 4.2.0 ([#132](https://github.com/lilith-roth/yrba/pull/132))
- code cleanup ([#129](https://github.com/lilith-roth/yrba/pull/129))
- dep update

## [2.4.0](https://github.com/lilith-roth/yrba/compare/v2.3.0...v2.4.0) - 2026-05-07

### Added

- sftp configurable file buffer ([#127](https://github.com/lilith-roth/yrba/pull/127))

### Other

- dep update ([#116](https://github.com/lilith-roth/yrba/pull/116))

## [2.3.0](https://github.com/lilith-roth/yrba/compare/v2.2.3...v2.3.0) - 2026-05-06

### Added

- sftp connection compression ([#126](https://github.com/lilith-roth/yrba/pull/126))
- nix flake devshell ([#110](https://github.com/lilith-roth/yrba/pull/110))
- add nix shell ([#108](https://github.com/lilith-roth/yrba/pull/108))

### Other

- missing nix dependency for development
- *(deps)* bump actions/upload-pages-artifact from 4 to 5 ([#125](https://github.com/lilith-roth/yrba/pull/125))
- *(deps)* bump docker/build-push-action from 7.0.0 to 7.1.0
- *(deps)* bump softprops/action-gh-release from 2 to 3 ([#123](https://github.com/lilith-roth/yrba/pull/123))
- *(deps)* bump docker/login-action from 4.0.0 to 4.1.0 ([#122](https://github.com/lilith-roth/yrba/pull/122))
- *(deps)* bump actions/configure-pages from 5 to 6 ([#121](https://github.com/lilith-roth/yrba/pull/121))
- *(deps)* bump actions/deploy-pages from 4 to 5 ([#120](https://github.com/lilith-roth/yrba/pull/120))
- *(deps)* bump docker/build-push-action from 6.19.2 to 7.0.0 ([#119](https://github.com/lilith-roth/yrba/pull/119))
- *(deps)* bump docker/login-action from 3.7.0 to 4.0.0 ([#118](https://github.com/lilith-roth/yrba/pull/118))
- *(deps)* bump docker/metadata-action from 5.10.0 to 6.0.0 ([#117](https://github.com/lilith-roth/yrba/pull/117))
- *(deps)* bump actions/attest-build-provenance from 3 to 4 ([#115](https://github.com/lilith-roth/yrba/pull/115))
- *(deps)* bump actions/upload-artifact from 6 to 7 ([#114](https://github.com/lilith-roth/yrba/pull/114))
- *(deps)* bump docker/build-push-action from 6.18.0 to 6.19.2 ([#113](https://github.com/lilith-roth/yrba/pull/113))
- *(deps)* bump docker/login-action from 3.6.0 to 3.7.0 ([#112](https://github.com/lilith-roth/yrba/pull/112))
- *(deps)* bump actions/checkout from 6.0.1 to 6.0.2 ([#111](https://github.com/lilith-roth/yrba/pull/111))

## [2.2.3](https://github.com/lilith-roth/yrba/compare/v2.2.2...v2.2.3) - 2025-12-26

### Added

- smb with non-standard ports

### Other

- integration tests
- *(deps)* bump actions/upload-artifact from 5 to 6 ([#103](https://github.com/lilith-roth/yrba/pull/103))
- *(deps)* bump docker/metadata-action from 8d8c7c12f7b958582a5cb82ba16d5903cb27976a to c299e40c65443455700f0fdfc63efafe5b349051 ([#101](https://github.com/lilith-roth/yrba/pull/101))
- *(deps)* bump actions/checkout from 4.3.1 to 6.0.1 ([#100](https://github.com/lilith-roth/yrba/pull/100))
- *(github)* improved issue templates

## [2.2.2](https://github.com/lilith-roth/yrba/compare/v2.2.1...v2.2.2) - 2025-12-05

### Fixed

- *(systemd)* service description broken

## [2.2.1](https://github.com/lilith-roth/yrba/compare/v2.2.0...v2.2.1) - 2025-12-02

### Fixed

- undid release marker 2.2.1 as it was broken
- release broken due to forked library ([#96](https://github.com/lilith-roth/yrba/pull/96))
- sockets cause archiving error ([#93](https://github.com/lilith-roth/yrba/pull/93))
- config file directories were not created ([#91](https://github.com/lilith-roth/yrba/pull/91))

### Other

- *(README.md)* added no ai disclaimer
- release v2.2.1 ([#94](https://github.com/lilith-roth/yrba/pull/94))
- small typo

### Fixed

- sockets cause archiving error ([#93](https://github.com/lilith-roth/yrba/pull/93))
- config file directories were not created ([#91](https://github.com/lilith-roth/yrba/pull/91))

### Other

- small typo

## [2.2.0](https://github.com/lilith-roth/yrba/compare/v2.1.1...v2.2.0) - 2025-11-27

### Added

- smb implementation ([#75](https://github.com/lilith-roth/yrba/pull/75))

### Fixed

- *(docker)* added a tmp docker volume  ([#77](https://github.com/lilith-roth/yrba/pull/77))

### Other

- macOS builds broken due to deprecated CI runner ([#85](https://github.com/lilith-roth/yrba/pull/85))
- *(deps)* bump actions/upload-pages-artifact from 3 to 4 ([#81](https://github.com/lilith-roth/yrba/pull/81))
- *(deps)* bump actions/checkout from 4 to 6 ([#82](https://github.com/lilith-roth/yrba/pull/82))
- *(deps)* bump peter-evans/dockerhub-description from 4.0.0 to 5.0.0 ([#80](https://github.com/lilith-roth/yrba/pull/80))
- *(deps)* bump actions/upload-artifact from 4 to 5 ([#79](https://github.com/lilith-roth/yrba/pull/79))
- Two small docs changes ([#78](https://github.com/lilith-roth/yrba/pull/78))
- *(deps)* bump docker/build-push-action from 4.0.0 to 6.18.0 ([#68](https://github.com/lilith-roth/yrba/pull/68))
- *(deps)* bump docker/metadata-action from 9ec57ed1fcdbf14dcef7dfbe97b2010124a938b7 to 8d8c7c12f7b958582a5cb82ba16d5903cb27976a ([#71](https://github.com/lilith-roth/yrba/pull/71))
- *(deps)* bump actions/configure-pages from 4 to 5 ([#70](https://github.com/lilith-roth/yrba/pull/70))
- *(deps)* bump actions/attest-build-provenance from 2 to 3 ([#69](https://github.com/lilith-roth/yrba/pull/69))

- fix: added docker volume mounts 

## [2.1.1](https://github.com/lilith-roth/yrba/compare/v2.1.0...v2.1.1) - 2025-11-18

### Other

- *(deps)* bump docker/login-action from 2.1.0 to 3.6.0 ([#67](https://github.com/lilith-roth/yrba/pull/67))
- docker cleanup ([#65](https://github.com/lilith-roth/yrba/pull/65))
- improved error handling ([#66](https://github.com/lilith-roth/yrba/pull/66))

## [2.1.0](https://github.com/lilith-roth/yrba/compare/v2.0.2...v2.1.0) - 2025-11-17

### Added

- file copy backups ([#58](https://github.com/lilith-roth/yrba/pull/58))

### Other

- readme badges ([#62](https://github.com/lilith-roth/yrba/pull/62))
- improve rust checks ([#60](https://github.com/lilith-roth/yrba/pull/60))

## [2.0.2](https://github.com/lilith-roth/yrba/compare/v2.0.1...v2.0.2) - 2025-11-14

### Other

- binary deployments broken

## [2.0.1](https://github.com/lilith-roth/yrba/compare/v2.0.0...v2.0.1) - 2025-11-14

### Other

- deb packaging ([#55](https://github.com/lilith-roth/yrba/pull/55))
- packaging & PR binary builds ([#54](https://github.com/lilith-roth/yrba/pull/54))

## [2.0.0](https://github.com/lilith-roth/yrba/compare/v1.3.0...v2.0.0) - 2025-11-13

### Other

- *(deps)* bump rust from 1.88-alpine3.22 to 1.91-alpine3.22 ([#51](https://github.com/lilith-roth/yrba/pull/51))
- [**breaking**] implemented strict clippy checks & impr. abbrevations ([#45](https://github.com/lilith-roth/yrba/pull/45))
- create dependabot.yml ([#49](https://github.com/lilith-roth/yrba/pull/49))
- update for custom documentation domain
- Update issue templates
- Create FUNDING.yml
- README.md cleanup
- improve documentation
- minor code improvement

## [1.3.0](https://github.com/lilith-roth/yrba/compare/v1.2.1...v1.3.0) - 2025-11-12

### Added

- automatic creation of config file ([#41](https://github.com/lilith-roth/yrba/pull/41))

## [1.2.1](https://github.com/lilith-roth/yrba/compare/v1.2.0...v1.2.1) - 2025-11-12

### Fixed

- *(systemd-service)* use system config

## [1.2.0](https://github.com/lilith-roth/yrba/compare/v1.1.8...v1.2.0) - 2025-11-12

### Added

- systemd service & timers ([#38](https://github.com/lilith-roth/yrba/pull/38))

## [1.1.8](https://github.com/lilith-roth/yrba/compare/v1.1.7...v1.1.8) - 2025-11-11

### Other

- fix windows binary builds

## [1.1.7](https://github.com/lilith-roth/yrba/compare/v1.1.6...v1.1.7) - 2025-11-11

### Other

- fixed binary release builds

## [1.1.6](https://github.com/lilith-roth/yrba/compare/v1.1.5...v1.1.6) - 2025-11-10

### Fixed

- *(docs)* linking of index page

### Other

- fix release builds
- *(flake.nix)* allow running on aarch64-darwin
- *(TODO.md)* update todo
- *(TODO.md)* update todo
- *(readme.md)* added mention of the official documentation

## [1.1.5](https://github.com/lilith-roth/yrba/compare/v1.1.4...v1.1.5) - 2025-11-06

### Other

- mdbook documentation added ([#18](https://github.com/lilith-roth/yrba/pull/18))

## [1.1.4](https://github.com/lilith-roth/yrba/compare/v1.1.3...v1.1.4) - 2025-11-06

### Other

- dep update

## [1.1.3](https://github.com/lilith-roth/yrba/compare/v1.1.2...v1.1.3) - 2025-11-06

### Other

- *(release-plz)* updated release pr config
- *(docker)* moved command params to docker compose file ([#15](https://github.com/lilith-roth/yrba/pull/15))
- explicit typing & improved logging ([#14](https://github.com/lilith-roth/yrba/pull/14))

## [1.1.2](https://github.com/lilith-roth/yrba/compare/v1.1.1...v1.1.2) - 2025-11-06

### Fixed

- temporary archives did not get deleted ([#10](https://github.com/lilith-roth/yrba/pull/10))

### Other

- *(gitignore)* minor gitignore update ([#13](https://github.com/lilith-roth/yrba/pull/13))
- *(sftp upload)* minor code cleanup & impr. log msg ([#12](https://github.com/lilith-roth/yrba/pull/12))
- *(sftp upload)* limited buffer size for SFTP uploads ([#8](https://github.com/lilith-roth/yrba/pull/8))
- *(gitignore)* added working folders to gitignore ([#9](https://github.com/lilith-roth/yrba/pull/9))

## [1.1.1](https://github.com/lilith-roth/yrba/compare/v1.1.0...v1.1.1) - 2025-09-24

### Fixed

- memory allocation for upload

### Other

- typo in README.md

## [1.1.0](https://github.com/lilith-roth/yrba/compare/v1.0.1...v1.1.0) - 2025-07-21

### Added

- docker deployment ([#5](https://github.com/lilith-roth/yrba/pull/5))

## [1.0.1](https://github.com/lilith-roth/yrba/releases/tag/v1.0.1) - 2025-07-11

### Added

- base features ([#1](https://github.com/lilith-roth/yrba/pull/1))

### Fixed

- release not working due to broken license field
- relative home paths did not work for config file ([#2](https://github.com/lilith-roth/yrba/pull/2))

### Other

- bump version for bugfix & release trigger
- updated release-plz.toml to allow release on fix commits
- binary release CD pipeline
- release v1.0.0 ([#3](https://github.com/lilith-roth/yrba/pull/3))
- release-plz integration
- Initial commit

## [1.0.0](https://github.com/lilith-roth/yrba/releases/tag/v1.0.0) - 2025-07-11

### Added

- base features ([#1](https://github.com/lilith-roth/yrba/pull/1))

### Fixed

- relative home paths did not work for config file ([#2](https://github.com/lilith-roth/yrba/pull/2))

### Other

- release-plz integration
- Initial commit
