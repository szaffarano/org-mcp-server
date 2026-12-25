# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0](https://github.com/szaffarano/org-mcp-server/compare/org-mcp-server-v0.1.5...org-mcp-server-v0.2.0)

### ✨ Features


- *(skills)* Add pi support ([#259](https://github.com/szaffarano/org-mcp-server/pull/259)) - ([a81666b](https://github.com/szaffarano/org-mcp-server/commit/a81666b93dd4f9e16b64197d18f3780e509afd1c))

### 🐛 Bug Fixes


- *(server)* Let rmcp set tools/list cache hints per protocol version ([#273](https://github.com/szaffarano/org-mcp-server/pull/273)) - ([89605a0](https://github.com/szaffarano/org-mcp-server/commit/89605a051db2a5cdda9c1953e6098861755cb60d))

### 🚜 Refactor


- *(core)* [**breaking**] Replace Chrono with Jiff and use civil agenda dates ([#282](https://github.com/szaffarano/org-mcp-server/pull/282)) - ([cbaa016](https://github.com/szaffarano/org-mcp-server/commit/cbaa016d164a24356d771e759901bf5f1323876a))

### ⚙️ Miscellaneous Tasks


- Pin Rust 1.101.0 across Nix, CI and release workflows ([#285](https://github.com/szaffarano/org-mcp-server/pull/285)) - ([7fa015e](https://github.com/szaffarano/org-mcp-server/commit/7fa015ee462c0f10d5fee7d258d7371a69d5432a))
- Configure OpenSpec and establish baseline specifications ([#283](https://github.com/szaffarano/org-mcp-server/pull/283)) - ([6432995](https://github.com/szaffarano/org-mcp-server/commit/6432995a9dbb8dc3851c10c294c023007e056eae))


## [0.1.5](https://github.com/szaffarano/org-mcp-server/compare/org-mcp-server-v0.1.4...org-mcp-server-v0.1.5)

### ⚙️ Miscellaneous Tasks


- Update Cargo.lock dependencies - ([0000000](https://github.com/szaffarano/org-mcp-server/commit/0000000))


## [0.1.4](https://github.com/szaffarano/org-mcp-server/compare/org-mcp-server-v0.1.3...org-mcp-server-v0.1.4)

### ⚙️ Miscellaneous Tasks


- Update Cargo.lock dependencies - ([0000000](https://github.com/szaffarano/org-mcp-server/commit/0000000))


## [0.1.3](https://github.com/szaffarano/org-mcp-server/compare/org-mcp-server-v0.1.2...org-mcp-server-v0.1.3)

### 🐛 Bug Fixes


- *(server)* Always send ttlMs and cacheScope in tools/list ([#238](https://github.com/szaffarano/org-mcp-server/pull/238)) - ([2d0aaf0](https://github.com/szaffarano/org-mcp-server/commit/2d0aaf0d7129e68b570b71479f2fa7c0405b8be6))
- *(tools)* Use anyOf instead of type arrays for nullable tool parameters ([#235](https://github.com/szaffarano/org-mcp-server/pull/235)) - ([7d53be7](https://github.com/szaffarano/org-mcp-server/commit/7d53be715b5884b0c5df80c4bcbc8de57886c993))


## [0.1.2](https://github.com/szaffarano/org-mcp-server/compare/org-mcp-server-v0.1.1...org-mcp-server-v0.1.2)

### ✨ Features


- Extend org-update-todo with title, body, and property drawer support ([#216](https://github.com/szaffarano/org-mcp-server/pull/216)) - ([89524c0](https://github.com/szaffarano/org-mcp-server/commit/89524c065666bd39b25ff8d2e5dda346442fc741))
- Add agent skills plugin for Claude Code, Codex, Cursor, and OpenCode ([#214](https://github.com/szaffarano/org-mcp-server/pull/214)) - ([ca88d64](https://github.com/szaffarano/org-mcp-server/commit/ca88d6418ba9958ebe75423968f4a4d4b815dbbb))

### Other changes


- *(readme)* Simplify ([#217](https://github.com/szaffarano/org-mcp-server/pull/217)) - ([d0dd797](https://github.com/szaffarano/org-mcp-server/commit/d0dd7978cafe9e91c96877915f13c12e5bf29b2c))

### ⬆️ Dependency updates


- *(deps)* Update rust crate rmcp to v3.5.1 ([#226](https://github.com/szaffarano/org-mcp-server/pull/226)) - ([a154264](https://github.com/szaffarano/org-mcp-server/commit/a15426471087a5600aad9040f6316a664030b9b6))


## [0.1.1](https://github.com/szaffarano/org-mcp-server/compare/org-mcp-server-v0.1.0...org-mcp-server-v0.1.1)

### ✨ Features


- *(org)* Add org-update-todo tool and CLI command for updating TODOs ([#213](https://github.com/szaffarano/org-mcp-server/pull/213)) - ([8316984](https://github.com/szaffarano/org-mcp-server/commit/831698408cfd4faf30046a45e3c452843c97660f))

### 🐛 Bug Fixes


- *(deps)* Update rust crate rmcp to v3 ([#212](https://github.com/szaffarano/org-mcp-server/pull/212)) - ([c5d819d](https://github.com/szaffarano/org-mcp-server/commit/c5d819d7e76f3893df0eb299252eb7dc69af8dd2))


## [0.1.0](https://github.com/szaffarano/org-mcp-server/compare/org-mcp-server-v0.0.7...org-mcp-server-v0.1.0)

### 🐛 Bug Fixes


- *(deps)* Update rust crate rmcp to v2 ([#195](https://github.com/szaffarano/org-mcp-server/pull/195)) - ([ab73197](https://github.com/szaffarano/org-mcp-server/commit/ab7319712e0e6d3a5a3f38766f69bbf1b7a25e1b))


## [0.0.7](https://github.com/szaffarano/org-mcp-server/compare/org-mcp-server-v0.0.6...org-mcp-server-v0.0.7)

### 🐛 Bug Fixes


- *(deps)* Update rust crate rmcp to v1 ([#166](https://github.com/szaffarano/org-mcp-server/pull/166)) - ([ddb3529](https://github.com/szaffarano/org-mcp-server/commit/ddb35292fef428c7a647a685d2294be5138a153e))
- *(deps)* Update rust crate rmcp to 0.17.0 ([#150](https://github.com/szaffarano/org-mcp-server/pull/150)) - ([e19031c](https://github.com/szaffarano/org-mcp-server/commit/e19031c28a309b8bf01835797323a28d607a5a56))
- *(deps)* Update rust crate rmcp to 0.15.0 ([#138](https://github.com/szaffarano/org-mcp-server/pull/138)) - ([984fa36](https://github.com/szaffarano/org-mcp-server/commit/984fa36441824710081dcbf1f3f81c2e7d1176be))

### ⚙️ Miscellaneous Tasks


- Release v0.0.7 ([#164](https://github.com/szaffarano/org-mcp-server/pull/164)) - ([4bd5286](https://github.com/szaffarano/org-mcp-server/commit/4bd5286cb8b6e5ebfb0b021c00aa8dc2f999f08d))
- Some fixes to flake and agenda ([#158](https://github.com/szaffarano/org-mcp-server/pull/158)) - ([3d96b65](https://github.com/szaffarano/org-mcp-server/commit/3d96b65fe5be59ab6f1a666c5f15fba7dfa45db9))

### ⬆️ Dependency updates


- *(deps)* Switch orgize to crates.io 0.10.0-alpha.1 ([#167](https://github.com/szaffarano/org-mcp-server/pull/167)) - ([cec3c60](https://github.com/szaffarano/org-mcp-server/commit/cec3c60d9ca88071e1110124d57a52040e088317))


## [0.0.6](https://github.com/szaffarano/org-mcp-server/compare/org-mcp-server-v0.0.5...org-mcp-server-v0.0.6)

### 🐛 Bug Fixes


- *(deps)* Update rust crate rmcp to 0.14.0 ([#127](https://github.com/szaffarano/org-mcp-server/pull/127)) - ([568502e](https://github.com/szaffarano/org-mcp-server/commit/568502e9d5ec78f37776be17b091b8597b04186d))


## [0.0.5](https://github.com/szaffarano/org-mcp-server/compare/org-mcp-server-v0.0.4...org-mcp-server-v0.0.5)

### 🐛 Bug Fixes


- *(deps)* Update rust crate rmcp to 0.12.0 ([#110](https://github.com/szaffarano/org-mcp-server/pull/110)) - ([eba6077](https://github.com/szaffarano/org-mcp-server/commit/eba6077fe2251dfb78df7940557bea06ca2dfef5))
- *(deps)* Update rust crate rmcp to 0.10.0 ([#109](https://github.com/szaffarano/org-mcp-server/pull/109)) - ([0346c10](https://github.com/szaffarano/org-mcp-server/commit/0346c10bfec17e92f475501c8497e5509ad4bebb))
- *(deps)* Update rust crate rmcp to 0.9.0 ([#105](https://github.com/szaffarano/org-mcp-server/pull/105)) - ([7ec1dd3](https://github.com/szaffarano/org-mcp-server/commit/7ec1dd3f1e0f78f7948e1da5c94da1662b2dad1c))

### ⚙️ Miscellaneous Tasks


- Consolidate test fixtures into test-utils crate ([#99](https://github.com/szaffarano/org-mcp-server/pull/99)) - ([6101d25](https://github.com/szaffarano/org-mcp-server/commit/6101d25baa9429deb8b7343767cdb7a5016fbaec))
- Update flakes ([#96](https://github.com/szaffarano/org-mcp-server/pull/96)) - ([eeeb11e](https://github.com/szaffarano/org-mcp-server/commit/eeeb11e4667946deffa108cee3c4eef15a1548c5))

### Other changes


- Update configuration sample and path in README ([#120](https://github.com/szaffarano/org-mcp-server/pull/120)) - ([fa9ad89](https://github.com/szaffarano/org-mcp-server/commit/fa9ad89043f4ff2e38703f84daaef72d8c664b35))


## [0.0.4](https://github.com/szaffarano/org-mcp-server/compare/org-mcp-server-v0.0.3...org-mcp-server-v0.0.4)

### ✨ Features


- Implement agenda view functionality ([#86](https://github.com/szaffarano/org-mcp-server/pull/86)) - ([87e412d](https://github.com/szaffarano/org-mcp-server/commit/87e412dbcf5136972afb74ee0dd97400e3f883a3))

### Other changes


- Add cargo install and GitHub releases to setup instructions ([#81](https://github.com/szaffarano/org-mcp-server/pull/81)) - ([2b543ed](https://github.com/szaffarano/org-mcp-server/commit/2b543edfe29cc1d652f9b1880a09eecb4a41f432))


## [0.0.3](https://github.com/szaffarano/org-mcp-server/compare/org-mcp-server-v0.0.2...org-mcp-server-v0.0.3)

### ✨ Features


- *(mcp)* Add tags parameter to list files tool ([#79](https://github.com/szaffarano/org-mcp-server/pull/79)) - ([1b02b24](https://github.com/szaffarano/org-mcp-server/commit/1b02b243cd9d3f478cd46b682183e098b408c93f))

### 🚜 Refactor


- *(config)* [**breaking**] Improve configuration architecture ([#78](https://github.com/szaffarano/org-mcp-server/pull/78)) - ([4053d2e](https://github.com/szaffarano/org-mcp-server/commit/4053d2e8655125ec712438d021c89c768dd0962b))


## [0.0.2](https://github.com/szaffarano/org-mcp-server/compare/org-mcp-server-v0.0.1...org-mcp-server-v0.0.2) - 2025-10-12

### Added

- add tag filtering support for search and list operations ([#71](https://github.com/szaffarano/org-mcp-server/pull/71))

### Other

- convert README from org-mode to markdown ([#72](https://github.com/szaffarano/org-mcp-server/pull/72))
- prepare crate metadata for crates.io publishing ([#67](https://github.com/szaffarano/org-mcp-server/pull/67))

## [0.0.1](https://github.com/szaffarano/org-mcp-server/releases/tag/org-mcp-server-v0.0.1) - 2025-10-06

### Added

- add TOML-based configuration system ([#45](https://github.com/szaffarano/org-mcp-server/pull/45))
- Implement search tool ([#30](https://github.com/szaffarano/org-mcp-server/pull/30))
- *(mcp-server)* Rename binary ([#24](https://github.com/szaffarano/org-mcp-server/pull/24))
- *(mcp-server)* Update resource uri ([#23](https://github.com/szaffarano/org-mcp-server/pull/23))
- Add coverage ([#11](https://github.com/szaffarano/org-mcp-server/pull/11))
- *(mcp-server)* Add root flag ([#7](https://github.com/szaffarano/org-mcp-server/pull/7))

### Other

- Prepare initial release ([#65](https://github.com/szaffarano/org-mcp-server/pull/65))
- release v0.0.1 ([#63](https://github.com/szaffarano/org-mcp-server/pull/63))
- rename mcp-server crate to org-mcp-server ([#64](https://github.com/szaffarano/org-mcp-server/pull/64))
- *(docs)* Update readme ([#33](https://github.com/szaffarano/org-mcp-server/pull/33))
- Initial commit
