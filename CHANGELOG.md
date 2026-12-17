<a name="v0.8.0"></a>

## [v0.8.0](https://github.com/MuntasirSZN/getquotes/compare/v0.7.3...v0.8.0) (2026-12-17)

### ✨ Features

- **render:** accept every CSS/ANSI color format
- **config:** parse_hex_color accepts shorthand and alpha hex
- **render:** background fills via bg:/on: style tokens
- **config:** box_style colors box borders
- **cli:** style flags for quote/author/nested/box; gradient progress lines


### 🐞 Bug Fixes

- **render:** box layout treats outer quotes as nested quote


<a name="v0.7.2"></a>

## [v0.7.2](https://github.com/MuntasirSZN/getquotes/compare/v0.7.1...v0.7.2) (2026-06-08)

### 🐞 Bug Fixes

- no random, now all at once init-cache


<a name="v0.7.1"></a>

## [v0.7.1](https://github.com/MuntasirSZN/getquotes/compare/v0.7.0...v0.7.1) (2026-06-01)

### ✨ Features

- feat: remove unnecessary bin


### 🐞 Bug Fixes

- ver in cargo toml
- binstall
- binstall again


<a name="v0.7.0"></a>

## [v0.7.0](https://github.com/MuntasirSZN/getquotes/compare/v0.6.1...v0.7.0) (2026-05-30)

### ✨ Features

- add rich styling, box layout, and CSS-inspired gradient support [#211]


### 🐞 Bug Fixes

- remove todo file


<a name="v0.6.1"></a>

## [v0.6.1](https://github.com/MuntasirSZN/getquotes/compare/v0.6.0...v0.6.1) (2025-06-23)

### 🐞 Bug Fixes

- **security:** everything


<a name="v0.6.0"></a>

## [v0.6.0](https://github.com/MuntasirSZN/getquotes/compare/v0.5.1...v0.6.0) (2025-05-28)

### 🐞 Bug Fixes

- **cargo:** update dependencies to fix security vulnerabilities and use jiff instead of chrono


<a name="v0.5.1"></a>

## [v0.5.1](https://github.com/MuntasirSZN/getquotes/compare/v0.5.0...v0.5.1) (2025-04-27)

### 🐞 Bug Fixes

- use proper naming
- use proper naming


<a name="v0.5.0"></a>

## [v0.5.0](https://github.com/MuntasirSZN/getquotes/compare/v0.4.0...v0.5.0) (2025-04-27)

### ✨ Features

- configuration file can now be specified via --config or -C
- loads of tests


### 🐞 Bug Fixes

- homebrew ci part 1
- hombrew ci final
- **tests:** format code and make it flexible to tests
- fix(tests): windows builds
- **tests:** use home_dir() from std instead of HOME env var
- **tests:** properly handle Option<PathBuf>
- tests


<a name="v0.4.0"></a>

## [v0.4.0](https://github.com/MuntasirSZN/getquotes/compare/v0.3.7...v0.4.0) (2025-04-13)

### ✨ Features

- brew ci script
- completions, shorthands


### 🐞 Bug Fixes

- **ci:** use actions bot
- **ci:** archive part
- **ci:** windows build


<a name="v0.3.7"></a>

## [v0.3.7](https://github.com/MuntasirSZN/getquotes/compare/v0.3.6...v0.3.7) (2025-02-26)

### 🐞 Bug Fixes

- env


<a name="v0.3.6"></a>

## [v0.3.6](https://github.com/MuntasirSZN/getquotes/compare/v0.3.5...v0.3.6) (2025-02-26)

### ✨ Features

- **aur:** conflicts field, bump to 0.3.5, aarch64 support
- homebrew and somenotes
- **ci:** brew updater
- **docs:** add TODO.md and .bacon-locations(bacon lsp)


### 🐞 Bug Fixes

- **ci:** environment vars


<a name="v0.3.5"></a>

## [v0.3.5](https://github.com/MuntasirSZN/getquotes/compare/v0.3.4...v0.3.5) (2025-02-19)

### ✨ Features

- **package:** Ready For Homebrew


### 🐞 Bug Fixes

- **workflows:** final 3 step fix
- **workflows:** tiny fix
- **lockfile:** cargo
- **workflows:** needs test
- **workflows:** dependency loop


<a name="v0.3.2"></a>

## [v0.3.2](https://github.com/MuntasirSZN/getquotes/compare/v0.3.1...v0.3.2) (2025-02-02)

### ✨ Features

- **workflow:** done making granular
- **workflow:** some verbosity


<a name="v0.3.1"></a>

## [v0.3.1](https://github.com/MuntasirSZN/getquotes/compare/v0.3.0...v0.3.1) (2025-02-02)

### 🐞 Bug Fixes

- **workflow:** test code first
- **workflow:** test code first


<a name="v0.3.0"></a>

## [v0.3.0](https://github.com/MuntasirSZN/getquotes/compare/v0.2.8...v0.3.0) (2025-02-02)

### 🐞 Bug Fixes

- **workflow:** test code first
- **rng:** depreacated funcs
- **caching:** now cache is used perfectly


<a name="v0.2.8"></a>

## [v0.2.8](https://github.com/MuntasirSZN/getquotes/compare/v0.2.7...v0.2.8) (2025-01-20)

### 🐞 Bug Fixes

- **workflow:** again


<a name="v0.2.7"></a>

## [v0.2.7](https://github.com/MuntasirSZN/getquotes/compare/v0.2.6...v0.2.7) (2025-01-20)

### 🐞 Bug Fixes

- fix(script): handle pkgver only


<a name="v0.2.5"></a>

## [v0.2.5](https://github.com/MuntasirSZN/getquotes/compare/v0.2.4...v0.2.5) (2025-01-18)

### ✨ Features

- feat: All packages are in packages dir
- better changelog


### 🐞 Bug Fixes

- **workflow:** try


<a name="v0.2.4"></a>

## [v0.2.4](https://github.com/MuntasirSZN/getquotes/compare/v0.2.3...v0.2.4) (2025-01-18)

### 🐞 Bug Fixes

- **readme:** Add versions, and some notes
- **git-rev:** Dont panic!(), just return empty string


<a name="v0.2.3"></a>

## [v0.2.3](https://github.com/MuntasirSZN/getquotes/compare/v0.2.2...v0.2.3) (2025-01-17)

### ✨ Features

- use actions better


### 🐞 Bug Fixes

- **ci:** script for pkg
- **ci:** script for pkg


<a name="v0.2.2"></a>

## [v0.2.2](https://github.com/MuntasirSZN/getquotes/compare/v0.2.1...v0.2.2) (2025-01-17)

### 🐞 Bug Fixes

- pkgbuild ci
- pkgbuild ci


<a name="v0.2.1"></a>

## [v0.2.1](https://github.com/MuntasirSZN/getquotes/compare/v0.2.0...v0.2.1) (2025-01-17)

### ✨ Features

- fresh start


<a name="v0.2.0"></a>

## [v0.2.0](https://github.com/MuntasirSZN/getquotes/compare/v0.1.2...v0.2.0) (2025-01-17)

### ✨ Features

- fresh start


<a name="v0.1.2"></a>

## [v0.1.2](https://github.com/MuntasirSZN/getquotes/compare/v0.1.1...v0.1.2) (2025-01-17)

### 🐞 Bug Fixes

- **workflow:** again
- **workflow:** again


<a name="v0.1.1"></a>

## [v0.1.1](https://github.com/MuntasirSZN/getquotes/compare/v0.1.0...v0.1.1) (2025-01-17)

### ✨ Features

- Add AUR


### 🐞 Bug Fixes

- everything
- everything
- **tests:** trying
- fix(logger): Now works
- **tests:** Checking
- **tests:** Final fix
- sqlite
- my name in cargo.toml
- fix(workflow): Now better
- fix(workflow): Now better


<a name="v0.1.0"></a>

## v0.1.0 (2025-01-15)

### ✨ Features

- Massive Changes
- Readme, and others
- cargo.toml
- ci


### 🐞 Bug Fixes

- License
- reqwest
- rusqlite
- android
- android
- rusqlite
- rusqlite
- everything
- everything
- everything
- everything


