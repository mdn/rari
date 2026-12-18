# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.4.0](https://github.com/mdn/rari/compare/v1.3.3...v1.4.0) (2026-12-18)


### Features

* **deps:** add `--web-ext-examples-url` option ([#1097](https://github.com/mdn/rari/issues/1097)) ([6fdb5b6](https://github.com/mdn/rari/commit/6fdb5b6d01e391b1eee34270123b33cfad6a05d7))


### Bug Fixes

* **css-definition-syntax:** allow white space in multiplier ranges ([#1077](https://github.com/mdn/rari/issues/1077)) ([ceabfb8](https://github.com/mdn/rari/commit/ceabfb80c614c0640cbe21d2a614e7f00010d3f9))
* **svginfo:** use localized text for element-group anchor links ([#1083](https://github.com/mdn/rari/issues/1083)) ([4dc3def](https://github.com/mdn/rari/commit/4dc3def881563ede379ac3b8250edf351ef0be6b))

## [1.3.3](https://github.com/mdn/rari/compare/v1.3.2...v1.3.3) (2026-12-10)


### Miscellaneous

* **deps:** bump the cargo group with 2 updates ([#1091](https://github.com/mdn/rari/issues/1091)) ([96f5f65](https://github.com/mdn/rari/commit/96f5f65b564a4515acb5c5b48e8bea72f0f31751))
* **deps:** bump the cargo group with 5 updates ([#1104](https://github.com/mdn/rari/issues/1104)) ([9281733](https://github.com/mdn/rari/commit/928173307662a7cf73746cab26308cb122b93e83))

## [1.3.2](https://github.com/mdn/rari/compare/v1.3.1...v1.3.2) (2026-12-02)


### Performance

* **build:** use thin LTO in `release-lto` profile ([#1084](https://github.com/mdn/rari/issues/1084)) ([24fabb3](https://github.com/mdn/rari/commit/24fabb330409cf918e2d722ce528cb1bf0441a3c))
* **cli:** use `mimalloc` on musl targets ([#1062](https://github.com/mdn/rari/issues/1062)) ([1b35ab0](https://github.com/mdn/rari/commit/1b35ab0d517f812f7bf1b6fd7874b1e2b4f33a93))


### Miscellaneous

* **deps:** bump comrak from 0.59.0 to 1.2.0 ([#1076](https://github.com/mdn/rari/issues/1076)) ([dfe2d3f](https://github.com/mdn/rari/commit/dfe2d3ff7f347a4e35591b4eafb4b0d31cae0cba))

## [1.3.1](https://github.com/mdn/rari/compare/v1.3.0...v1.3.1) (2026-11-30)


### Bug Fixes

* **cli:** print build timings in seconds ([#1052](https://github.com/mdn/rari/issues/1052)) ([91864d1](https://github.com/mdn/rari/commit/91864d114229ce2c3c672b43bca751361ac488e9))
* **serve:** log request URL before building page ([#1081](https://github.com/mdn/rari/issues/1081)) ([aa0b8c0](https://github.com/mdn/rari/commit/aa0b8c00103c9b9dfd9ab641fd4288bc454ff0e0))
* **serve:** return 500 on handler panic instead of aborting ([#1080](https://github.com/mdn/rari/issues/1080)) ([aa25ee5](https://github.com/mdn/rari/commit/aa25ee57c3490fdc7f64a490eac7960292cebd13))
* **templ-func:** keep body span in `rari_f` wrapper ([#1041](https://github.com/mdn/rari/issues/1041)) ([b4777e9](https://github.com/mdn/rari/commit/b4777e98b029124c338d62d1ec0a65ddcc8b9c71))


### Miscellaneous

* **deps:** bump rand from 0.10.3 to 0.10.4 in the cargo group ([#1056](https://github.com/mdn/rari/issues/1056)) ([516f6eb](https://github.com/mdn/rari/commit/516f6eb345577ac35e70f806ecd3c8b968814afc))
* **deps:** bump the cargo group with 5 updates ([#1075](https://github.com/mdn/rari/issues/1075)) ([7585ef9](https://github.com/mdn/rari/commit/7585ef925f9eddd62a17a4e9022a60790e01d8c2))
* remove unused functions ([#1042](https://github.com/mdn/rari/issues/1042)) ([8cc9446](https://github.com/mdn/rari/commit/8cc9446b66305e42fcebec6e31da830ed72f2497))

## [1.3.0](https://github.com/mdn/rari/compare/v1.2.2...v1.3.0) (2026-11-16)


### Features

* **build:** add option to skip writing `contributors.txt` ([#1039](https://github.com/mdn/rari/issues/1039)) ([831b17b](https://github.com/mdn/rari/commit/831b17b99c74f060dc6e509bb2a40d56109ff60f))
* **sidebar:** annotate assessment links ([#969](https://github.com/mdn/rari/issues/969)) ([f4e92b4](https://github.com/mdn/rari/commit/f4e92b4c984a8f6417783d4062556a50689bfcda))


### Bug Fixes

* **contributors:** replace only `/blob/` segment in commits URL ([#1040](https://github.com/mdn/rari/issues/1040)) ([7a77cfc](https://github.com/mdn/rari/commit/7a77cfc2c19ad88d3a9f04b06c40a05a70ab923d))
* **listsubpagesforsidebar:** open list items ([#1032](https://github.com/mdn/rari/issues/1032)) ([9f49d57](https://github.com/mdn/rari/commit/9f49d57df04e6c5a4db734f250142537cb246c2f))


### Miscellaneous

* **deps:** bump scraper from 0.27.0 to 0.29.0 + html5ever from 0.39.0 to 0.40.1 ([#1013](https://github.com/mdn/rari/issues/1013)) ([312d88b](https://github.com/mdn/rari/commit/312d88b2437eee28d1f5ec436d70ee22c9de6731))
* **deps:** bump the cargo group with 4 updates ([#1037](https://github.com/mdn/rari/issues/1037)) ([46daa4f](https://github.com/mdn/rari/commit/46daa4fc433645f6550875f24aee32d02bb85bc9))

## [1.2.2](https://github.com/mdn/rari/compare/v1.2.1...v1.2.2) (2026-11-10)


### Bug Fixes

* **templ:** avoid panics when building reference indexes ([#1020](https://github.com/mdn/rari/issues/1020)) ([9c11e09](https://github.com/mdn/rari/commit/9c11e09506026affc25916a3d6b9060e92cd7efe))


### Miscellaneous

* **deps:** bump comrak from 0.56.0 to 0.59.0 ([#1012](https://github.com/mdn/rari/issues/1012)) ([d178972](https://github.com/mdn/rari/commit/d1789724d5b7170fe4f7198d8184751fe8418efb))
* **deps:** bump rustls from 0.23.45 to 0.23.46 ([#1015](https://github.com/mdn/rari/issues/1015)) ([bdd1f9a](https://github.com/mdn/rari/commit/bdd1f9ad67a8c0b014a5870c8cf78dd0292ec268))
* **deps:** bump the cargo group with 2 updates ([#1017](https://github.com/mdn/rari/issues/1017)) ([9e9d212](https://github.com/mdn/rari/commit/9e9d212cef21bf7c8a85cbcbda05aa0bcafb5b69))
* **deps:** bump the cargo group with 5 updates ([#1011](https://github.com/mdn/rari/issues/1011)) ([c63578f](https://github.com/mdn/rari/commit/c63578fd3b8c71171813eb09e87f818ceaf2e654))

## [1.2.1](https://github.com/mdn/rari/compare/v1.2.0...v1.2.1) (2026-10-22)


### Bug Fixes

* **diff-test:** sort diff keys naturally ([#981](https://github.com/mdn/rari/issues/981)) ([147f9b0](https://github.com/mdn/rari/commit/147f9b0c2702b88551ad35d449de81dd134650e5))
* **jsxref:** resolve constructor call links ([#961](https://github.com/mdn/rari/issues/961)) ([f1d58e8](https://github.com/mdn/rari/commit/f1d58e8a79ca96bffda361e9fda4c2dacc96cbeb))


### Miscellaneous

* **deps:** bump comrak from 0.55.0 to 0.56.0 ([#990](https://github.com/mdn/rari/issues/990)) ([996404c](https://github.com/mdn/rari/commit/996404c08d371e39a5f6e9719c4ef611b5186974))
* **deps:** bump html-escape from 0.2.15 to 0.3.0 ([#1008](https://github.com/mdn/rari/issues/1008)) ([d7fc684](https://github.com/mdn/rari/commit/d7fc68452dd349f4cce79a8f7be422efc07f71d7))
* **deps:** bump html-minifier from 5.0.2 to 6.0.0 ([#1007](https://github.com/mdn/rari/issues/1007)) ([c830b82](https://github.com/mdn/rari/commit/c830b82110f45fd607ed5be9ee390493c417a1c2))
* **deps:** bump the cargo group with 3 updates ([#1004](https://github.com/mdn/rari/issues/1004)) ([cec33f2](https://github.com/mdn/rari/commit/cec33f24d26863a50c58bc70da0590176207c86e))
* **deps:** bump the cargo group with 4 updates ([#1006](https://github.com/mdn/rari/issues/1006)) ([312f802](https://github.com/mdn/rari/commit/312f80205267bb27fa5cbe58517338da00b46668))
* **rust:** add rust-toolchain.toml for 1.97 ([#997](https://github.com/mdn/rari/issues/997)) ([85d9d16](https://github.com/mdn/rari/commit/85d9d1666d4b9b02f15f1b455d34c6da332a00a8))

## [1.2.0](https://github.com/mdn/rari/compare/v1.1.0...v1.2.0) (2026-10-08)


### Features

* **diff-test:** include search indexes in build diffs ([#975](https://github.com/mdn/rari/issues/975)) ([0bc43ab](https://github.com/mdn/rari/commit/0bc43abe65fd8e31d17914d486b61e2632cb26d5))
* **popularity:** aggregate page views from redirected URLs ([#696](https://github.com/mdn/rari/issues/696)) ([de0a034](https://github.com/mdn/rari/commit/de0a034930248f5c052489e187645d108fbe0328))


### Miscellaneous

* **deps:** bump inventory from 0.3.24 to 0.3.25 ([#991](https://github.com/mdn/rari/issues/991)) ([ca76219](https://github.com/mdn/rari/commit/ca7621915388eda287aaa222d1f852a17f66272c))
* **deps:** bump rustls from 0.23.28 to 0.23.45 ([#993](https://github.com/mdn/rari/issues/993)) ([c22c1ff](https://github.com/mdn/rari/commit/c22c1ffece305e9bc87536dd7caa4ebe79204af1))
* **deps:** bump tokio from 1.53.1 to 1.53.2 ([#992](https://github.com/mdn/rari/issues/992)) ([963bd64](https://github.com/mdn/rari/commit/963bd6496ad51431a19dafedf504d32f9578c2dc))
* **github:** use `.md` extension for PR template ([#974](https://github.com/mdn/rari/issues/974)) ([5752fe9](https://github.com/mdn/rari/commit/5752fe931883032470b5c0403ca98afcfa7d197d))

## [1.1.0](https://github.com/mdn/rari/compare/v1.0.0...v1.1.0) (2026-10-01)


### Features

* **diff-test:** add `--stats-out` flag + surface stats in CI ([#906](https://github.com/mdn/rari/issues/906)) ([e4325ad](https://github.com/mdn/rari/commit/e4325add4926ed33ae83c903093903a631ec43b7))


### Bug Fixes

* **compat:** report unknown BCD keys ([#938](https://github.com/mdn/rari/issues/938)) ([44786e8](https://github.com/mdn/rari/commit/44786e8ab5ab65a901d0c958d3008ca83f7aeb8c))
* **csssyntax:** suppress redundant scope warnings ([#952](https://github.com/mdn/rari/issues/952)) ([997658c](https://github.com/mdn/rari/commit/997658c615ce0cccaec35dbc0796830537a3e2ba))
* **deps:** repair incomplete BCD cache ([#949](https://github.com/mdn/rari/issues/949)) ([3c64e3c](https://github.com/mdn/rari/commit/3c64e3c60e89628221e49a815fbde855fff324c6))


### Miscellaneous

* **cli:** print rari version ([#951](https://github.com/mdn/rari/issues/951)) ([4e0600b](https://github.com/mdn/rari/commit/4e0600bc5ee2b0fc3a653fa90227e788b88baadf))
* **deps:** bump clap from 4.6.6 to 4.6.7 ([#940](https://github.com/mdn/rari/issues/940)) ([805b7fd](https://github.com/mdn/rari/commit/805b7fd25acc22d01608118753096ddeba806fd2))
* **deps:** bump config from 0.15.25 to 0.15.26 ([#954](https://github.com/mdn/rari/issues/954)) ([22e9ff7](https://github.com/mdn/rari/commit/22e9ff793e7c2259da82b63525d234d3076d545c))
* **deps:** bump config from 0.15.26 to 0.15.27 ([#976](https://github.com/mdn/rari/issues/976)) ([a26b551](https://github.com/mdn/rari/commit/a26b5517595fbda5c0ad3a8c2e9063baab253289))
* **deps:** bump rand from 0.10.2 to 0.10.3 ([#956](https://github.com/mdn/rari/issues/956)) ([7daf5f5](https://github.com/mdn/rari/commit/7daf5f54b9b491f3eaeab250c3204b8c1b003377))
* **deps:** bump syn from 3.0.5 to 3.0.6 ([#942](https://github.com/mdn/rari/issues/942)) ([f0f7621](https://github.com/mdn/rari/commit/f0f762146f384b101adb33bb8c198c51cacaef8d))
* **deps:** bump thiserror from 2.0.20 to 2.0.21 ([#955](https://github.com/mdn/rari/issues/955)) ([298cfb0](https://github.com/mdn/rari/commit/298cfb0d281c519cc43e2857db7678b7ba0cb588))

## [1.0.0](https://github.com/mdn/rari/compare/v0.2.35...v1.0.0) (2026-09-16)


### Features

* **npm:** load binary from platform package ([#925](https://github.com/mdn/rari/issues/925)) ([f6b9023](https://github.com/mdn/rari/commit/f6b9023a5e627fe12dc0400afc6e9c569e37e868))

## [0.2.35](https://github.com/mdn/rari/compare/v0.2.34...v0.2.35) (2026-09-16)


### Features

* **csssyntax:** link constituent expansion headings ([#685](https://github.com/mdn/rari/issues/685)) ([1668aba](https://github.com/mdn/rari/commit/1668aba00f094d5a8aa38daaf29956e61ca5e4db))
* **templ:** report unknown macros as `templ-unknown` flaws ([#909](https://github.com/mdn/rari/issues/909)) ([88f0dd2](https://github.com/mdn/rari/commit/88f0dd2bf2e3aa2e1e36207f66fd5c2b764cf516))


### Bug Fixes

* **csssyntax:** skip unrooted pages ([#935](https://github.com/mdn/rari/issues/935)) ([4e521db](https://github.com/mdn/rari/commit/4e521dbb8ccd463376e6a793d3dcefc02de6c735))
* **issues:** mark redirects to unrooted pages as unfixable ([#919](https://github.com/mdn/rari/issues/919)) ([951e50d](https://github.com/mdn/rari/commit/951e50d93593d144814857b97eadd0350232a951))
* **issues:** report correct end position for multi-line macros ([#872](https://github.com/mdn/rari/issues/872)) ([880ef56](https://github.com/mdn/rari/commit/880ef5693eba119c43e24237cfc7103dba9cddf3))
* **issues:** resolve issue end column against its own line ([#871](https://github.com/mdn/rari/issues/871)) ([043cfb7](https://github.com/mdn/rari/commit/043cfb7a8d36cb3c5ff1512bf33051b809ddb76b))
* **npm:** import `os` for signal exit codes ([#936](https://github.com/mdn/rari/issues/936)) ([ff185be](https://github.com/mdn/rari/commit/ff185bee918f3c5aa5ff1dbfed8d7bf541c56a5d))
* **serve:** return 404 for unknown top-level paths ([#932](https://github.com/mdn/rari/issues/932)) ([136529a](https://github.com/mdn/rari/commit/136529a374d8015e03a1ddefb3dffb76e21fbec3))


### Miscellaneous

* **deps:** bump rss from 2.1.1 to 2.1.2 ([#923](https://github.com/mdn/rari/issues/923)) ([5466421](https://github.com/mdn/rari/commit/5466421adb3c5f6468d2684635dbb576bf7a68c1))

## [0.2.34](https://github.com/mdn/rari/compare/v0.2.33...v0.2.34) (2026-09-07)


### Features

* **css_ref:** add alphabetical navigation to the index ([#851](https://github.com/mdn/rari/issues/851)) ([1049e3e](https://github.com/mdn/rari/commit/1049e3e818ea60a04359925613775f8cb9e0fa9f))
* **css-syntax:** accept an optional CSS reference resolver ([#875](https://github.com/mdn/rari/issues/875)) ([62655cc](https://github.com/mdn/rari/commit/62655cc8009ea721559f51c9ad6f481642bea18b))
* **templ:** report which macro argument is at fault ([#865](https://github.com/mdn/rari/issues/865)) ([77a20b3](https://github.com/mdn/rari/commit/77a20b3bd8f5d2c8a2e71039759c2ee519d21168))


### Bug Fixes

* **css_ref:** list deprecated and non-standard pages with badges ([#850](https://github.com/mdn/rari/issues/850)) ([45b8e3c](https://github.com/mdn/rari/commit/45b8e3c1c37fb2e34efbbf0ca0b0c885cfcf6dd6))
* **csssyntax:** only link types that MDN documents ([#874](https://github.com/mdn/rari/issues/874)) ([dd5ca2a](https://github.com/mdn/rari/commit/dd5ca2a69c71f433d59358a8f02ae27c004224ef))
* **mdn-data:** surface missing mdn-data CSS property/at-rule entries as flaws ([#838](https://github.com/mdn/rari/issues/838)) ([7c92341](https://github.com/mdn/rari/commit/7c923417223f2683b84717efdb3a39844e157477))
* **sidebars:** skip sidebar macros on unrooted pages ([#870](https://github.com/mdn/rari/issues/870)) ([7dedc03](https://github.com/mdn/rari/commit/7dedc03bb0995292ed65cfe85f02ca9c4d3f560e))


### Miscellaneous

* **deps:** bump ansi-to-html from 0.2.3 to 0.2.4 ([#884](https://github.com/mdn/rari/issues/884)) ([de7d425](https://github.com/mdn/rari/commit/de7d425928804773f84c9ca325b3bb0d7d6a83e3))
* **deps:** bump anyhow from 1.0.103 to 1.0.104 ([#891](https://github.com/mdn/rari/issues/891)) ([6f06483](https://github.com/mdn/rari/commit/6f06483a540816047f750ca484e094aef420513a))
* **deps:** bump base64 from 0.22.1 to 0.23.1 ([#847](https://github.com/mdn/rari/issues/847)) ([34c1766](https://github.com/mdn/rari/commit/34c17660b2a0331a3076016928337a79ff21e175))
* **deps:** bump clap from 4.6.2 to 4.6.6 ([#883](https://github.com/mdn/rari/issues/883)) ([b8ae7ce](https://github.com/mdn/rari/commit/b8ae7ceca0aa0da0ccee4b12ece6a762e1778b5a))
* **deps:** bump comrak from 0.52.0 to 0.54.0 ([#839](https://github.com/mdn/rari/issues/839)) ([08eccc5](https://github.com/mdn/rari/commit/08eccc5506071a6c69e0e0d0d528e46c99a8b9e5))
* **deps:** bump comrak from 0.54.0 to 0.55.0 ([#901](https://github.com/mdn/rari/issues/901)) ([106fc08](https://github.com/mdn/rari/commit/106fc0805e051295ab9e673de69821f882a34e20))
* **deps:** bump config from 0.15.23 to 0.15.25 ([#857](https://github.com/mdn/rari/issues/857)) ([28c7eb7](https://github.com/mdn/rari/commit/28c7eb7368a78033bd5cef9a409ccbdf8e84ac25))
* **deps:** bump crossbeam-channel from 0.5.16 to 0.5.17 ([#899](https://github.com/mdn/rari/issues/899)) ([9f7b247](https://github.com/mdn/rari/commit/9f7b24783c243e3bfcdf2df3f4fe638eb714cb7d))
* **deps:** bump cssparser from 0.37.0 to 0.38.0 ([#897](https://github.com/mdn/rari/issues/897)) ([d5e0059](https://github.com/mdn/rari/commit/d5e0059079cb7be6325ee114afb6f61dcc3e3e6d))
* **deps:** bump darling from 0.23.0 to 0.24.0 ([#848](https://github.com/mdn/rari/issues/848)) ([58d19ea](https://github.com/mdn/rari/commit/58d19ea6df715644a34bdf411755c31ca8dff13b))
* **deps:** bump darling from 0.24.0 to 0.24.1 ([#889](https://github.com/mdn/rari/issues/889)) ([c7cf9e5](https://github.com/mdn/rari/commit/c7cf9e5071897c3d910948c349a9b0ffdf31aad7))
* **deps:** bump dirs from 6.0.0 to 7.0.0 ([#900](https://github.com/mdn/rari/issues/900)) ([e078034](https://github.com/mdn/rari/commit/e07803466b2491df78070c0bddaf8124abf24b1d))
* **deps:** bump flate2 from 1.1.9 to 1.1.10 ([#863](https://github.com/mdn/rari/issues/863)) ([1b0e00c](https://github.com/mdn/rari/commit/1b0e00ced7099e9dd7332e01550f9f21f435e0ff))
* **deps:** bump html-escape from 0.2.14 to 0.2.15 ([#861](https://github.com/mdn/rari/issues/861)) ([d69bb4f](https://github.com/mdn/rari/commit/d69bb4fedb97c272f2d54f192f48b3a2a34514b7))
* **deps:** bump icu_collator from 2.2.1 to 2.3.1 ([#887](https://github.com/mdn/rari/issues/887)) ([a92f6b4](https://github.com/mdn/rari/commit/a92f6b45f618a14ed6441adf9cacade3c558163a))
* **deps:** bump icu_locale_core from 2.2.0 to 2.3.0 ([#860](https://github.com/mdn/rari/issues/860)) ([03b460d](https://github.com/mdn/rari/commit/03b460d74d10531635fd18ebc0a4fd6e8fbb1134))
* **deps:** bump ignore from 0.4.27 to 0.4.32 ([#846](https://github.com/mdn/rari/issues/846)) ([3c967f9](https://github.com/mdn/rari/commit/3c967f96a3536636a2170fca14afe7bc51a336e2))
* **deps:** bump ignore from 0.4.32 to 0.4.33 ([#854](https://github.com/mdn/rari/issues/854)) ([f745981](https://github.com/mdn/rari/commit/f7459818b778c556f7c2dffe277b91ea261dd00c))
* **deps:** bump imagesize from 0.14.0 to 0.15.0 ([#845](https://github.com/mdn/rari/issues/845)) ([497da92](https://github.com/mdn/rari/commit/497da92be0f494f22ef7c198c58f5f728dee2046))
* **deps:** bump indexmap from 2.14.0 to 2.14.1 ([#892](https://github.com/mdn/rari/issues/892)) ([2ab7aa6](https://github.com/mdn/rari/commit/2ab7aa699b2d1280ee7ee2c849af423bd6b3cead))
* **deps:** bump json-schema-to-typescript from 15.0.4 to 16.0.0 in /rari-npm ([#862](https://github.com/mdn/rari/issues/862)) ([40973dd](https://github.com/mdn/rari/commit/40973ddfc8a378d01527f60d73c01980369f4f38))
* **deps:** bump json-schema-to-typescript in /rari-npm ([40973dd](https://github.com/mdn/rari/commit/40973ddfc8a378d01527f60d73c01980369f4f38))
* **deps:** bump proc-macro2 from 1.0.106 to 1.0.107 ([#849](https://github.com/mdn/rari/issues/849)) ([feff3ac](https://github.com/mdn/rari/commit/feff3ac4d9bc173c1922b0cd22fffdf1e7aa7718))
* **deps:** bump quick-xml from 0.41.0 to 0.42.0 ([#856](https://github.com/mdn/rari/issues/856)) ([1927894](https://github.com/mdn/rari/commit/1927894e06881d731db71b46970e36bd9563a0d6))
* **deps:** bump regress from 0.11.1 to 0.12.0 ([#886](https://github.com/mdn/rari/issues/886)) ([3728ded](https://github.com/mdn/rari/commit/3728ded919b112e63dd9f2ae48cad65f8772409e))
* **deps:** bump rss from 2.0.13 to 2.1.0 ([#890](https://github.com/mdn/rari/issues/890)) ([48acba4](https://github.com/mdn/rari/commit/48acba4ac2f0770bca6974c1230e086b2f5cd9b0))
* **deps:** bump rss from 2.1.0 to 2.1.1 ([#902](https://github.com/mdn/rari/issues/902)) ([5ae1682](https://github.com/mdn/rari/commit/5ae1682ed3f768c7964670f4d3fc305fab704550))
* **deps:** bump schemars from 1.2.1 to 1.2.2 ([#864](https://github.com/mdn/rari/issues/864)) ([b88ef34](https://github.com/mdn/rari/commit/b88ef3431f19d1c2da764a8f5ab5491e7b8f2bcf))
* **deps:** bump serde from 1.0.228 to 1.0.229 ([#893](https://github.com/mdn/rari/issues/893)) ([e53bb75](https://github.com/mdn/rari/commit/e53bb75c6cc5982cb6ea0bc1417c74a3bbf3d9c1))
* **deps:** bump syn from 3.0.3 to 3.0.5 ([#896](https://github.com/mdn/rari/issues/896)) ([dc624c3](https://github.com/mdn/rari/commit/dc624c3196a5ce2073b30c9a9beb5216458df17f))
* **deps:** bump thiserror from 2.0.18 to 2.0.20 ([#888](https://github.com/mdn/rari/issues/888)) ([ca23690](https://github.com/mdn/rari/commit/ca23690895b5daea46a237967b6e949cdb7db7b8))
* **deps:** bump tokio from 1.52.3 to 1.53.1 ([#894](https://github.com/mdn/rari/issues/894)) ([e7d8f78](https://github.com/mdn/rari/commit/e7d8f7846fa58bda4664838152c3d706a632a7b2))
* **deps:** bump tower-http from 0.6.11 to 0.7.0 ([#840](https://github.com/mdn/rari/issues/840)) ([31cf8a2](https://github.com/mdn/rari/commit/31cf8a213074a1a0cfdf23986ff46c605fd02e3e))
* **deps:** bump tower-http from 0.7.0 to 0.7.1 ([#885](https://github.com/mdn/rari/issues/885)) ([427ee72](https://github.com/mdn/rari/commit/427ee72308f9ff9c3affb416bf919ced3f449ffd))
* **deps:** bump tree-sitter-mdn from 0.1.6 to 0.1.7 ([#898](https://github.com/mdn/rari/issues/898)) ([c1c672b](https://github.com/mdn/rari/commit/c1c672be00745e6b575b2cdb6620f77ad1dc3f06))
* **deps:** bump url from 2.5.4 to 2.5.8 ([#882](https://github.com/mdn/rari/issues/882)) ([cba3546](https://github.com/mdn/rari/commit/cba35469cb0d9321dd8c9b642b9cbf576182d69a))
* **deps:** bump validator from 0.20.0 to 0.21.0 ([#855](https://github.com/mdn/rari/issues/855)) ([f97a9b4](https://github.com/mdn/rari/commit/f97a9b402dfdb3cd75a87424742b19f82aab67e7))
* **templ:** remove `xsltref` ([#867](https://github.com/mdn/rari/issues/867)) ([734de29](https://github.com/mdn/rari/commit/734de29eec886b68a48021e15d2b876fbb81812c))
* **templ:** remove ExperimentalBadge macro ([#878](https://github.com/mdn/rari/issues/878)) ([d6d4e1a](https://github.com/mdn/rari/commit/d6d4e1a26488ecc7c272c0ae65f2076214684593))
* **templs:** remove legacy URL repair from `QuickLinksWithSubpages` ([#866](https://github.com/mdn/rari/issues/866)) ([a882786](https://github.com/mdn/rari/commit/a882786c1220ba6d5e5d291ea4a09e9512834db1))

## [0.2.33](https://github.com/mdn/rari/compare/v0.2.32...v0.2.33) (2026-08-18)


### Bug Fixes

* **jsref:** nest member sub-pages in the JS reference sidebar ([#728](https://github.com/mdn/rari/issues/728)) ([3a77c9c](https://github.com/mdn/rari/commit/3a77c9c9644c0b46c1ee265c0d7592c1ed09be42))
* **sidebar:** details root didn't get localised link ([#837](https://github.com/mdn/rari/issues/837)) ([a2ed41c](https://github.com/mdn/rari/commit/a2ed41cdddf3a8df7e1a964307fd5c66a95d2175))
* **utils:** centralize git calls and panic on non-zero exit codes ([#760](https://github.com/mdn/rari/issues/760)) ([38638cc](https://github.com/mdn/rari/commit/38638ccc547f4210df3bf835f723f494ebafe893))

## [0.2.32](https://github.com/mdn/rari/compare/v0.2.31...v0.2.32) (2026-08-14)


### Features

* **baseline:** mock baseline icon in deprecated_inline ([#832](https://github.com/mdn/rari/issues/832)) ([d5e518f](https://github.com/mdn/rari/commit/d5e518fefc7a7f803fd166760417509ec1ee7778))
* **baseline:** mock baseline removing icon in deprecated_inline ([#833](https://github.com/mdn/rari/issues/833)) ([822d6c9](https://github.com/mdn/rari/commit/822d6c95b99b692cbdac1fd463dcc3180da1e06c))


### Miscellaneous

* **deps:** bump quote from 1.0.46 to 1.0.47 ([#829](https://github.com/mdn/rari/issues/829)) ([2fe9576](https://github.com/mdn/rari/commit/2fe9576d20efb4f1dff87109b0121f88a1af1555))
* **deps:** bump tree-sitter-mdn from 0.1.5 to 0.1.6 ([#830](https://github.com/mdn/rari/issues/830)) ([2ff4b75](https://github.com/mdn/rari/commit/2ff4b75d8850d89bb7af35b7ab7ccac3f045c41b))

## [0.2.31](https://github.com/mdn/rari/compare/v0.2.30...v0.2.31) (2026-08-12)


### Features

* **baseline:** hide deprecated banner/icon when we have a baseline one ([#818](https://github.com/mdn/rari/issues/818)) ([c3c58a2](https://github.com/mdn/rari/commit/c3c58a2d447fe3f50b4fa403af9f9b19dbe1ddd4))
* **baseline:** mock discouraged banner and sidebar icon ([#819](https://github.com/mdn/rari/issues/819)) ([6248bc3](https://github.com/mdn/rari/commit/6248bc3973b6056a405f4c8fa058cfe0e4601f92))


### Bug Fixes

* **css_info:** don't translate the initial value `all` ([#808](https://github.com/mdn/rari/issues/808)) ([a54451b](https://github.com/mdn/rari/commit/a54451bf4041a63799edd006e7a666f05f50a5f5))
* **css_ref:** ignore vendor-prefix when sorting properties ([#827](https://github.com/mdn/rari/issues/827)) ([a66dc84](https://github.com/mdn/rari/commit/a66dc846a4fd2a33f45a76747072e62a9198b74f))
* **serve:** bind to localhost instead of all interfaces ([#828](https://github.com/mdn/rari/issues/828)) ([9091ca5](https://github.com/mdn/rari/commit/9091ca5c9ee45d39bbd875198c2e4bcffb9d7312))


### Miscellaneous

* **deps:** bump html-minifier from 5.0.0 to 5.0.2 ([#823](https://github.com/mdn/rari/issues/823)) ([0d93a5b](https://github.com/mdn/rari/commit/0d93a5b04dd4d1d3876f333ab4ba08eec61740eb))
* **deps:** bump js-yaml from 4.2.0 to 4.3.1 in /rari-npm ([#825](https://github.com/mdn/rari/issues/825)) ([bd34121](https://github.com/mdn/rari/commit/bd341219ed6a1e8bc65321dec5fcf37ae2789d1d))
* **deps:** bump lol_html from 3.0.0 to 3.0.1 ([#822](https://github.com/mdn/rari/issues/822)) ([4ad3ebd](https://github.com/mdn/rari/commit/4ad3ebd6956473e1e3e3f26ec4484c7133019790))
* **deps:** bump quick-xml from 0.40.1 to 0.41.0 ([#805](https://github.com/mdn/rari/issues/805)) ([09a84c6](https://github.com/mdn/rari/commit/09a84c603e3ab80443e3a90df7411ab560380646))

## [0.2.30](https://github.com/mdn/rari/compare/v0.2.29...v0.2.30) (2026-08-06)


### Features

* **baseline:** add discouraged icons to sidebars, expose single status key ([#816](https://github.com/mdn/rari/issues/816)) ([e6f0449](https://github.com/mdn/rari/commit/e6f0449addac887793d78915b56a4e6340c7ab80))
* **baseline:** include data for discouraged features ([#311](https://github.com/mdn/rari/issues/311)) ([d0cb903](https://github.com/mdn/rari/commit/d0cb90321569a57db9503f11b099ecb6aa1ed9b2))

## [0.2.29](https://github.com/mdn/rari/compare/v0.2.28...v0.2.29) (2026-07-31)


### Bug Fixes

* **css_ref:** render backticks in titles as `<code>` ([#673](https://github.com/mdn/rari/issues/673)) ([732affa](https://github.com/mdn/rari/commit/732affa97117bed1b7242936109d4b3fded0544d))
* **curriculum:** preserve frontmatter when fixing flaws ([#774](https://github.com/mdn/rari/issues/774)) ([0b3f3c4](https://github.com/mdn/rari/commit/0b3f3c423581f43ffafadd36fc5e8573df0007e0))
* default BUILD_OUT_ROOT to ./build ([3b8cce4](https://github.com/mdn/rari/commit/3b8cce4d68d4de6c75ced584be38410ca2c60a56))
* **issues:** report 1-based line/column consistently ([#777](https://github.com/mdn/rari/issues/777)) ([6efd645](https://github.com/mdn/rari/commit/6efd6457553ad45803acf59a41060e30929b6c89))
* **jsxref:** build Web/JavaScript index to resolve names ([#715](https://github.com/mdn/rari/issues/715)) ([2ff4f72](https://github.com/mdn/rari/commit/2ff4f726ada151724e3eec813c6311c48bfdc83f))
* **redirects:** accept any whitespace as delimiter, normalize to tabs ([#770](https://github.com/mdn/rari/issues/770)) ([cd9f8ba](https://github.com/mdn/rari/commit/cd9f8ba828f697a76cdb4ee3ad56ebf18b2326f3))
* **settings:** default BUILD_OUT_ROOT to ./build ([#752](https://github.com/mdn/rari/issues/752)) ([3b8cce4](https://github.com/mdn/rari/commit/3b8cce4d68d4de6c75ced584be38410ca2c60a56))
* **sidebar:** render nested subpages as details ([#654](https://github.com/mdn/rari/issues/654)) ([3a661ca](https://github.com/mdn/rari/commit/3a661ca2aad5fed770e148b7ff1c989bdc722c21))


### Miscellaneous

* **deps:** bump chrono from 0.4.44 to 0.4.45 ([#796](https://github.com/mdn/rari/issues/796)) ([33c443b](https://github.com/mdn/rari/commit/33c443b79ce6ef94f66af648d16b058c88055208))
* **deps:** bump clap from 4.6.1 to 4.6.2 ([#802](https://github.com/mdn/rari/issues/802)) ([83bea8e](https://github.com/mdn/rari/commit/83bea8ed95d9c5b64c3c372c565253fcec25b795))
* **deps:** bump crossbeam-channel from 0.5.15 to 0.5.16 ([#804](https://github.com/mdn/rari/issues/804)) ([f8bce51](https://github.com/mdn/rari/commit/f8bce5158c0da79942ed9d02062653a0a22f9f7e))
* **deps:** bump quinn-proto from 0.11.14 to 0.11.16 ([#810](https://github.com/mdn/rari/issues/810)) ([c878753](https://github.com/mdn/rari/commit/c8787536a8ca57e667e763cf1f752cc6b8f58ddb))
* **deps:** bump rand from 0.10.1 to 0.10.2 ([#803](https://github.com/mdn/rari/issues/803)) ([707c356](https://github.com/mdn/rari/commit/707c3563491d557eaeb8e7dd3968e9b1b214236e))
* **deps:** bump regex from 1.12.4 to 1.13.1 ([#814](https://github.com/mdn/rari/issues/814)) ([471c532](https://github.com/mdn/rari/commit/471c532d2bf27b340a357194dfbfc9bf23eb6ef5))
* **deps:** bump serde_json from 1.0.150 to 1.0.151 ([#807](https://github.com/mdn/rari/issues/807)) ([f4b9477](https://github.com/mdn/rari/commit/f4b94779f0882cb4c1604a324bb22252244b6d00))
* **deps:** bump serial_test from 3.5.0 to 4.0.1 ([#815](https://github.com/mdn/rari/issues/815)) ([5c39f37](https://github.com/mdn/rari/commit/5c39f37bc0ae6392a168dcbce01ed58204830dc5))
* **deps:** bump syn from 2.0.118 to 2.0.119 ([#795](https://github.com/mdn/rari/issues/795)) ([b345764](https://github.com/mdn/rari/commit/b3457643590a0e3f713bf8fb6d5fd3e6ba271de9))
* **deps:** bump tar ([7c975ab](https://github.com/mdn/rari/commit/7c975abff38876d863de8e78014698fbbd6f50ab))
* **deps:** bump tar from 7.5.19 to 7.5.20 in /rari-npm in the npm-prod group ([#794](https://github.com/mdn/rari/issues/794)) ([57e46e1](https://github.com/mdn/rari/commit/57e46e180064ac47f7859da6b28ca74a19b68ca0))
* **deps:** bump tar from 7.5.20 to 7.5.21 in /rari-npm ([#811](https://github.com/mdn/rari/issues/811)) ([6e4fe57](https://github.com/mdn/rari/commit/6e4fe57e28e095448024ff2844f992265283493a))
* **deps:** bump tar from 7.5.21 to 7.5.22 in /rari-npm in the npm-prod group across 1 directory ([#813](https://github.com/mdn/rari/issues/813)) ([7c975ab](https://github.com/mdn/rari/commit/7c975abff38876d863de8e78014698fbbd6f50ab))
* **deps:** bump tar in /rari-npm in the npm-prod group ([57e46e1](https://github.com/mdn/rari/commit/57e46e180064ac47f7859da6b28ca74a19b68ca0))

## [0.2.28](https://github.com/mdn/rari/compare/v0.2.27...v0.2.28) (2026-07-10)


### Bug Fixes

* **ci:** pin npx fred-ssr and rari to their [@mdn](https://github.com/mdn) packages ([#771](https://github.com/mdn/rari/issues/771)) ([2e0b8a1](https://github.com/mdn/rari/commit/2e0b8a135191c5d81665198e73d45f799b1f0ea3))
* **deps:** pin npm packages though package.json ([#745](https://github.com/mdn/rari/issues/745)) ([e92b367](https://github.com/mdn/rari/commit/e92b367b464c9baa2ccfd89c90fc4caf8d4a4dfd))


### Miscellaneous

* **deps:** bump anyhow from 1.0.102 to 1.0.103 ([#781](https://github.com/mdn/rari/issues/781)) ([c041dab](https://github.com/mdn/rari/commit/c041dab386b56fe2cb27a0c8eb2a1742ef1e10c5))
* **deps:** bump html-escape from 0.2.13 to 0.2.14 ([#787](https://github.com/mdn/rari/issues/787)) ([b890dea](https://github.com/mdn/rari/commit/b890dea1f317be1badc080c07013413264ec8b48))
* **deps:** bump https-proxy-agent from 9.0.0 to 9.1.0 in /rari-npm in the npm-prod group ([#761](https://github.com/mdn/rari/issues/761)) ([aeda9fc](https://github.com/mdn/rari/commit/aeda9fcd8f86af28ce22d86c24175413e1fcbc05))
* **deps:** bump https-proxy-agent in /rari-npm in the npm-prod group ([aeda9fc](https://github.com/mdn/rari/commit/aeda9fcd8f86af28ce22d86c24175413e1fcbc05))
* **deps:** bump icu_collator from 2.2.0 to 2.2.1 ([#780](https://github.com/mdn/rari/issues/780)) ([ac43aba](https://github.com/mdn/rari/commit/ac43aba16b352f0f090e7d8c152633bacac72092))
* **deps:** bump ignore from 0.4.25 to 0.4.26 ([#756](https://github.com/mdn/rari/issues/756)) ([92f805f](https://github.com/mdn/rari/commit/92f805fb2fcccf38af77639017e7346eac21bf8a))
* **deps:** bump ignore from 0.4.26 to 0.4.27 ([#785](https://github.com/mdn/rari/issues/785)) ([0555b63](https://github.com/mdn/rari/commit/0555b63926e540e9036617761afec93854597c1e))
* **deps:** bump itertools from 0.14.0 to 0.15.0 ([#764](https://github.com/mdn/rari/issues/764)) ([a931281](https://github.com/mdn/rari/commit/a9312818c45a7e09015fd3e1b3c722c7dec81476))
* **deps:** bump js-yaml from 4.1.1 to 4.2.0 in /rari-npm ([#765](https://github.com/mdn/rari/issues/765)) ([e21a835](https://github.com/mdn/rari/commit/e21a83544852ac6f1802094011c9954a7e6a6c97))
* **deps:** bump lol_html from 2.9.0 to 3.0.0 ([#749](https://github.com/mdn/rari/issues/749)) ([7674ef2](https://github.com/mdn/rari/commit/7674ef28a946eed044827687595a47446931c7e2))
* **deps:** bump memchr from 2.8.0 to 2.8.1 ([#750](https://github.com/mdn/rari/issues/750)) ([a5fedaa](https://github.com/mdn/rari/commit/a5fedaa9e3ac11b79f6be4acb3e87f37a9806245))
* **deps:** bump memchr from 2.8.1 to 2.8.3 ([#784](https://github.com/mdn/rari/issues/784)) ([3ca03da](https://github.com/mdn/rari/commit/3ca03dae9941e12a8e3392fe421bc3fbf7bb5257))
* **deps:** bump MSRV from 1.90 to 1.97 ([#788](https://github.com/mdn/rari/issues/788)) ([b6c16be](https://github.com/mdn/rari/commit/b6c16be116188ff19459c1460ba442568ea347ba))
* **deps:** bump quote from 1.0.45 to 1.0.46 ([#768](https://github.com/mdn/rari/issues/768)) ([ed28cca](https://github.com/mdn/rari/commit/ed28ccac0895124be9b7317fde6dbece23d2bc0b))
* **deps:** bump regex from 1.12.3 to 1.12.4 ([#755](https://github.com/mdn/rari/issues/755)) ([2eb3f54](https://github.com/mdn/rari/commit/2eb3f54572f63832bca2e1f23f529cdf470c25df))
* **deps:** bump syn from 2.0.117 to 2.0.118 ([#763](https://github.com/mdn/rari/issues/763)) ([f2a3c87](https://github.com/mdn/rari/commit/f2a3c870f708d97916578bca2de800700a14afe5))
* **deps:** bump tar from 7.5.15 to 7.5.16 in /rari-npm in the npm-prod group ([#753](https://github.com/mdn/rari/issues/753)) ([100b9cf](https://github.com/mdn/rari/commit/100b9cf245b6fdce5744055de7cd5cd6c9212de4))
* **deps:** bump tar from 7.5.16 to 7.5.19 in /rari-npm in the npm-prod group ([#779](https://github.com/mdn/rari/issues/779)) ([e8b8ca9](https://github.com/mdn/rari/commit/e8b8ca9826c1b2092e9e0828816188ba2e190dd1))
* **deps:** bump tar in /rari-npm in the npm-prod group ([e8b8ca9](https://github.com/mdn/rari/commit/e8b8ca9826c1b2092e9e0828816188ba2e190dd1))
* **deps:** bump tar in /rari-npm in the npm-prod group ([100b9cf](https://github.com/mdn/rari/commit/100b9cf245b6fdce5744055de7cd5cd6c9212de4))
* **deps:** bump tower-http from 0.6.11 to 0.7.0 ([#762](https://github.com/mdn/rari/issues/762)) ([eff994d](https://github.com/mdn/rari/commit/eff994d30c123a8fd2fccb1169f361e6f62102da))
* **deps:** bump tracing from 0.1.41 to 0.1.44 ([#751](https://github.com/mdn/rari/issues/751)) ([afed0d2](https://github.com/mdn/rari/commit/afed0d2a53c5e6eb4399dc2e181ed73cddb9055d))
* **deps:** bump tracing-subscriber from 0.3.20 to 0.3.23 ([#754](https://github.com/mdn/rari/issues/754)) ([6ab7a47](https://github.com/mdn/rari/commit/6ab7a471027dbad7ba767eb85ebd6af36a9de5e9))
* **deps:** bump unescaper from 0.1.8 to 0.2.0 ([#786](https://github.com/mdn/rari/issues/786)) ([78e9517](https://github.com/mdn/rari/commit/78e95173d2dfac1860ca9d75456fb57616af21a9))

## [0.2.27](https://github.com/mdn/rari/compare/v0.2.26...v0.2.27) (2026-06-02)


### Features

* **baseline:** supplement with developer signals data ([#734](https://github.com/mdn/rari/issues/734)) ([ef05320](https://github.com/mdn/rari/commit/ef05320c21d002e166d490aa9c23273b93a24a4b))


### Miscellaneous

* **deps:** bump scraper from 0.26.0 to 0.27.0 ([#742](https://github.com/mdn/rari/issues/742)) ([5db4b28](https://github.com/mdn/rari/commit/5db4b2844060e625f69867c646c4a2e3705dfb28))
* **deps:** bump self_update from 0.42.0 to 0.44.0 ([#724](https://github.com/mdn/rari/issues/724)) ([51e0b37](https://github.com/mdn/rari/commit/51e0b371e15e340b7844f638f536e97201ce70c6))
* **deps:** bump serde_json from 1.0.149 to 1.0.150 ([#740](https://github.com/mdn/rari/issues/740)) ([b8c9c32](https://github.com/mdn/rari/commit/b8c9c32a63bca6dccf95ec6ff6a1758ffb0d6640))
* **deps:** bump serial_test from 3.4.0 to 3.5.0 ([#741](https://github.com/mdn/rari/issues/741)) ([d4b4d5f](https://github.com/mdn/rari/commit/d4b4d5f618848f86b71c56517a10baa2f8e90b39))
* **deps:** bump tokio from 1.50.0 to 1.52.3 ([#743](https://github.com/mdn/rari/issues/743)) ([9088e9b](https://github.com/mdn/rari/commit/9088e9b8e8e450089a4f7e8ca7b1191c7c899b79))

## [0.2.26](https://github.com/mdn/rari/compare/v0.2.25...v0.2.26) (2026-06-01)


### Features

* **cli:** add `--grep` build option ([#717](https://github.com/mdn/rari/issues/717)) ([992bb2b](https://github.com/mdn/rari/commit/992bb2b817156fc0441eb05fbe95685311fbd3e4))
* **cli:** add `--locale` build option ([#698](https://github.com/mdn/rari/issues/698)) ([f2addf3](https://github.com/mdn/rari/commit/f2addf3938cc45af88e4f02d2f748878b880297d))


### Bug Fixes

* **issues:** fix corrupted positions in nested template macros ([#700](https://github.com/mdn/rari/issues/700)) ([1d32fee](https://github.com/mdn/rari/commit/1d32fee9c75123702b7ee89ebdfbcb152a698255))
* **specs:** make `filename` optional ([#737](https://github.com/mdn/rari/issues/737)) ([029efef](https://github.com/mdn/rari/commit/029efefe7f001945b684321db1df7a357f099cca))


### Miscellaneous

* **deps:** bump config from 0.15.22 to 0.15.23 ([#720](https://github.com/mdn/rari/issues/720)) ([5a81707](https://github.com/mdn/rari/commit/5a8170738046700432cc266262afc96d5d165869))
* **deps:** bump dashmap from 6.1.0 to 6.2.1 ([#721](https://github.com/mdn/rari/issues/721)) ([1db4f45](https://github.com/mdn/rari/commit/1db4f45c7c66639ee87bf2ad1501e5f12bc0a554))
* **deps:** bump tar from 0.4.45 to 0.4.46 ([#722](https://github.com/mdn/rari/issues/722)) ([6e5a1e5](https://github.com/mdn/rari/commit/6e5a1e591bb0eb33e5d2c564a8196be7a5ce3370))
* **deps:** bump tower-http from 0.6.8 to 0.6.11 ([#723](https://github.com/mdn/rari/issues/723)) ([8a756ed](https://github.com/mdn/rari/commit/8a756eda35b808e86d4eaa46c329b3773142637a))
* **templ:** remove unused templates ([#726](https://github.com/mdn/rari/issues/726)) ([bf8b691](https://github.com/mdn/rari/commit/bf8b691f1ae7aafdb9970b40cab859c7d1fcd671))

## [0.2.25](https://github.com/mdn/rari/compare/v0.2.24...v0.2.25) (2026-05-22)


### Features

* **cli:** accept positional FILES on build, deprecate -f/--files ([#697](https://github.com/mdn/rari/issues/697)) ([7869bf8](https://github.com/mdn/rari/commit/7869bf80ae7421aa1e1411a692d2876617ef7bb5))
* **cssxref:** build Web/CSS/Reference index to resolve links ([#682](https://github.com/mdn/rari/issues/682)) ([1f50664](https://github.com/mdn/rari/commit/1f50664e4f23f03320ed74be3e1fbf468830b93a))
* **domxref:** build Web/API index to resolve links ([#672](https://github.com/mdn/rari/issues/672)) ([d9f465e](https://github.com/mdn/rari/commit/d9f465e79b392d6bc4ee1553803933d43c7b672f))
* **templ-stats:** report unused, translated-only, and invalid templates ([#695](https://github.com/mdn/rari/issues/695)) ([8164bc7](https://github.com/mdn/rari/commit/8164bc78c7ad671887494cca8cd9291954d92f8d))


### Bug Fixes

* **vscode:** run cargo with --locked ([#694](https://github.com/mdn/rari/issues/694)) ([72e0779](https://github.com/mdn/rari/commit/72e0779e3a825e702ebfe6d4e54e9ecedddeb90f))

## [0.2.24](https://github.com/mdn/rari/compare/v0.2.23...v0.2.24) (2026-05-20)


### Features

* **diff-test:** add --flaws option ([#693](https://github.com/mdn/rari/issues/693)) ([557cf17](https://github.com/mdn/rari/commit/557cf174ead46a8644b23b656a9f9f7cbb2055a9))
* **types:** sync `PageType` with `front-matter-config.json` ([#713](https://github.com/mdn/rari/issues/713)) ([b190d97](https://github.com/mdn/rari/commit/b190d97e17581da599a61469ca39b3f08744db46))


### Miscellaneous

* **deps:** bump ansi-to-html from 0.2.2 to 0.2.3 ([#712](https://github.com/mdn/rari/issues/712)) ([ce2c541](https://github.com/mdn/rari/commit/ce2c5411962bd430b95683882b7f97df4eda436d))
* **deps:** bump axum from 0.8.8 to 0.8.9 ([#709](https://github.com/mdn/rari/issues/709)) ([991e647](https://github.com/mdn/rari/commit/991e647ec2d3dc4899e90fa3216781f51df1d1eb))
* **deps:** bump lol_html from 2.8.1 to 2.9.0 ([#710](https://github.com/mdn/rari/issues/710)) ([d5b3680](https://github.com/mdn/rari/commit/d5b36803c5a928954d72d04454e5b118bf19f99f))
* **deps:** bump quick-xml from 0.39.4 to 0.40.1 ([#708](https://github.com/mdn/rari/issues/708)) ([0b477e1](https://github.com/mdn/rari/commit/0b477e11e14fb9023ddd1a967a659ddf06d8f07b))
* **deps:** bump self_update from 0.42.0 to 0.44.0 ([#711](https://github.com/mdn/rari/issues/711)) ([9322e2d](https://github.com/mdn/rari/commit/9322e2db44398a07f0a3be46f209b31c0f332e9d))
* **deps:** sync `Cargo.lock` ([#704](https://github.com/mdn/rari/issues/704)) ([a5a3601](https://github.com/mdn/rari/commit/a5a360184505723da6ba921a2fb487aa2b0eb3c9))
* **deps:** sync `Cargo.lock` ([#714](https://github.com/mdn/rari/issues/714)) ([2f86f10](https://github.com/mdn/rari/commit/2f86f1014b42345c1c8e6e8088725940891058da))

## [0.2.23](https://github.com/mdn/rari/compare/v0.2.22...v0.2.23) (2026-05-15)


### Bug Fixes

* **css-syntax:** apply multipliers to literal tokens ([#669](https://github.com/mdn/rari/issues/669)) ([8a66374](https://github.com/mdn/rari/commit/8a6637437b357022990f100379f719e4c409e4d5))
* **cssinfo,csssyntax:** report links as `templ-*-link` ([#670](https://github.com/mdn/rari/issues/670)) ([1a5c41e](https://github.com/mdn/rari/commit/1a5c41e4516c44b1621754247ff63189fb1ce184))


### Miscellaneous

* **deps:** bump base16ct from 0.2.0 to 1.0.0 ([#675](https://github.com/mdn/rari/issues/675)) ([e1b8ae3](https://github.com/mdn/rari/commit/e1b8ae366d2772c0cf8a5db826d58c0c48a88fad))
* **deps:** bump const_format from 0.2.35 to 0.2.36 ([#676](https://github.com/mdn/rari/issues/676)) ([8eed53c](https://github.com/mdn/rari/commit/8eed53cf6a3fc44cac3ff9a244cdc3390f2f511b))
* **deps:** bump quick-xml from 0.39.2 to 0.39.4 ([#679](https://github.com/mdn/rari/issues/679)) ([4b86776](https://github.com/mdn/rari/commit/4b867768503c4aa319c70cf718fd575666aea474))
* **deps:** bump rss from 2.0.12 to 2.0.13 ([#678](https://github.com/mdn/rari/issues/678)) ([4a626b9](https://github.com/mdn/rari/commit/4a626b92fbc4d2e1f76b0d32472bcb729153cdbc))
* **deps:** bump sha2 from 0.10.9 to 0.11.0 ([#627](https://github.com/mdn/rari/issues/627)) ([e999511](https://github.com/mdn/rari/commit/e99951159a36fc2654ffd6d29f868eb901080e5a))
* **deps:** bump tar from 7.5.13 to 7.5.15 in /rari-npm in the npm-prod group ([#674](https://github.com/mdn/rari/issues/674)) ([20c3ed1](https://github.com/mdn/rari/commit/20c3ed1307a86668c3370b569f0eb26ddc9e6802))
* **deps:** bump tar in /rari-npm in the npm-prod group ([20c3ed1](https://github.com/mdn/rari/commit/20c3ed1307a86668c3370b569f0eb26ddc9e6802))
* **deps:** bump tempfile from 3.20.0 to 3.27.0 ([#677](https://github.com/mdn/rari/issues/677)) ([578b0a2](https://github.com/mdn/rari/commit/578b0a2699661771db91216ef4b0c1934b481ff3))

## [0.2.22](https://github.com/mdn/rari/compare/v0.2.21...v0.2.22) (2026-05-06)


### Features

* **doc:** add localized `title` to external links ([#658](https://github.com/mdn/rari/issues/658)) ([56842cc](https://github.com/mdn/rari/commit/56842cc9fb1b6566e57907ad6471aa17bd9a863c))
* **doc:** collect fragment IDs into `index.json` ([#653](https://github.com/mdn/rari/issues/653)) ([1337857](https://github.com/mdn/rari/commit/1337857286d6b310ca81988c85197aa3a95f6f0b))


### Bug Fixes

* **doc:** fallback blog posts to en-US ([#657](https://github.com/mdn/rari/issues/657)) ([623bf44](https://github.com/mdn/rari/commit/623bf44b162250f07073ad110976705e48c87095))


### Miscellaneous

* **cli:** count issues by locale ([#656](https://github.com/mdn/rari/issues/656)) ([bb9e7d4](https://github.com/mdn/rari/commit/bb9e7d4c062609d8af42d9d2b8d72664970b37b6))
* **deps:** bump icu_collator from 2.1.1 to 2.2.0 ([#661](https://github.com/mdn/rari/issues/661)) ([8aa0b97](https://github.com/mdn/rari/commit/8aa0b974e7ad126b149c9a3fd2e37109d4ceed82))
* **deps:** bump inventory from 0.3.22 to 0.3.24 ([#663](https://github.com/mdn/rari/issues/663)) ([fe0a912](https://github.com/mdn/rari/commit/fe0a912ada562cadf43be224b8890c4a8bdfcae0))
* **deps:** bump lol_html from 2.7.2 to 2.8.1 ([#662](https://github.com/mdn/rari/issues/662)) ([b2e22fe](https://github.com/mdn/rari/commit/b2e22feb1073d8c3cecde9e65ef3cbba8b7932d4))
* **deps:** remove unused dependencies ([#666](https://github.com/mdn/rari/issues/666)) ([18d4a83](https://github.com/mdn/rari/commit/18d4a83806336b652c9ef7250ee899e21c03c5f4))

## [0.2.21](https://github.com/mdn/rari/compare/v0.2.20...v0.2.21) (2026-04-28)


### Features

* **md:** inject `data-sourcepos` into raw HTML `<a>` tags ([#615](https://github.com/mdn/rari/issues/615)) ([b51fa12](https://github.com/mdn/rari/commit/b51fa129a294960c946b4b77205b90e5b3694929))


### Bug Fixes

* **doc:** build generic pages only in en-US ([#644](https://github.com/mdn/rari/issues/644)) ([7d38158](https://github.com/mdn/rari/commit/7d3815817b94a1566bbdcb150e0f55aa4378c76d))


### Miscellaneous

* **deps:** bump clap from 4.6.0 to 4.6.1 ([#649](https://github.com/mdn/rari/issues/649)) ([41cec79](https://github.com/mdn/rari/commit/41cec79a5286b3980e5dd48191ff6ad97f30691a))
* **deps:** bump indexmap from 2.13.0 to 2.14.0 ([#651](https://github.com/mdn/rari/issues/651)) ([4001742](https://github.com/mdn/rari/commit/4001742a914f4dcae16d150f0ad58139d8f27c73))
* **deps:** bump rayon from 1.11.0 to 1.12.0 ([#650](https://github.com/mdn/rari/issues/650)) ([dd621cb](https://github.com/mdn/rari/commit/dd621cbaaaf590fd6b9d3bedd55e84b2010a2c3d))
* **deps:** bump regress from 0.10.5 to 0.11.1 ([#652](https://github.com/mdn/rari/issues/652)) ([d4507a6](https://github.com/mdn/rari/commit/d4507a6e28087e23bd8550a5611b12cc8157188f))
* **deps:** bump rustls-webpki from 0.103.10 to 0.103.13 ([#645](https://github.com/mdn/rari/issues/645)) ([751c20d](https://github.com/mdn/rari/commit/751c20de10ccbeb06ed740a1697fe959c5063375))

## [0.2.20](https://github.com/mdn/rari/compare/v0.2.19...v0.2.20) (2026-04-21)


### Features

* **homepage:** source latest news from blog ([#632](https://github.com/mdn/rari/issues/632)) ([bf8bea2](https://github.com/mdn/rari/commit/bf8bea21b267f0e146ba2313a2f6c85fb5001a9e))


### Bug Fixes

* **badges:** use span role=img with aria-label + move inside link ([#635](https://github.com/mdn/rari/issues/635)) ([4b1257d](https://github.com/mdn/rari/commit/4b1257d38a3bdf95e6a6d824df98b1697c23496a))
* **doc:** fall back to en-US redirect for unredirected locale URLs ([#618](https://github.com/mdn/rari/issues/618)) ([d095d32](https://github.com/mdn/rari/commit/d095d3243c0d599dfec992b912d3a062d23bb797))
* **issues:** identify source for sidebar link issues ([#641](https://github.com/mdn/rari/issues/641)) ([ccb6d3b](https://github.com/mdn/rari/commit/ccb6d3bcfa4dbdfef14ce5a9984a33ee208a7d53))


### Miscellaneous

* **deps:** bump to scraper 0.26, html5ever 0.39, ego-tree 0.11 ([#605](https://github.com/mdn/rari/issues/605)) ([502167a](https://github.com/mdn/rari/commit/502167a405bcdcf0d1b3f1e967e06b38304b4210))

## [0.2.19](https://github.com/mdn/rari/compare/v0.2.18...v0.2.19) (2026-04-17)


### Bug Fixes

* **fix_img:** decode percent-encoded `src` before looking up image on disk ([#630](https://github.com/mdn/rari/issues/630)) ([16396c3](https://github.com/mdn/rari/commit/16396c3a334b5a377915046afade639f0d2fc72e))
* **tools:** treat _/- as non-delimiters in slug prefix check ([[#620](https://github.com/mdn/rari/issues/620)](https://github.com/mdn/rari/issues/620)) ([3c896bd](https://github.com/mdn/rari/commit/3c896bda59aa2cc17e48b6951b344a87e6eaa6cf))

## [0.2.18](https://github.com/mdn/rari/compare/v0.2.17...v0.2.18) (2026-04-17)


### Bug Fixes

* **css-syntax:** support stacked multipliers like `{n}?` ([#631](https://github.com/mdn/rari/issues/631)) ([2f55c92](https://github.com/mdn/rari/commit/2f55c92430dcd5656beed94e0d48ce65eb69a40f))
* **tools:** fix multiple flaws on the same line ([#621](https://github.com/mdn/rari/issues/621)) ([d730897](https://github.com/mdn/rari/commit/d730897e6562ea47d1b35994032443346d3ee748))

## [0.2.17](https://github.com/mdn/rari/compare/v0.2.16...v0.2.17) (2026-04-14)


### Bug Fixes

* **curriculum:** modules not displaying on landing page ([#623](https://github.com/mdn/rari/issues/623)) ([7d07997](https://github.com/mdn/rari/commit/7d0799781d725025c6528ef77b0f189b0456a8c8))
* **curriculum:** sidebar not nesting correctly ([7d07997](https://github.com/mdn/rari/commit/7d0799781d725025c6528ef77b0f189b0456a8c8))
* **doc:** fix `{{Next}}` + `{{NextMenu}}` issues ([#619](https://github.com/mdn/rari/issues/619)) ([97b7cc5](https://github.com/mdn/rari/commit/97b7cc5842852c480f2e4f7f56c99f3e97964ef4))
* **doc:** lowercase local image sources ([#617](https://github.com/mdn/rari/issues/617)) ([8969872](https://github.com/mdn/rari/commit/896987228f3e49f306fa37f09ed19d0f034aa736))


### Miscellaneous

* **deps:** bump clap from 4.5.60 to 4.6.0 ([#606](https://github.com/mdn/rari/issues/606)) ([a860812](https://github.com/mdn/rari/commit/a860812cb6c4d8c208e0f2480650e84f7c21e466))
* **deps:** bump comrak from 0.39.0 to 0.50.0 ([#540](https://github.com/mdn/rari/issues/540)) ([9898adc](https://github.com/mdn/rari/commit/9898adc6f570a055133f1e93fbaeae943be5a57d))
* **deps:** bump comrak from 0.50.0 to 0.52.0 ([#612](https://github.com/mdn/rari/issues/612)) ([dbd1dcb](https://github.com/mdn/rari/commit/dbd1dcbb746421aca8ccb8ada4836905349c038d))
* **deps:** bump config from 0.15.11 to 0.15.22 ([#604](https://github.com/mdn/rari/issues/604)) ([ae11b4c](https://github.com/mdn/rari/commit/ae11b4c7292014e74c5ff79d7af2dcc8e95b5c34))
* **deps:** bump fake from 4.4.0 to 5.1.0 ([#607](https://github.com/mdn/rari/issues/607)) ([62aa201](https://github.com/mdn/rari/commit/62aa2014663dcf89fb206e4daedde53a45f39084))
* **deps:** bump https-proxy-agent from 8.0.0 to 9.0.0 in /rari-npm ([#611](https://github.com/mdn/rari/issues/611)) ([3fe1034](https://github.com/mdn/rari/commit/3fe1034ecf1f1234ef7473578068ab504e50ef77))
* **deps:** bump icu_locale_core from 2.1.1 to 2.2.0 ([#613](https://github.com/mdn/rari/issues/613)) ([57baa96](https://github.com/mdn/rari/commit/57baa964b91f8ed260a7e214a87dcc5285bf25a2))
* **deps:** bump lodash from 4.17.23 to 4.18.1 in /rari-npm ([#609](https://github.com/mdn/rari/issues/609)) ([5690775](https://github.com/mdn/rari/commit/56907754c68870413925d3e3dc9450fbac63f1da))
* **deps:** bump lol_html from 2.7.1 to 2.7.2 ([#626](https://github.com/mdn/rari/issues/626)) ([0ba3fe0](https://github.com/mdn/rari/commit/0ba3fe0ef70efd1fbf57cb1a6c20dc0e0f2ac503))
* **deps:** bump quick-xml from 0.39.0 to 0.39.2 ([#614](https://github.com/mdn/rari/issues/614)) ([75f39f0](https://github.com/mdn/rari/commit/75f39f03af2d5f234da3f67a6f83d2e15933e16b))
* **deps:** bump rand from 0.10.0 to 0.10.1 ([#628](https://github.com/mdn/rari/issues/628)) ([fb16de3](https://github.com/mdn/rari/commit/fb16de3bf5f651fd6f391fdd876e998adcdc4434))
* **deps:** bump schemars from 1.2.0 to 1.2.1 ([#608](https://github.com/mdn/rari/issues/608)) ([d0813d6](https://github.com/mdn/rari/commit/d0813d63b55117b28b856c8f9c7d921581f101bc))
* **deps:** bump semver from 1.0.27 to 1.0.28 ([#625](https://github.com/mdn/rari/issues/625)) ([09bde91](https://github.com/mdn/rari/commit/09bde916a9b48c18ea708109fe60616b98445951))
* **deps:** bump tar from 7.5.12 to 7.5.13 in /rari-npm in the npm-prod group ([#603](https://github.com/mdn/rari/issues/603)) ([b385856](https://github.com/mdn/rari/commit/b385856b6d7569a5f4876639d84cb79fd9be9102))
* **deps:** bump tar in /rari-npm in the npm-prod group ([b385856](https://github.com/mdn/rari/commit/b385856b6d7569a5f4876639d84cb79fd9be9102))

## [0.2.16](https://github.com/mdn/rari/compare/v0.2.15...v0.2.16) (2026-03-26)


### Bug Fixes

* **doc:** derive ListGroups letter from API overview page ([#599](https://github.com/mdn/rari/issues/599)) ([ac5b0cb](https://github.com/mdn/rari/commit/ac5b0cbf6a8cb35c44ee902ff0d2eeb2d0f2bdff))


### Miscellaneous

* **deps:** bump cssparser from 0.36.0 to 0.37.0 ([#592](https://github.com/mdn/rari/issues/592)) ([c809971](https://github.com/mdn/rari/commit/c809971d3925aebad536716ff1bc4147ca6d5c5a))
* **deps:** bump picomatch from 4.0.2 to 4.0.4 in /rari-npm ([#600](https://github.com/mdn/rari/issues/600)) ([0e5f641](https://github.com/mdn/rari/commit/0e5f641e3b239c0a8771b86e069d41799b94f01a))
* **deps:** bump rand from 0.9.2 to 0.10.0 ([#593](https://github.com/mdn/rari/issues/593)) ([17b1d05](https://github.com/mdn/rari/commit/17b1d05ef8ffb089abfd3c70382e6d130560773b))
* **deps:** bump rustls-webpki from 0.103.3 to 0.103.10 ([#588](https://github.com/mdn/rari/issues/588)) ([105140b](https://github.com/mdn/rari/commit/105140b7e4651d7ab616e45fe2485d7b5bdff295))
* **deps:** bump tar from 0.4.44 to 0.4.45 ([#586](https://github.com/mdn/rari/issues/586)) ([439f5d2](https://github.com/mdn/rari/commit/439f5d2bd17e53cdeae5876e695d5d7cc4624c8f))
* **deps:** bump the npm-prod group in /rari-npm with 2 updates ([#591](https://github.com/mdn/rari/issues/591)) ([9d6658a](https://github.com/mdn/rari/commit/9d6658aa7311fdb8dd7c807c76341ad2456f8ed1))
* **deps:** bump tower from 0.5.2 to 0.5.3 ([#594](https://github.com/mdn/rari/issues/594)) ([1889f4f](https://github.com/mdn/rari/commit/1889f4f5e34227eaac3f0f6ceb1f98af0009375c))

## [0.2.15](https://github.com/mdn/rari/compare/v0.2.14...v0.2.15) (2026-03-20)


### Bug Fixes

* **doc:** skip serializing some frontmatter in translated content ([#585](https://github.com/mdn/rari/issues/585)) ([bd6bb21](https://github.com/mdn/rari/commit/bd6bb211e97026fcc59ecb8fffddf43b19c44d45))


### Miscellaneous

* **deps:** bump anyhow from 1.0.98 to 1.0.102 ([#569](https://github.com/mdn/rari/issues/569)) ([c0476de](https://github.com/mdn/rari/commit/c0476de45c60d47a011c14fa448bfb0644d3c870))
* **deps:** bump csv from 1.3.1 to 1.4.0 ([#570](https://github.com/mdn/rari/issues/570)) ([1c46a12](https://github.com/mdn/rari/commit/1c46a12fd85b9d082867a1418d0e42374c0ee132))
* **deps:** bump https-proxy-agent from 7.0.6 to 8.0.0 in /rari-npm ([#568](https://github.com/mdn/rari/issues/568)) ([76fe8fe](https://github.com/mdn/rari/commit/76fe8fe0f894d917042b6c4d1be995f6db573728))
* **deps:** bump proc-macro2 from 1.0.105 to 1.0.106 ([#571](https://github.com/mdn/rari/issues/571)) ([6f9f346](https://github.com/mdn/rari/commit/6f9f34680cba8de2b62ce12c9db245a76ad54093))
* **deps:** bump serial_test from 3.3.1 to 3.4.0 ([#572](https://github.com/mdn/rari/issues/572)) ([ab72979](https://github.com/mdn/rari/commit/ab729797fed058a78561a38240b58fee371877dd))
* **deps:** bump tower-lsp-server from 0.22.0 to 0.23.0 ([#482](https://github.com/mdn/rari/issues/482)) ([f3cb9ce](https://github.com/mdn/rari/commit/f3cb9ceff5bd6d150a0abd39194b9e43a266bc64))
* remove TODO.md ([#581](https://github.com/mdn/rari/issues/581)) ([f02890c](https://github.com/mdn/rari/commit/f02890cc0379710477252a9bf272b00259e02c59))

## [0.2.14](https://github.com/mdn/rari/compare/v0.2.13...v0.2.14) (2026-03-12)


### Features

* **baseline:** show banner when all bcd keys share a feature ([#554](https://github.com/mdn/rari/issues/554)) ([87a3172](https://github.com/mdn/rari/commit/87a3172b7776e404ba2e08db3de6fa54987f4e77))
* **doc:** add titleHTML to support backticks for code ([#552](https://github.com/mdn/rari/issues/552)) ([3aa785f](https://github.com/mdn/rari/commit/3aa785f0887dd17c51cb4196e4eea81c9c19d99f))


### Miscellaneous

* **deps:** bump chrono from 0.4.42 to 0.4.44 ([#558](https://github.com/mdn/rari/issues/558)) ([27b018a](https://github.com/mdn/rari/commit/27b018a404e664d28e0171857dc8cb71e19cfb8d))
* **deps:** bump quinn-proto from 0.11.12 to 0.11.14 ([#562](https://github.com/mdn/rari/issues/562)) ([6b2eda0](https://github.com/mdn/rari/commit/6b2eda07bbf0767f2c16b2852c7ac7a9aeb4e65f))
* **deps:** bump regex from 1.12.2 to 1.12.3 ([#557](https://github.com/mdn/rari/issues/557)) ([4831863](https://github.com/mdn/rari/commit/48318632c8b8bc7c3cece3fdf7be7745f81b6db1))
* **deps:** bump tar from 7.5.10 to 7.5.11 in /rari-npm ([#563](https://github.com/mdn/rari/issues/563)) ([fe3c845](https://github.com/mdn/rari/commit/fe3c84570e005979d4871f4d7d25cd1adfaf6024))
* **deps:** bump tar from 7.5.9 to 7.5.10 in /rari-npm ([#553](https://github.com/mdn/rari/issues/553)) ([ea280c6](https://github.com/mdn/rari/commit/ea280c6566c82e536efad898997e247148d95749))
* **deps:** bump tokio from 1.49.0 to 1.50.0 ([#559](https://github.com/mdn/rari/issues/559)) ([a05d552](https://github.com/mdn/rari/commit/a05d552917eca3efe72d5deb2ad1936ffb2c1bdc))

## [0.2.13](https://github.com/mdn/rari/compare/v0.2.12...v0.2.13) (2026-03-04)


### Bug Fixes

* **css-syntax,doc,tools:** update CSS slugs ([#518](https://github.com/mdn/rari/issues/518)) ([a8adacf](https://github.com/mdn/rari/commit/a8adacfefaa9f4a0b75f1128318def9c99d84b04))
* **issues:** stabilize `build --issues` output ([#516](https://github.com/mdn/rari/issues/516)) ([3b1e2be](https://github.com/mdn/rari/commit/3b1e2be489d5d56ea3d0dbd14ac458bdfac5b38b))


### Miscellaneous

* **deps:** bump bytes from 1.10.1 to 1.11.1 ([#517](https://github.com/mdn/rari/issues/517)) ([48c8f14](https://github.com/mdn/rari/commit/48c8f14f6b949de951baf3076c229170e12f8cdd))
* **deps:** bump clap from 4.5.54 to 4.5.60 ([#542](https://github.com/mdn/rari/issues/542)) ([618c910](https://github.com/mdn/rari/commit/618c9104f7e908ddd18ebbbc532978a574b6ce55))
* **deps:** bump fake from 4.3.0 to 4.4.0 ([#524](https://github.com/mdn/rari/issues/524)) ([d699f12](https://github.com/mdn/rari/commit/d699f1250ef9824a9d52db653c3916f0130a4f44))
* **deps:** bump flate2 from 1.1.2 to 1.1.9 ([#550](https://github.com/mdn/rari/issues/550)) ([2022daa](https://github.com/mdn/rari/commit/2022daa0d1b44778731a2ccf5e2e948913fe23c7))
* **deps:** bump inventory from 0.3.21 to 0.3.22 ([#548](https://github.com/mdn/rari/issues/548)) ([fadc0b0](https://github.com/mdn/rari/commit/fadc0b0f0dd2a43279157c2ff980bfcb31011556))
* **deps:** bump lsp-textdocument from 0.4.2 to 0.5.0 ([#526](https://github.com/mdn/rari/issues/526)) ([a0531bd](https://github.com/mdn/rari/commit/a0531bd59b0c696bbae89dfbfbf7cdef1ee5d47e))
* **deps:** bump pretty_yaml + yaml_parser ([#535](https://github.com/mdn/rari/issues/535)) ([8e74c51](https://github.com/mdn/rari/commit/8e74c512a527329a679f01aaff6fab69ab042171))
* **deps:** bump proxy-from-env from 1.1.0 to 2.0.0 in /rari-npm ([#532](https://github.com/mdn/rari/issues/532)) ([2f06b53](https://github.com/mdn/rari/commit/2f06b5342fa49cb4350c58cccd280838cfa811cf))
* **deps:** bump quote from 1.0.42 to 1.0.44 ([#525](https://github.com/mdn/rari/issues/525)) ([416965b](https://github.com/mdn/rari/commit/416965b69d2f25f7a1909860d61c185c05325736))
* **deps:** bump reqwest from 0.12.20 to 0.12.28 ([#543](https://github.com/mdn/rari/issues/543)) ([36c816c](https://github.com/mdn/rari/commit/36c816ccd401da3ab4c3f09034c3dcd767da552d))
* **deps:** bump strum from 0.27.2 to 0.28.0 ([#549](https://github.com/mdn/rari/issues/549)) ([c3aa42e](https://github.com/mdn/rari/commit/c3aa42ead35efa6c29dd4719417b1702528772a3))
* **deps:** bump syn from 2.0.114 to 2.0.117 ([#541](https://github.com/mdn/rari/issues/541)) ([7bc471b](https://github.com/mdn/rari/commit/7bc471bb2e6d383b59a98bc60c4f9ad7ba9d072e))
* **deps:** bump tar from 7.5.7 to 7.5.8 in /rari-npm ([#537](https://github.com/mdn/rari/issues/537)) ([87f2f25](https://github.com/mdn/rari/commit/87f2f251d4ffb1c6d480c4edafcb558ca29f84aa))
* **deps:** bump tar from 7.5.8 to 7.5.9 in /rari-npm in the npm-prod group ([#539](https://github.com/mdn/rari/issues/539)) ([68f238d](https://github.com/mdn/rari/commit/68f238d51396f73e7020198fa719ab869d87d31a))
* **deps:** bump time from 0.3.41 to 0.3.47 ([#522](https://github.com/mdn/rari/issues/522)) ([b087199](https://github.com/mdn/rari/commit/b087199342bd85b5f1c6546ab0301f7e8ea9f7ca))
* **deps:** bump unescaper from 0.1.6 to 0.1.8 ([#523](https://github.com/mdn/rari/issues/523)) ([7368347](https://github.com/mdn/rari/commit/7368347f4e28b0c0ed5a2ce741fbcfce17b99704))
* **page-types:** add webdriver-event ([#551](https://github.com/mdn/rari/issues/551)) ([cf8fe8a](https://github.com/mdn/rari/commit/cf8fe8a4da45f64091ec980d8e596f8350881147))

## [0.2.12](https://github.com/mdn/rari/compare/v0.2.11...v0.2.12) (2026-02-03)


### Bug Fixes

* **cssinfo:** update CSS guides urls ([#508](https://github.com/mdn/rari/issues/508)) ([40f7beb](https://github.com/mdn/rari/commit/40f7bebf59aa6d3c1a3c1df67ad81a728b518036))
* **doc:** ignore `templ-broken-link` issues for unavailable content ([#505](https://github.com/mdn/rari/issues/505)) ([32943d5](https://github.com/mdn/rari/commit/32943d5675c11fbc748e539abcade0ef6e7c792a))
* **doc:** rewrite content-only images ([#506](https://github.com/mdn/rari/issues/506)) ([a458583](https://github.com/mdn/rari/commit/a45858395842b3e36128bc8368625ed831925df1))
* **svginfo:** update SVG Element url ([#490](https://github.com/mdn/rari/issues/490)) ([0b960d7](https://github.com/mdn/rari/commit/0b960d76553aca5b00a952879b357b7b26210d38))


### Miscellaneous

* **deps:** bump memoize from 0.5.1 to 0.6.0 ([#513](https://github.com/mdn/rari/issues/513)) ([a9e6622](https://github.com/mdn/rari/commit/a9e6622ea717155ac8222a9542c27a095077f846))
* **deps:** bump quick-xml from 0.37.5 to 0.39.0 ([#511](https://github.com/mdn/rari/issues/511)) ([0bf473d](https://github.com/mdn/rari/commit/0bf473d9f1fe3c55e2206c4a600bcc81c169b54b))
* **deps:** bump serial_test from 3.2.0 to 3.3.1 ([#510](https://github.com/mdn/rari/issues/510)) ([8473c8d](https://github.com/mdn/rari/commit/8473c8d918c2310cddee32598c13def12037c010))
* **deps:** bump tar from 7.5.6 to 7.5.7 in /rari-npm ([#504](https://github.com/mdn/rari/issues/504)) ([19b2568](https://github.com/mdn/rari/commit/19b2568c8a0ded30739e79c782027b763ec1d03c))
* **deps:** bump thiserror from 2.0.12 to 2.0.18 ([#512](https://github.com/mdn/rari/issues/512)) ([4d2fad1](https://github.com/mdn/rari/commit/4d2fad1a6f5ca350281e53ab818f54aaa8484b35))

## [0.2.11](https://github.com/mdn/rari/compare/v0.2.10...v0.2.11) (2026-01-26)


### Features

* **cli:** add `--all-available` build option ([#494](https://github.com/mdn/rari/issues/494)) ([b255ac9](https://github.com/mdn/rari/commit/b255ac95c028027dd33b4d578496b618b4097b07))
* **cli:** print issue summary on build ([#488](https://github.com/mdn/rari/issues/488)) ([8eb3ed6](https://github.com/mdn/rari/commit/8eb3ed67d4d3545481b3082c9a5ea8937b14509f))


### Miscellaneous

* **deps:** bump dialoguer from 0.11.0 to 0.12.0 ([#498](https://github.com/mdn/rari/issues/498)) ([0800d7c](https://github.com/mdn/rari/commit/0800d7ca975868cfe5c56414e6b4d9b61ef11bb8))
* **deps:** bump icu_collator from 2.0.0 to 2.1.1 ([#484](https://github.com/mdn/rari/issues/484)) ([aef0d52](https://github.com/mdn/rari/commit/aef0d52ca23d7f77975749917a0d737a170b773c))
* **deps:** bump ignore from 0.4.23 to 0.4.25 ([#486](https://github.com/mdn/rari/issues/486)) ([b4652f7](https://github.com/mdn/rari/commit/b4652f7a2ed7b63d3bfa3b8be3e1a98ea0cdc643))
* **deps:** bump indexmap from 2.12.1 to 2.13.0 ([#485](https://github.com/mdn/rari/issues/485)) ([e64f75e](https://github.com/mdn/rari/commit/e64f75ea1216e3a4769d81b09ca5d93555629739))
* **deps:** bump indoc from 2.0.6 to 2.0.7 ([#478](https://github.com/mdn/rari/issues/478)) ([da0d533](https://github.com/mdn/rari/commit/da0d5339ac4110a70f1f619a08e79a7e6820691c))
* **deps:** bump lodash from 4.17.21 to 4.17.23 in /rari-npm ([#492](https://github.com/mdn/rari/issues/492)) ([c42c2dd](https://github.com/mdn/rari/commit/c42c2ddf77b5348451a6a76c397d68dcd00fe22e))
* **deps:** bump lol_html from 2.4.0 to 2.7.1 ([#497](https://github.com/mdn/rari/issues/497)) ([a2d3ef6](https://github.com/mdn/rari/commit/a2d3ef6fa01fbd4f58531e166696ee4428883017))
* **deps:** bump proc-macro2 from 1.0.103 to 1.0.105 ([#487](https://github.com/mdn/rari/issues/487)) ([5d70f71](https://github.com/mdn/rari/commit/5d70f710b54d6d8c45ac3b7c55bcddf668664f99))
* **deps:** bump schemars from 1.0.4 to 1.2.0 ([#499](https://github.com/mdn/rari/issues/499)) ([15143ac](https://github.com/mdn/rari/commit/15143ac8b5db5d53789370de219ecdb5f0134c3e))
* **deps:** bump serde_json from 1.0.140 to 1.0.149 ([#479](https://github.com/mdn/rari/issues/479)) ([2f642cc](https://github.com/mdn/rari/commit/2f642cc16aada87b0e09eed1f120a643f4721b18))
* **deps:** bump svg_metadata from 0.5.1 to 0.6.0 ([#480](https://github.com/mdn/rari/issues/480)) ([04aa05d](https://github.com/mdn/rari/commit/04aa05d59b82c92c433491adb6c3610420bdf469))
* **deps:** bump syn from 2.0.111 to 2.0.114 ([#481](https://github.com/mdn/rari/issues/481)) ([8a10b6c](https://github.com/mdn/rari/commit/8a10b6c461c32765b3c13ab8c62bf05b5a6a6849))
* **deps:** bump tar from 7.5.2 to 7.5.4 in /rari-npm ([#489](https://github.com/mdn/rari/issues/489)) ([2e0f246](https://github.com/mdn/rari/commit/2e0f246334710a0c236df8094ab93a484f0791a1))
* **deps:** bump tar from 7.5.4 to 7.5.6 in /rari-npm in the npm-prod group ([#496](https://github.com/mdn/rari/issues/496)) ([77212d3](https://github.com/mdn/rari/commit/77212d344fc1e3ec64ea61863c9d79f7a9178802))
* **deps:** bump tar in /rari-npm in the npm-prod group ([77212d3](https://github.com/mdn/rari/commit/77212d344fc1e3ec64ea61863c9d79f7a9178802))
* **deps:** bump tower-http from 0.6.7 to 0.6.8 ([#500](https://github.com/mdn/rari/issues/500)) ([0b59a04](https://github.com/mdn/rari/commit/0b59a04f5a7270481044e107b80bf60d92228478))
* **github:** remove obsolete `settings.yml` ([#491](https://github.com/mdn/rari/issues/491)) ([0681813](https://github.com/mdn/rari/commit/068181335b12fb9faea4f7f0cf1aaf53d1e4d803))

## [0.2.10](https://github.com/mdn/rari/compare/v0.2.9...v0.2.10) (2026-01-19)


### Features

* **baseline:** add feature id to data in doc ([#473](https://github.com/mdn/rari/issues/473)) ([d491457](https://github.com/mdn/rari/commit/d491457c9e9fe48b182f2cf93c162ac73a40ab56))
* **fix-flaws:** support other content ([#474](https://github.com/mdn/rari/issues/474)) ([4cd0903](https://github.com/mdn/rari/commit/4cd090373a96dbfbc29ba42c7a7d994e66ad0253))


### Bug Fixes

* **doc:** follow redirects when copying meta ([#449](https://github.com/mdn/rari/issues/449)) ([8c025d0](https://github.com/mdn/rari/commit/8c025d0994f87dc2cfb4f811657ab1d32aa367dd))
* **doc:** handle ignored errors without span (e.g. missing optional roots) ([#455](https://github.com/mdn/rari/issues/455)) ([3684232](https://github.com/mdn/rari/commit/3684232a8e78624e9e298f8589ea18cc0dc58df8))
* **doc:** map "No such file or directory" error in read_doc()` ([#451](https://github.com/mdn/rari/issues/451)) ([c548e5c](https://github.com/mdn/rari/commit/c548e5ca0f746ff81ddd63374b9601e6c7a271d6))


### Miscellaneous

* **cli:** warn in GitHub Actions without GITHUB_TOKEN ([#448](https://github.com/mdn/rari/issues/448)) ([38b4a5c](https://github.com/mdn/rari/commit/38b4a5cfee09ffca1cf5ce662bfd6f455931121a))
* **csssyntax:** refine errors ([#450](https://github.com/mdn/rari/issues/450)) ([44fb8ac](https://github.com/mdn/rari/commit/44fb8ac5df4f80453527d22e9065fabdaff7a41c))
* **deps:** bump axum from 0.8.4 to 0.8.8 ([#461](https://github.com/mdn/rari/issues/461)) ([2466496](https://github.com/mdn/rari/commit/2466496c7be1d9003f46b6f75037343d0a616968))
* **deps:** bump chrono from 0.4.41 to 0.4.42 ([#467](https://github.com/mdn/rari/issues/467)) ([161305f](https://github.com/mdn/rari/commit/161305f2f42ad8be92d5c5bb9e616130b8e01a37))
* **deps:** bump clap from 4.5.40 to 4.5.53 ([#463](https://github.com/mdn/rari/issues/463)) ([3d169f5](https://github.com/mdn/rari/commit/3d169f5ec42afb6e520695a5cfd51a32d3886995))
* **deps:** bump clap-verbosity-flag from 3.0.3 to 3.0.4 ([#468](https://github.com/mdn/rari/issues/468)) ([d75501f](https://github.com/mdn/rari/commit/d75501fd9d12640b907783cb337223c436af486e))
* **deps:** bump darling from 0.20.11 to 0.23.0 ([#466](https://github.com/mdn/rari/issues/466)) ([554630f](https://github.com/mdn/rari/commit/554630f9c16f5b000b66178acdd9f67006e78148))
* **deps:** bump rand from 0.9.1 to 0.9.2 ([#469](https://github.com/mdn/rari/issues/469)) ([67156ae](https://github.com/mdn/rari/commit/67156ae83d3398092decac04b449750ac7c37921))
* **deps:** bump regex from 1.11.1 to 1.12.2 ([#459](https://github.com/mdn/rari/issues/459)) ([ea78100](https://github.com/mdn/rari/commit/ea78100c03f4eb49aeb287dc91ddf0e580e794f7))
* **deps:** bump regress from 0.10.3 to 0.10.5 ([#460](https://github.com/mdn/rari/issues/460)) ([eca660f](https://github.com/mdn/rari/commit/eca660fcbbbc067d10f17552c5652da36b16183d))
* **deps:** bump semver from 1.0.26 to 1.0.27 ([#462](https://github.com/mdn/rari/issues/462)) ([b62846b](https://github.com/mdn/rari/commit/b62846b8b8c1cf98a19bb22d0efd37aed6510257))
* **deps:** bump tokio from 1.45.1 to 1.49.0 ([#470](https://github.com/mdn/rari/issues/470)) ([f9066f5](https://github.com/mdn/rari/commit/f9066f570320a324db07a4fbf9f1ee40eeb08686))
* **deps:** consume web-features npm package ([#454](https://github.com/mdn/rari/issues/454)) ([3ea875c](https://github.com/mdn/rari/commit/3ea875ca5f84195b83f1f318dc37d2df81be53c3))
* **doc:** ignore shared assets when handling images ([#456](https://github.com/mdn/rari/issues/456)) ([568a9a7](https://github.com/mdn/rari/commit/568a9a7ff2f4f124941311f671c57166cd6e2db5))
* **github:** use GH_TOKEN if it exists ([#457](https://github.com/mdn/rari/issues/457)) ([1889ac5](https://github.com/mdn/rari/commit/1889ac57154086fdba784cb204e69ebea1050a79))

## [0.2.9](https://github.com/mdn/rari/compare/v0.2.8...v0.2.9) (2025-12-19)


### Bug Fixes

* **cssxref:** Correct `fit-content()` slug and `calc()` example anchor ([#431](https://github.com/mdn/rari/issues/431)) ([174328b](https://github.com/mdn/rari/commit/174328bf63ba5b92cfb8be939b49db4a5414a6e3))


### Miscellaneous

* **css_ref:** remove mdn-data dependency ([#434](https://github.com/mdn/rari/issues/434)) ([3ed32ac](https://github.com/mdn/rari/commit/3ed32ac66216f75eac643fbd1f08bc307337cade))
* **csssyntax:** update "Values_and_units" urls ([#433](https://github.com/mdn/rari/issues/433)) ([6a5d47c](https://github.com/mdn/rari/commit/6a5d47c12facc85aa315492570ff07bf7aa4a3b5))
* **deps:** bump const_format from 0.2.34 to 0.2.35 ([#425](https://github.com/mdn/rari/issues/425)) ([c00aca7](https://github.com/mdn/rari/commit/c00aca7c4fec2696a54c5c8f6639719e2fc945cb))
* **deps:** bump cssparser from 0.34.0 to 0.36.0 ([#443](https://github.com/mdn/rari/issues/443)) ([10191ea](https://github.com/mdn/rari/commit/10191eab7edce7970c3f6d32785df3935528479e))
* **deps:** bump inventory from 0.3.20 to 0.3.21 ([#447](https://github.com/mdn/rari/issues/447)) ([d461558](https://github.com/mdn/rari/commit/d461558b1226194ab92e693016ff1bce74a7d787))
* **deps:** bump prettydiff from 0.8.1 to 0.9.0 ([#446](https://github.com/mdn/rari/issues/446)) ([df38812](https://github.com/mdn/rari/commit/df38812b95c96857cbdc1dd1eeb5f2339af6f52b))
* **deps:** bump strum from 0.27.1 to 0.27.2 ([#445](https://github.com/mdn/rari/issues/445)) ([e35aab7](https://github.com/mdn/rari/commit/e35aab7c9a8963dd60d197551fd5ef9d2c4a9079))
* **deps:** bump tree-sitter-mdn from 0.1.1 to 0.1.5 ([#444](https://github.com/mdn/rari/issues/444)) ([5df41bf](https://github.com/mdn/rari/commit/5df41bf10ee550b05240180456234ff916814270))
* **diff-test:** print change stats ([#439](https://github.com/mdn/rari/issues/439)) ([41eb00e](https://github.com/mdn/rari/commit/41eb00e89c65567153a5f7375b0af42b0ba96124))

## [0.2.8](https://github.com/mdn/rari/compare/v0.2.7...v0.2.8) (2025-12-09)


### Miscellaneous

* **deps:** bump proc-macro2 from 1.0.95 to 1.0.103 ([#424](https://github.com/mdn/rari/issues/424)) ([acaa01f](https://github.com/mdn/rari/commit/acaa01fd90ce8572fade794c77dc9fd903f6efef))
* **deps:** bump scraper from 0.23.1 to 0.25.0 ([#426](https://github.com/mdn/rari/issues/426)) ([77b0aa1](https://github.com/mdn/rari/commit/77b0aa145cd182052d041c725e5a4fafb4d5056b))
* **deps:** bump syn from 2.0.103 to 2.0.111 ([#422](https://github.com/mdn/rari/issues/422)) ([436f4c0](https://github.com/mdn/rari/commit/436f4c003bc1aaac36322b36e52458f7ab5ef9d1))
* **issues:** refine explanations ([#418](https://github.com/mdn/rari/issues/418)) ([3e9886c](https://github.com/mdn/rari/commit/3e9886ce51640e44ed5f499cb84eca445cfe01a7))

## [0.2.7](https://github.com/mdn/rari/compare/v0.2.6...v0.2.7) (2025-12-04)


### Features

* **fix-flaws:** fix slugs in macro parameters ([#413](https://github.com/mdn/rari/issues/413)) ([a21dd87](https://github.com/mdn/rari/commit/a21dd875771e5873cf5c4fe0b4bc42362437dbb1))


### Miscellaneous

* **deps:** bump js-yaml from 4.1.0 to 4.1.1 in /rari-npm ([#409](https://github.com/mdn/rari/issues/409)) ([c21a01c](https://github.com/mdn/rari/commit/c21a01c1466778ad8a1b9a26664afa0da6fbf646))
* **doc:** remove EmbedInteractiveExample macro ([#411](https://github.com/mdn/rari/issues/411)) ([fd707ee](https://github.com/mdn/rari/commit/fd707ee460428bbe745e53aabe29d710cd9d6f80))

## [0.2.6](https://github.com/mdn/rari/compare/v0.2.5...v0.2.6) (2025-12-03)


### Bug Fixes

* **fix-flaws:** handle UTF-8 characters and HTML entities ([#395](https://github.com/mdn/rari/issues/395)) ([63e2439](https://github.com/mdn/rari/commit/63e2439440222bcc10e5d00cd88cdca0284d7479))


### Miscellaneous

* **deps:** bump the npm-prod group in /rari-npm with 3 updates ([#389](https://github.com/mdn/rari/issues/389)) ([1e5f609](https://github.com/mdn/rari/commit/1e5f609e89972084e0fa4638902430bae0508a8e))

## [0.2.5](https://github.com/mdn/rari/compare/v0.2.4...v0.2.5) (2025-12-02)


### Miscellaneous

* **deps:** bump percent-encoding from 2.3.1 to 2.3.2 ([#404](https://github.com/mdn/rari/issues/404)) ([86610ce](https://github.com/mdn/rari/commit/86610ce622ed60f05ed2aadab5bfb28efb766401))
* **deps:** bump quote from 1.0.40 to 1.0.42 ([#402](https://github.com/mdn/rari/issues/402)) ([0fc0d30](https://github.com/mdn/rari/commit/0fc0d30868eb4a5a80c56a91662219b090a9093b))
* **deps:** bump rayon from 1.10.0 to 1.11.0 ([#403](https://github.com/mdn/rari/issues/403)) ([f1b26e5](https://github.com/mdn/rari/commit/f1b26e55b7843b56f5590193e1644c951548c413))
* **deps:** bump tower-http from 0.6.6 to 0.6.7 ([#406](https://github.com/mdn/rari/issues/406)) ([9304c98](https://github.com/mdn/rari/commit/9304c98844f7fa6350dbb03e03242265e3121031))

## [0.2.4](https://github.com/mdn/rari/compare/v0.2.3...v0.2.4) (2025-11-28)


### Bug Fixes

* **doc:** add tracing context to parallel read ([#399](https://github.com/mdn/rari/issues/399)) ([c9c4687](https://github.com/mdn/rari/commit/c9c46871bebea181cbfd0f9d901f0211e1f08d32))


### Miscellaneous

* **types:** remove legacy_live_samples_base_url from settings ([#400](https://github.com/mdn/rari/issues/400)) ([d93013f](https://github.com/mdn/rari/commit/d93013f65a9c2f58e97147516099a789a1e77abe))

## [0.2.3](https://github.com/mdn/rari/compare/v0.2.2...v0.2.3) (2025-11-27)


### Bug Fixes

* **sidebar:** skip missing pages ([#397](https://github.com/mdn/rari/issues/397)) ([acddbfc](https://github.com/mdn/rari/commit/acddbfc0250278293d016f1df315d94e4224b6c4))

## [0.2.2](https://github.com/mdn/rari/compare/v0.2.1...v0.2.2) (2025-11-20)


### Features

* **cli:** add --force-updates option ([#381](https://github.com/mdn/rari/issues/381)) ([4bbcf79](https://github.com/mdn/rari/commit/4bbcf79e06d2ef5def4dc55fe51c37c45d12bd95))
* **cssxref:** migrate to new CSS url structure ([#382](https://github.com/mdn/rari/issues/382)) ([0ec5233](https://github.com/mdn/rari/commit/0ec52334a58ad78695bcea31cfa5574703c7b00b))


### Bug Fixes

* **css-syntax:** use extended spec links if available ([#375](https://github.com/mdn/rari/issues/375)) ([df5f813](https://github.com/mdn/rari/commit/df5f8135f795160c8229e8f13fdb3cf0d91d59fd))
* **cssinfo:** follow the css reorg ([#385](https://github.com/mdn/rari/issues/385)) ([4b3f190](https://github.com/mdn/rari/commit/4b3f19057b6edf7d7ff51b6c71cd8441ed960e5d))
* **doc:** add tracing context to `build_doc()` ([#371](https://github.com/mdn/rari/issues/371)) ([ce04c82](https://github.com/mdn/rari/commit/ce04c823c8a2c56f3c35eda050fe79d349224cd5))
* **fix-flaws:** apply suggestions in order ([#378](https://github.com/mdn/rari/issues/378)) ([6ac3c03](https://github.com/mdn/rari/commit/6ac3c035df42777cb7478409a4742e29e5c2567a))
* **tools:** skip missing redirect files ([#379](https://github.com/mdn/rari/issues/379)) ([744c998](https://github.com/mdn/rari/commit/744c99826f114cc34daf59d9d85516efc9015bb0))

## [0.2.1](https://github.com/mdn/rari/compare/v0.2.0...v0.2.1) (2025-11-06)


### Bug Fixes

* **css-syntax:** distinguish formal syntax scopes ([#359](https://github.com/mdn/rari/issues/359)) ([7a96e37](https://github.com/mdn/rari/commit/7a96e37c8b7209df65e14fc55b931ad551a040e5))
* **tools/redirects:** remove entries where target page exists ([#352](https://github.com/mdn/rari/issues/352)) ([29efb99](https://github.com/mdn/rari/commit/29efb996fd19ba7e686d3028a45a358567a749f8))


### Miscellaneous

* **deps:** bump rust from 1.86 to 1.90 ([#360](https://github.com/mdn/rari/issues/360)) ([fd36371](https://github.com/mdn/rari/commit/fd363711f2b00d16efe18cf50f1a1c81b8665e2e))
* **rustfmt:** disable unstable features ([#363](https://github.com/mdn/rari/issues/363)) ([247311f](https://github.com/mdn/rari/commit/247311fcf4ce5b6a3a8537b4652f97a2b0aec86c))

## [0.2.0](https://github.com/mdn/rari/compare/v0.1.54...v0.2.0) (2025-10-31)


### ⚠ BREAKING CHANGES

* **notecard:** remove the support of the legacy note card format ([#350](https://github.com/mdn/rari/issues/350))

### Miscellaneous

* **css-syntax:** update to webref 8 ([#357](https://github.com/mdn/rari/issues/357)) ([31bfae8](https://github.com/mdn/rari/commit/31bfae867944c800ddff637cc8ec7a6d8456a0ba))
* **notecard:** remove the support of the legacy note card format ([#350](https://github.com/mdn/rari/issues/350)) ([482a324](https://github.com/mdn/rari/commit/482a32423fe904a02e0626018a6e72b5c91f8ff6))
* **npm:** migrate to Trusted Publishing ([#356](https://github.com/mdn/rari/issues/356)) ([c776eff](https://github.com/mdn/rari/commit/c776efff67117ecc42af88d81608ad8ae1920dfb))

## [0.1.54](https://github.com/mdn/rari/compare/v0.1.53...v0.1.54) (2025-10-27)


### Features

* **rari-cli:** print port at server startup ([#319](https://github.com/mdn/rari/issues/319)) ([565a054](https://github.com/mdn/rari/commit/565a054c6fa2ee06c76808029727f7cd70917918))


### Bug Fixes

* **build:** read popularities from data dir ([#337](https://github.com/mdn/rari/issues/337)) ([1c8568b](https://github.com/mdn/rari/commit/1c8568b78c5d606f545f996a064ecccd20eefe27))
* **md:** remove the leading space of the first paragraph in note card ([25036cb](https://github.com/mdn/rari/commit/25036cbfdb4e36bd9c8d7c01005bcd683f32927a))
* **notecard:** remove leading space of first paragraph in Chinese ([#323](https://github.com/mdn/rari/issues/323)) ([25036cb](https://github.com/mdn/rari/commit/25036cbfdb4e36bd9c8d7c01005bcd683f32927a))
* **sync-translated-content:** move adjacent assets correctly ([#335](https://github.com/mdn/rari/issues/335)) ([bad50ab](https://github.com/mdn/rari/commit/bad50ab6e5a7f0760f64c60dbcc4a4ed88a1bd51))


### Miscellaneous

* **css-syntax:** update ill cased links ([#331](https://github.com/mdn/rari/issues/331)) ([2b8bd2b](https://github.com/mdn/rari/commit/2b8bd2bce2c6361f387024231185ab6c9c7d9443))
* migrate GitHub team references ([#351](https://github.com/mdn/rari/issues/351)) ([da911df](https://github.com/mdn/rari/commit/da911dfb0ffbb6dd3a52b23f3dd542aa09aaf573))

## [0.1.53](https://github.com/mdn/rari/compare/v0.1.52...v0.1.53) (2025-10-15)


### Features

* **css-syntax:** migrate to @webref/css 7 ([#317](https://github.com/mdn/rari/issues/317)) ([b011b7d](https://github.com/mdn/rari/commit/b011b7dadd18251f05047c31a312edbc3bf88a8d))


### Bug Fixes

* **CODEOWNERS:** add Engineering for dependencies ([#328](https://github.com/mdn/rari/issues/328)) ([a5b5e04](https://github.com/mdn/rari/commit/a5b5e0460a37225e74a2408213eeed6496fa4aba))


### Miscellaneous

* **tools:** remove terminal colorization ([#333](https://github.com/mdn/rari/issues/333)) ([1a800dd](https://github.com/mdn/rari/commit/1a800dd96fd38064d23f7cc03d619f1e37b07999))
* update authors ([#26](https://github.com/mdn/rari/issues/26)) ([58279fc](https://github.com/mdn/rari/commit/58279fc9966b001541cddbb69a9fb46fc86a6507))

## [0.1.52](https://github.com/mdn/rari/compare/v0.1.51...v0.1.52) (2025-10-13)


### Bug Fixes

* **csssyntax:** update renamed CSS slug ([#325](https://github.com/mdn/rari/issues/325)) ([13ae24c](https://github.com/mdn/rari/commit/13ae24cdc345329377bfc9695f07de770d3851fa))
* **sync-translated-content:** handle renames to sync case changes from content ([#327](https://github.com/mdn/rari/issues/327)) ([f64385d](https://github.com/mdn/rari/commit/f64385dee9a90a26290ec2dea6f483d363dd92b4))


### Miscellaneous

* add rustfmt and clippy to linter action toolchain ([#321](https://github.com/mdn/rari/issues/321)) ([3e70d19](https://github.com/mdn/rari/commit/3e70d198d431a7c5c4fd4499c5ff2dd30ad0773c))

## [0.1.51](https://github.com/mdn/rari/compare/v0.1.50...v0.1.51) (2025-09-18)


### Miscellaneous

* **web-features:** update schema to match v3 upstream ([#312](https://github.com/mdn/rari/issues/312)) ([9cc6510](https://github.com/mdn/rari/commit/9cc65104edbd844e714fd96b1d3a5f471e0322e8))

## [0.1.50](https://github.com/mdn/rari/compare/v0.1.49...v0.1.50) (2025-09-17)


### Bug Fixes

* **npm:** generate types matching serialized objects ([#314](https://github.com/mdn/rari/issues/314)) ([df570cc](https://github.com/mdn/rari/commit/df570cc1501af1920530a7ef7f6e2190e8f6dd0a))

## [0.1.49](https://github.com/mdn/rari/compare/v0.1.48...v0.1.49) (2025-09-09)


### Bug Fixes

* **contributors:** add short_title to spotlight pages ([#297](https://github.com/mdn/rari/issues/297)) ([264c670](https://github.com/mdn/rari/commit/264c67012e1694cb2e10fae4a5309d16c7b24d02))
* **rari-npm:** handle exit with signal ([#308](https://github.com/mdn/rari/issues/308)) ([e452c96](https://github.com/mdn/rari/commit/e452c9655587da6737e5d8f88d3b995b8c2f754c))
* **sidebar:** guides links were wrapped in code element ([#293](https://github.com/mdn/rari/issues/293)) ([6935c7b](https://github.com/mdn/rari/commit/6935c7b766dfd50fedaf07d78312fc9db9ef26b6))
* **webref_css:** add @webref/css version requirement ([30bd2cc](https://github.com/mdn/rari/commit/30bd2cc8dc4b34dcc1b49866356ff5e090cb1e86))
* **webref_css:** pin @webref/css to v6 ([#305](https://github.com/mdn/rari/issues/305)) ([30bd2cc](https://github.com/mdn/rari/commit/30bd2cc8dc4b34dcc1b49866356ff5e090cb1e86))


### Miscellaneous

* **api:** apply locale passed to RariApi::link + make optional ([#287](https://github.com/mdn/rari/issues/287)) ([6c24ea1](https://github.com/mdn/rari/commit/6c24ea12cec78447b3704e3f7612ab9b9269b128))
* **deps:** bump slab from 0.4.10 to 0.4.11 ([#295](https://github.com/mdn/rari/issues/295)) ([eba3173](https://github.com/mdn/rari/commit/eba31735854093ebed17d2e79d0f45f2142a68c9))
* **deps:** bump tracing-subscriber from 0.3.19 to 0.3.20 ([#309](https://github.com/mdn/rari/issues/309)) ([952b3ae](https://github.com/mdn/rari/commit/952b3ae709ab539fb95d90048182d4792ab60c97))
* **github:** add CODEOWNERS ([#299](https://github.com/mdn/rari/issues/299)) ([f80229c](https://github.com/mdn/rari/commit/f80229c84e5f434427c11f7a58cd86a837ab07b0))
* **rari-deps:** handle GitHub API error ([#301](https://github.com/mdn/rari/issues/301)) ([0fb32df](https://github.com/mdn/rari/commit/0fb32df0ea2f72ce3807ce702214cedfffcde9ba))

## [0.1.48](https://github.com/mdn/rari/compare/v0.1.47...v0.1.48) (2025-08-11)


### Miscellaneous

* **clippy:** update rust toolchain, added elided lifetime specifiers ([#283](https://github.com/mdn/rari/issues/283)) ([6b3dbdd](https://github.com/mdn/rari/commit/6b3dbddceb0e2e98824ac36440342262bcc877c6))

## [0.1.47](https://github.com/mdn/rari/compare/v0.1.46...v0.1.47) (2025-08-07)


### Bug Fixes

* **404:** build for every locale ([#281](https://github.com/mdn/rari/issues/281)) ([2a99d06](https://github.com/mdn/rari/commit/2a99d0650506b106f72e63964fefc05c960da42a))
* **translations:** include current locale when doing build ([#280](https://github.com/mdn/rari/issues/280)) ([4be95c8](https://github.com/mdn/rari/commit/4be95c81af810a835716f9b3729794de885ec479))

## [0.1.46](https://github.com/mdn/rari/compare/v0.1.45...v0.1.46) (2025-07-10)


### Bug Fixes

* **blog:** add breadcrumbs to posts ([#271](https://github.com/mdn/rari/issues/271)) ([20d040c](https://github.com/mdn/rari/commit/20d040c88e777dec3af59a9f00559244efd79832))
* **blog:** filter unpublished posts immediately ([#264](https://github.com/mdn/rari/issues/264)) ([45b5bf5](https://github.com/mdn/rari/commit/45b5bf5b3ca3852ba47184ff313bf38be739552a))
* **blog:** return only single parent/breadcrumb item for index ([01caa83](https://github.com/mdn/rari/commit/01caa83d4f4c4a3b48569b2f322b125d6c04202c))


### Enhancements

* **page:** add other_translations to non-Doc pages ([#272](https://github.com/mdn/rari/issues/272)) ([9ae3a11](https://github.com/mdn/rari/commit/9ae3a11d6e2a1f73ef274bbf5ab0b60f242971d2))
* **pages:** support short-title for generic ([#274](https://github.com/mdn/rari/issues/274)) ([9627c9b](https://github.com/mdn/rari/commit/9627c9b6acb13b4666f7cf2ec4936320ff6100c3))
* **sidebars:** add `<wbr>` to long code elements ([#270](https://github.com/mdn/rari/issues/270)) ([8c5d8fc](https://github.com/mdn/rari/commit/8c5d8fc41876f6538f658a48b99ba7513ebe1d00))
* **spa:** refine {page,short}_title ([#269](https://github.com/mdn/rari/issues/269)) ([5a4b046](https://github.com/mdn/rari/commit/5a4b046297f1d6461dded4ebf1afb578c8eae907))


### Miscellaneous

* **clippy:** fix complaints about format strings ([b70a321](https://github.com/mdn/rari/commit/b70a32149099349cb9d901109671b3d3130c2b28))

## [0.1.45](https://github.com/mdn/rari/compare/v0.1.44...v0.1.45) (2025-06-25)


### Features

* **frontmatter:** support banners ([#260](https://github.com/mdn/rari/issues/260)) ([2a25e22](https://github.com/mdn/rari/commit/2a25e22c69dd23a1abb82169fd60f037da7bf414))
* **json:** update schemars and inline renderer ([#258](https://github.com/mdn/rari/issues/258)) ([0d2539c](https://github.com/mdn/rari/commit/0d2539c4aea9beb876a72c53a2d91b0daa2bbc59))
* **lsp:** support other locales in links ([0381de8](https://github.com/mdn/rari/commit/0381de814e6dfd01129d0ade9a1d61a4c44a64ff))
* **updates:** allow skip updates from env ([#256](https://github.com/mdn/rari/issues/256)) ([c5b03eb](https://github.com/mdn/rari/commit/c5b03eb1277dd49b7c24d757fc8fdd209e847245))


### Miscellaneous

* **deps:** bump brace-expansion from 2.0.1 to 2.0.2 in /rari-npm ([#259](https://github.com/mdn/rari/issues/259)) ([2cfb136](https://github.com/mdn/rari/commit/2cfb13653ca99f4ed489ec0c7a4eae2d8c65afeb))
* **deps:** update major deps ([47b9a5e](https://github.com/mdn/rari/commit/47b9a5e0745014e74855fb005ab60283bdd504f3))

## [0.1.44](https://github.com/mdn/rari/compare/v0.1.43...v0.1.44) (2025-06-20)


### Bug Fixes

* revert "chore(deps): update major deps" ([e69710e](https://github.com/mdn/rari/commit/e69710e3ad6223241d032572664cf73c35dc3aef))

## [0.1.43](https://github.com/mdn/rari/compare/v0.1.42...v0.1.43) (2025-06-19)


### Features

* **spas:** support short_title ([d5c48db](https://github.com/mdn/rari/commit/d5c48db5d8cc9c9ddd55723d97ce0f99598c450d))


### Bug Fixes

* **serve:** avoid fallback for json ([#251](https://github.com/mdn/rari/issues/251)) ([759cefe](https://github.com/mdn/rari/commit/759cefea69f1dbedb0fa7f022cfa34f74d4abd68))
* **serve:** return 404 for UrlError::InvalidUrl ([#249](https://github.com/mdn/rari/issues/249)) ([18f54ee](https://github.com/mdn/rari/commit/18f54eec42f316809148324604e47d942c7cdf10))
* short title for Observatory report page ([#252](https://github.com/mdn/rari/issues/252)) ([b679d74](https://github.com/mdn/rari/commit/b679d74339ab44442e8ad80faa7065da52956db6))
* **sidebar:** avoid empty span ([#253](https://github.com/mdn/rari/issues/253)) ([ba2e792](https://github.com/mdn/rari/commit/ba2e7928cb000f1303f0cb62f3e0ffaeb12032f0))


### Miscellaneous

* **deps:** update major deps ([743c721](https://github.com/mdn/rari/commit/743c7219039100d45ecab9a17a506ff1f07440dd))
* **deps:** update minor deps ([fdac0e0](https://github.com/mdn/rari/commit/fdac0e0a85a992469f4eaf240168c6b3f3e37db2))

## [0.1.42](https://github.com/mdn/rari/compare/v0.1.41...v0.1.42) (2025-06-17)


### Features

* **json:** add fm description to generic and contributor ([#242](https://github.com/mdn/rari/issues/242)) ([b608389](https://github.com/mdn/rari/commit/b60838996ef9b2b39c825997c21be7539d0077e9))
* **json:** add parents to more pages ([#243](https://github.com/mdn/rari/issues/243)) ([5453fe9](https://github.com/mdn/rari/commit/5453fe91b498e2880648618e5597e369e778ff8f))


### Bug Fixes

* **homepage:** fallback for no generic content set ([#245](https://github.com/mdn/rari/issues/245)) ([7766a9c](https://github.com/mdn/rari/commit/7766a9c75bb50db2affd1691b849bdfeb7fd618f))

## [0.1.41](https://github.com/mdn/rari/compare/v0.1.40...v0.1.41) (2025-06-16)


### Features

* **client:** add GitHub token support for API requests ([#239](https://github.com/mdn/rari/issues/239)) ([c44bd1e](https://github.com/mdn/rari/commit/c44bd1eb15209a33d7e8b115fe6fd7b47d46038a))
* **homepage:** use data from generic content ([#238](https://github.com/mdn/rari/issues/238)) ([2e7b94e](https://github.com/mdn/rari/commit/2e7b94e8edaf4b4a7cb77575150da25f262374c6))
* **sidebar:** support args in fm sidebar ([#237](https://github.com/mdn/rari/issues/237)) ([82b80b0](https://github.com/mdn/rari/commit/82b80b07c462d047648c2c36a242caa8163d5ba5))


### Enhancements

* **sidebar:** wrap unlinked summary text in span ([#235](https://github.com/mdn/rari/issues/235)) ([a804805](https://github.com/mdn/rari/commit/a8048052176d499952c6fc7a5948f0fca890f4ec))


### Miscellaneous

* **sidebar:** remove unused toggle class ([#234](https://github.com/mdn/rari/issues/234)) ([6e79039](https://github.com/mdn/rari/commit/6e79039c0ebef43a088eb9d2ff037db6e2d1ac8f))

## [0.1.40](https://github.com/mdn/rari/compare/v0.1.39...v0.1.40) (2025-06-12)


### Features

* **lsp:** add an experimental language server to rari ([#230](https://github.com/mdn/rari/issues/230)) ([219962a](https://github.com/mdn/rari/commit/219962a1137ed1b1e9606c182c3f294481a4730e))


### Bug Fixes

* **css-syntax:** trim trailing line breaks ([#231](https://github.com/mdn/rari/issues/231)) ([553e614](https://github.com/mdn/rari/commit/553e6141f0aa7847c11cd931c5cb3127725c3a46))

## [0.1.39](https://github.com/mdn/rari/compare/v0.1.38...v0.1.39) (2025-06-05)


### Features

* **parser:** move to tree-sitter-mdn ([#219](https://github.com/mdn/rari/issues/219)) ([444c6b4](https://github.com/mdn/rari/commit/444c6b442b028345f8e0009a1c2790235aaf08fe))


### Bug Fixes

* **release-please:** configure changelog sections ([f1c12e1](https://github.com/mdn/rari/commit/f1c12e18960dfcec811826e27e340debb7b17ac6))


### Enhancements

* **rari-doc:** use root short-title in pageTitle ([#220](https://github.com/mdn/rari/issues/220)) ([a98b0d2](https://github.com/mdn/rari/commit/a98b0d2b67c0d1c40d9b19a83fc210dbbeaf8a6d))
* **sidebar:** make natural sort the default ([#225](https://github.com/mdn/rari/issues/225)) ([31154b8](https://github.com/mdn/rari/commit/31154b8b4f0ef38c25b24534974cb1f027f698e5))
* **sidebars:** add guides/tutorials to APIRef ([#224](https://github.com/mdn/rari/issues/224)) ([3bd6e0f](https://github.com/mdn/rari/commit/3bd6e0f9a555a05c75e2898afb21ff8a4b7025f7))


### Miscellaneous

* **page-types:** add `firefox-release-notes-active` page type ([185ea22](https://github.com/mdn/rari/commit/185ea222502a65eaefee2aafc9d8a85fc36a48f8))

## [0.1.38](https://github.com/mdn/rari/compare/v0.1.37...v0.1.38) (2025-05-19)


### Features

* **blog:** add pagination support ([#217](https://github.com/mdn/rari/issues/217)) ([beb4f44](https://github.com/mdn/rari/commit/beb4f4402cef9deacd64b6c960f0e12543300817))
* **serve:** serve blog assets ([e583414](https://github.com/mdn/rari/commit/e58341471cafca30a94f5bc509a6e3ea2fa4bd91))


### Bug Fixes

* **css_info:** fix bad "initial value" link ([71dfa1c](https://github.com/mdn/rari/commit/71dfa1cc57aa56508c7becbe5528fbbab9c956a5))
* **macro:** fix bad "initial value" link ([#214](https://github.com/mdn/rari/issues/214)) ([71dfa1c](https://github.com/mdn/rari/commit/71dfa1cc57aa56508c7becbe5528fbbab9c956a5))
* **rust:** bump workspace version ([aa052e1](https://github.com/mdn/rari/commit/aa052e14ba8ec3001277960dbf5c24329d9a25a8))

## [0.1.37](https://github.com/mdn/rari/compare/v0.1.36...v0.1.37) (2025-05-14)


### Bug Fixes

* **baseline:** fix per key calculation ([#212](https://github.com/mdn/rari/issues/212)) ([c714f43](https://github.com/mdn/rari/commit/c714f43a4eb93aab74a18f87f74c69fa58719c7c))
* **html:** escape titles ([d220c4f](https://github.com/mdn/rari/commit/d220c4fc1c0695145bf418801db5d8e1482b1cbf))
* **macro:** update redirected URLs in the CSSInfo macro ([#211](https://github.com/mdn/rari/issues/211)) ([921e512](https://github.com/mdn/rari/commit/921e5124284a62300d1a82632e08cc3ea078785d))
* **md:** render DD in order ([#207](https://github.com/mdn/rari/issues/207)) ([28d5aae](https://github.com/mdn/rari/commit/28d5aae65fa27a8d68cd7fac0a0bfea315637020))

## [0.1.36](https://github.com/mdn/rari/compare/v0.1.35...v0.1.36) (2025-04-30)


### Features

* **baseline:** display baseline by bcd key ([#200](https://github.com/mdn/rari/issues/200)) ([83a402d](https://github.com/mdn/rari/commit/83a402dc748aaaff7626c64e6310887d2217a190))
* **md:** update to comrak 0.38 ([#204](https://github.com/mdn/rari/issues/204)) ([ed5327b](https://github.com/mdn/rari/commit/ed5327b84b1d900e54c9167bf59ba18c1bfc14f7))
* **sidebars:** allow webgl-extension-method to show up in ApiRef sidebar ([#195](https://github.com/mdn/rari/issues/195)) ([cda09bc](https://github.com/mdn/rari/commit/cda09bcddc264965bc759f998384fed169fba9ca))
* **sidebars:** sort list subpages by short title ([#205](https://github.com/mdn/rari/issues/205)) ([117563a](https://github.com/mdn/rari/commit/117563acc5e741d247196f5b924acef18be65e80))

## [0.1.35](https://github.com/mdn/rari/compare/v0.1.34...v0.1.35) (2025-04-15)


### Features

* **livesamples:** tag live sample code blocks ([#193](https://github.com/mdn/rari/issues/193)) ([4cbe2ae](https://github.com/mdn/rari/commit/4cbe2ae3acd60b50e3b96d4122be0c471cf79f18))


### Bug Fixes

* **typescript:** fix baseline types ([4ae7a0a](https://github.com/mdn/rari/commit/4ae7a0ab4993a623d87a173a5de26b19995d27b3))

## [0.1.34](https://github.com/mdn/rari/compare/v0.1.33...v0.1.34) (2025-04-14)


### Bug Fixes

* **csssyntax:** fix color() ([58b506e](https://github.com/mdn/rari/commit/58b506e7230e76fba6b39ffb7e7d0f46dffa57af))
* **npm:** export types in an esm-compatible way ([#191](https://github.com/mdn/rari/issues/191)) ([8f523d7](https://github.com/mdn/rari/commit/8f523d7ead40582a6e75a48fff707d2ee1259c82))

## [0.1.33](https://github.com/mdn/rari/compare/v0.1.32...v0.1.33) (2025-04-08)


### Features

* **issues:** support ignoring issues ([#184](https://github.com/mdn/rari/issues/184)) ([df7636c](https://github.com/mdn/rari/commit/df7636cac43c1906bbf37e45df2a72ca5b37a898))
* **serve:** serve docs assets ([#185](https://github.com/mdn/rari/issues/185)) ([3c971ad](https://github.com/mdn/rari/commit/3c971adec5c117f2140eecc6eb0f7a3f1018c3e6))


### Bug Fixes

* **csssyntax:** add sources for properties ([68df8aa](https://github.com/mdn/rari/commit/68df8aacefb8f92d89a2b06daec7c7411d5d3469))

## [0.1.32](https://github.com/mdn/rari/compare/v0.1.31...v0.1.32) (2025-04-02)


### Features

* **css-syntax:** add sources ([#181](https://github.com/mdn/rari/issues/181)) ([31c4f5f](https://github.com/mdn/rari/commit/31c4f5f6b38508facadccbed00bae4c1fc6b6f21))
* **json:** add renderer to index.json for fred ([#180](https://github.com/mdn/rari/issues/180)) ([a290438](https://github.com/mdn/rari/commit/a290438627c1022ae5c9f0d2da1720db46efe625))


### Bug Fixes

* **dt:** don't add links if the dt contains a link ([6d81769](https://github.com/mdn/rari/commit/6d817692fe4fb2e8d5eab3edf82c7cc7700c44c5))
* **json:** make generic content template fm optional ([fb89132](https://github.com/mdn/rari/commit/fb89132213c2564ef81751dd086ab753e86a6d3d))
* **templ:** fix webextapi sidebar ([67d40bc](https://github.com/mdn/rari/commit/67d40bcc7c1fb7fdbd641302b57b52fa69016f60))

## [0.1.31](https://github.com/mdn/rari/compare/v0.1.30...v0.1.31) (2025-03-25)


### Features

* **templ:** add css_ref_list ([#177](https://github.com/mdn/rari/issues/177)) ([83f8241](https://github.com/mdn/rari/commit/83f8241bb7ab1a6b6a0d5eaff9f80180cb0b0236))


### Bug Fixes

* **deps:** fix package.json support ([5141e36](https://github.com/mdn/rari/commit/5141e36a95995a2fa438c190238ffdbe58aa4dde))
* **templ:** render glossary marco better in GlossaryDisambiguation ([8de1517](https://github.com/mdn/rari/commit/8de15175064dc66b31fad65942c8d015e43eeb34))
* update paths for SVG/MathML section move ([#156](https://github.com/mdn/rari/issues/156)) ([2a80835](https://github.com/mdn/rari/commit/2a808351fa5a9267bfe5b3bf25530480d4e41130))

## [0.1.30](https://github.com/mdn/rari/compare/v0.1.29...v0.1.30) (2025-03-14)


### Features

* **content:** support fix-flaws command ([#158](https://github.com/mdn/rari/issues/158)) ([8e2ba1c](https://github.com/mdn/rari/commit/8e2ba1c868c6aded2b25088fe6c919ebd55c17b2))


### Bug Fixes

* **issues:** calculate correct positions ([#154](https://github.com/mdn/rari/issues/154)) ([b97a9c2](https://github.com/mdn/rari/commit/b97a9c214452d8f89ca4da7928ad6814add16a9e))
* **templ:** don't report ill cased as broken in templs ([#159](https://github.com/mdn/rari/issues/159)) ([0927f47](https://github.com/mdn/rari/commit/0927f4772b9bdf3a3312d9b86bfaa53883535c16))
* update paths for HTTP section move ([#155](https://github.com/mdn/rari/issues/155)) ([ca4e711](https://github.com/mdn/rari/commit/ca4e7118e5600e7984997268c5c271fa84b84fdc))

## [0.1.29](https://github.com/mdn/rari/compare/v0.1.28...v0.1.29) (2025-03-13)


### Bug Fixes

* **homepage:** use text content for summary on homepage ([#146](https://github.com/mdn/rari/issues/146)) ([57758b2](https://github.com/mdn/rari/commit/57758b22231422d86e12036a0ed461d5bf70cc41))
* **issue-template:** make `CONTRIBUTING.md` link absolute ([#143](https://github.com/mdn/rari/issues/143)) ([29f914f](https://github.com/mdn/rari/commit/29f914fea3d3690fc3fc8d2f7e74cbd13be98db9))
* **sidebars:** strip "_static" suffix ([#145](https://github.com/mdn/rari/issues/145)) ([d4b32e0](https://github.com/mdn/rari/commit/d4b32e007543dd4017c783ec99774bd7e747cd42))
* **templ:** allow empty string for embed live sample ([bd063f3](https://github.com/mdn/rari/commit/bd063f3a0206a4cddab878364746f4909f827038))

## [0.1.28](https://github.com/mdn/rari/compare/v0.1.27...v0.1.28) (2025-03-12)


### Bug Fixes

* **npm:** rename types to remove `Json` prefix ([#147](https://github.com/mdn/rari/issues/147)) ([81248d1](https://github.com/mdn/rari/commit/81248d1114222e569167e9aae5b3da59aca08e32))

## [0.1.27](https://github.com/mdn/rari/compare/v0.1.26...v0.1.27) (2025-03-10)


### Features

* **templ:** don't report ill cased links for macros ([42411f5](https://github.com/mdn/rari/commit/42411f5202bddb15f93e7a88bad9c75e26310594))
* update featured articles ([c6d8eda](https://github.com/mdn/rari/commit/c6d8eda836f6ac055bd3d5d06f6ec32e7c020b13))

## [0.1.26](https://github.com/mdn/rari/compare/v0.1.25...v0.1.26) (2025-02-26)


### Features

* **redirects:** vaildate to urls better ([4360e26](https://github.com/mdn/rari/commit/4360e26cf6df08aed3251e8947d526eb500e0433))


### Bug Fixes

* **macro:** fix some CSS redirects ([#136](https://github.com/mdn/rari/issues/136)) ([6f284f4](https://github.com/mdn/rari/commit/6f284f49f1a7421b7fba5eaf14e23af154c7170f))
* **macro:** update redirects in CSSInfo ([#133](https://github.com/mdn/rari/issues/133)) ([28b1a2c](https://github.com/mdn/rari/commit/28b1a2ca4d56b514fab0c5b35791d833c6e264e1))

## [0.1.25](https://github.com/mdn/rari/compare/v0.1.24...v0.1.25) (2025-02-14)


### Features

* **build:** support --file-list ([fe44b01](https://github.com/mdn/rari/commit/fe44b01b04803f3d363d18406ee3eb5e8427a96a))
* **deps:** support DEPS_DATA_DIR env var to set data dir ([8dce98a](https://github.com/mdn/rari/commit/8dce98ad628724435cd2efdbd4ca12a85a0aa10e))
* **templ:** support sandbox attr in embedlivesample ([dd5ac86](https://github.com/mdn/rari/commit/dd5ac867f5ffc55793ccc0837ec6f11282c6fa78))
* **title:** update root_doc_url ([d2930a0](https://github.com/mdn/rari/commit/d2930a06ee6c39b3b916fad8c22938f9f66e7c27))
* **tools:** remove redirects that reference to deleted docs ([#126](https://github.com/mdn/rari/issues/126)) ([7f99fc6](https://github.com/mdn/rari/commit/7f99fc6035979a26183e3d0277b1cdba83f4b767))


### Bug Fixes

* **npm:** use `import` to dynamically load esm modules ([#130](https://github.com/mdn/rari/issues/130)) ([9fcfe1a](https://github.com/mdn/rari/commit/9fcfe1a8a516e683e8e1c024a9787e79011dc529))
* **redirects:** check for actual doc instead of path ([f9be824](https://github.com/mdn/rari/commit/f9be8240700d9952d458c7248e07d76fa1b2e817))
* **templ:** fix grouping for in cssref sidebar ([da781c5](https://github.com/mdn/rari/commit/da781c5a8e44b214ffda498c4fa6076429e8d4cd))
* **templ:** htmlelement/htmlxref don't lowercase ([4e331b3](https://github.com/mdn/rari/commit/4e331b38cd5d8be134f4836c7e70a19ae6a631a3))
* **workflows:** assign explicit permissions ([#123](https://github.com/mdn/rari/issues/123)) ([e446222](https://github.com/mdn/rari/commit/e4462229eb73e67a0b2d8ea2850cd05bef46a276))
* **workflows:** pin 3rd party actions ([#124](https://github.com/mdn/rari/issues/124)) ([0edec41](https://github.com/mdn/rari/commit/0edec412c012c82d08383b71f5dd2b652fc82cbb))

## [0.1.24](https://github.com/mdn/rari/compare/v0.1.23...v0.1.24) (2025-02-06)


### Bug Fixes

* **interactive-example:** missing quote at start of height attribute ([#120](https://github.com/mdn/rari/issues/120)) ([7fda86e](https://github.com/mdn/rari/commit/7fda86e5021c5ed307b0227ff05e86eeb12d8336))

## [0.1.23](https://github.com/mdn/rari/compare/v0.1.22...v0.1.23) (2025-02-05)


### Features

* **macros:** add InteractiveExample macro ([#84](https://github.com/mdn/rari/issues/84)) ([ca2f1e3](https://github.com/mdn/rari/commit/ca2f1e327cf275749b13fd414b99a5badf4639fd))


### Bug Fixes

* **move:** error when target directory exists ([3ce09de](https://github.com/mdn/rari/commit/3ce09de9e57ec17ae168453d1d774013b6f124ac))
* **validate-redirects:** validate to urls correct ([7de48c0](https://github.com/mdn/rari/commit/7de48c0f366529df530a683df0527f2893e2aa6c))

## [0.1.22](https://github.com/mdn/rari/compare/v0.1.21...v0.1.22) (2025-02-03)


### Features

* **build:** fail build on slug folder mismatch ([0628bc6](https://github.com/mdn/rari/commit/0628bc6eec244751ef1f02394080e4e84a1ff96f))
* **deps:** support versioning  ([#116](https://github.com/mdn/rari/issues/116)) ([e1e7418](https://github.com/mdn/rari/commit/e1e741804e93d9c512f00844a7a9ec466a736c81))
* **issues:** issues for ill cased links ([#115](https://github.com/mdn/rari/issues/115)) ([d8b6c2b](https://github.com/mdn/rari/commit/d8b6c2b393c85c0cdcc354c6062e30a03887a766))


### Bug Fixes

* **templ:** don't parse incomplete macro tags ([85692ec](https://github.com/mdn/rari/commit/85692eca0599131b7d2d9155daf5af5b238453c0))

## [0.1.21](https://github.com/mdn/rari/compare/v0.1.20...v0.1.21) (2025-01-29)


### Features

* **cli:** use info! instead of println! ([797e299](https://github.com/mdn/rari/commit/797e29999c222eb4cd4e4d0d55fa468232b72001))
* **templ:** support full syntax for csssyntaxraw ([1d78439](https://github.com/mdn/rari/commit/1d7843962ba9d2ccdc15b88106a373e16b705a0f))
* **tools:** add validate-redirects and support locale arg ([4488aed](https://github.com/mdn/rari/commit/4488aedb5949d66e5b1fc6e7c72b206c1bf182b7))


### Bug Fixes

* **build:** canonicalize file arguments ([5e2cccf](https://github.com/mdn/rari/commit/5e2cccf14638aa5b389b73c969540daf85366f18)), closes [#98](https://github.com/mdn/rari/issues/98)
* **build:** don't try to read generic pages if not set ([508b26f](https://github.com/mdn/rari/commit/508b26f8073a5cc014d7df8054635f108062e7a4))
* **frontmatter:** status is always an array ([5b5206b](https://github.com/mdn/rari/commit/5b5206b655c8672b23d13e655ef39520af8d1d35))
* **tool:** make `status` frontmatter serialize like in yari ([#109](https://github.com/mdn/rari/issues/109)) ([c43860d](https://github.com/mdn/rari/commit/c43860d4351bb3192004590756f6137440d580b8))
* **yaml:** force double quotes for fm and sidebars ([9890c7d](https://github.com/mdn/rari/commit/9890c7d321b9cc3d91054549552df3b88d826c83))

## [0.1.20](https://github.com/mdn/rari/compare/v0.1.19...v0.1.20) (2025-01-24)


### Features

* **issues:** improve flaw compatibility ([#95](https://github.com/mdn/rari/issues/95)) ([8b1f018](https://github.com/mdn/rari/commit/8b1f0181af3d5d4c0b48583f5a53b1d467108c23))

## [0.1.19](https://github.com/mdn/rari/compare/v0.1.18...v0.1.19) (2025-01-22)


### Features

* **templ:** add csssyntaxraw  ([#92](https://github.com/mdn/rari/issues/92)) ([25808bd](https://github.com/mdn/rari/commit/25808bdb2fa525b0d524d61f1354d05229bacc1d))


### Bug Fixes

* **build/parser:** parse empty string args for macros as `None`s ([#88](https://github.com/mdn/rari/issues/88)) ([4f5751f](https://github.com/mdn/rari/commit/4f5751fa506cf87366bc3dc777725df095913e8a))
* **html:** trim the first empty line in `&lt;pre&gt;` tag ([#90](https://github.com/mdn/rari/issues/90)) ([95f142f](https://github.com/mdn/rari/commit/95f142fecaad38cb696dc9606b2b9fa615c1f084))

## [0.1.18](https://github.com/mdn/rari/compare/v0.1.17...v0.1.18) (2025-01-16)


### Bug Fixes

* **build:** fix html img src ([b5af77e](https://github.com/mdn/rari/commit/b5af77e60be879c423f442fad5e0477423e17222))

## [0.1.17](https://github.com/mdn/rari/compare/v0.1.16...v0.1.17) (2025-01-14)


### Bug Fixes

* **blog:** respect published and date front matter ([ba9743d](https://github.com/mdn/rari/commit/ba9743d079eb2c0dc5c799dd516f3d222c98dc92))

## [0.1.16](https://github.com/mdn/rari/compare/v0.1.15...v0.1.16) (2025-01-10)


### Bug Fixes

* **issues:** add empty flaws for --json-issues ([c6be69e](https://github.com/mdn/rari/commit/c6be69eb91dfe71e7e12554ef04b49c5fcd0bc83))

## [0.1.15](https://github.com/mdn/rari/compare/v0.1.14...v0.1.15) (2025-01-09)


### Features

* **content:** add inventory command ([#80](https://github.com/mdn/rari/issues/80)) ([bafc0f9](https://github.com/mdn/rari/commit/bafc0f97479cf7210a39cd74d2f41450b92aff2f)), closes [#75](https://github.com/mdn/rari/issues/75)
* **sidebars:** add support for depth and nested ([#78](https://github.com/mdn/rari/issues/78)) ([84b6358](https://github.com/mdn/rari/commit/84b6358c4fb6783e36ea59649103c69e4eac397b))


### Bug Fixes

* **l10n:** correct the prefix string for notecards in zh-TW locale ([#81](https://github.com/mdn/rari/issues/81)) ([432bb40](https://github.com/mdn/rari/commit/432bb40b4729c66b186323428c872c033df51589))
* typo ([#82](https://github.com/mdn/rari/issues/82)) ([892f96f](https://github.com/mdn/rari/commit/892f96fa3403da2f35dc44c8a43a61d49e9837ed))

## [0.1.14](https://github.com/mdn/rari/compare/v0.1.13...v0.1.14) (2025-01-07)


### Features

* **baseline:** compute asterisk ([#77](https://github.com/mdn/rari/issues/77)) ([c35af8e](https://github.com/mdn/rari/commit/c35af8e46f3c57fdd3ba98cf92e63f2dd2064660))
* **sidebars/jsref:** support temporal ([#72](https://github.com/mdn/rari/issues/72)) ([3d70866](https://github.com/mdn/rari/commit/3d708668719208d1cbfd0b34959a771ee29bc350))


### Bug Fixes

* **json:** don't use camelCase for featured articles ([512080d](https://github.com/mdn/rari/commit/512080d804381d3dbc2facb93907e00c5d3c4bb1))

## [0.1.13](https://github.com/mdn/rari/compare/v0.1.12...v0.1.13) (2025-01-01)


### Bug Fixes

* **templ:** support argument for cssyntax ([330acdc](https://github.com/mdn/rari/commit/330acdcfc7d803b5bcc4656a9dcc093dad0339ee))

## [0.1.12](https://github.com/mdn/rari/compare/v0.1.11...v0.1.12) (2024-12-30)


### Bug Fixes

* **l10n:** correct the repo name to translated content ([#70](https://github.com/mdn/rari/issues/70)) ([e3b7209](https://github.com/mdn/rari/commit/e3b72093e8e7b37883b22acb09da6042963f54ed))

## [0.1.11](https://github.com/mdn/rari/compare/v0.1.10...v0.1.11) (2024-12-23)


### Features

* **build:** add -n compatibility ([8f27022](https://github.com/mdn/rari/commit/8f27022ad40cfdb54562e4ff46c19fa724d9f88e))


### Bug Fixes

* **l10n:** add sizes to fallback imgs ([2eab7ea](https://github.com/mdn/rari/commit/2eab7eaa99d0f876b67a87055cb54ddb28e31ff7))

## [0.1.10](https://github.com/mdn/rari/compare/v0.1.9...v0.1.10) (2024-12-20)


### Features

* **issues:** support json_issues flag ([761cafb](https://github.com/mdn/rari/commit/761cafbcff59a1b308162382c8852c0d30aba5a4))


### Bug Fixes

* **l10n:** fix fallback handling for Page::exists ([d532969](https://github.com/mdn/rari/commit/d5329699daade5b0bd62f17cecb5e394179efff3))
* **rari-npm:** make install faster ([1465576](https://github.com/mdn/rari/commit/1465576f9c7b34c3a6f1050363962af549c2162d))
* **templ:** don't show duplicates in webextexamples ([d6fb9d8](https://github.com/mdn/rari/commit/d6fb9d8ce706736a29f50ce0a93668a629a5aeba))

## [0.1.9](https://github.com/mdn/rari/compare/v0.1.8...v0.1.9) (2024-12-19)


### Features

* **baseline:** hide banner if discouraged ([#64](https://github.com/mdn/rari/issues/64)) ([bdfdb23](https://github.com/mdn/rari/commit/bdfdb230d9c5509d26eea353dfd0a97d83c51ab5))
* **css-definition-syntax:** support boolean-expr ([#58](https://github.com/mdn/rari/issues/58)) ([18baff1](https://github.com/mdn/rari/commit/18baff174fb08c0cdb47675978113f7eb1d9a3f8))

## [0.1.8](https://github.com/mdn/rari/compare/v0.1.7...v0.1.8) (2024-12-19)


### Bug Fixes

* **l10n:** improve en-US fallback in sidebars ([7f91855](https://github.com/mdn/rari/commit/7f918556511b4a5edf8f33c0a099015fb12f1333))

## [0.1.7](https://github.com/mdn/rari/compare/v0.1.6...v0.1.7) (2024-12-18)


### Features

* **sidebar:** add consolidation to fmt-sidebars ([9624a86](https://github.com/mdn/rari/commit/9624a86f110eef730c1d3e945530ee77b3239bc9))

## [0.1.6](https://github.com/mdn/rari/compare/v0.1.5...v0.1.6) (2024-12-18)


### Features

* **blog:** create rss.xml ([1a4c917](https://github.com/mdn/rari/commit/1a4c9172059e0a38e31181ff4f9edb1d8fe54ac5))

## [0.1.5](https://github.com/mdn/rari/compare/v0.1.4...v0.1.5) (2024-12-17)


### Features

* **cli:** support env_file ([2dd18b7](https://github.com/mdn/rari/commit/2dd18b71a1d596dee94acab27c24275fbc258216))

## [0.1.4](https://github.com/mdn/rari/compare/v0.1.3...v0.1.4) (2024-12-16)


### Bug Fixes

* **links:** unify link code ([e547623](https://github.com/mdn/rari/commit/e547623438b2274a1a6c29d7ca4916b28a1a43f4))

## [0.1.3](https://github.com/mdn/rari/compare/v0.1.2...v0.1.3) (2024-12-15)


### Bug Fixes

* **baseline:** support invalid baseline json ([bde35ee](https://github.com/mdn/rari/commit/bde35ee532e88c2531cdaa2cde051476e9dacda1))
* **serve:** support other_translations ([0fcf322](https://github.com/mdn/rari/commit/0fcf322adb0a68e8444a2b3e1d5620affddbbec4))

## [0.1.2](https://github.com/mdn/rari/compare/v0.1.1...v0.1.2) (2024-12-11)


### Features

* **build:** write top level metadata.json ([bbb1112](https://github.com/mdn/rari/commit/bbb111269c78acc87d73a1bb0c2e3d378ab21bac))

## [0.1.1](https://github.com/mdn/rari/compare/v0.1.0...v0.1.1) (2024-12-10)


### Features

* **md:** custom html escape ([a265450](https://github.com/mdn/rari/commit/a265450a599b72fae8276db7430989f057572f2f))


### Bug Fixes

* **links:** fall back to en-us ([21a7f18](https://github.com/mdn/rari/commit/21a7f1887a8381e65a348b19b43806217d8068c5))
* **links:** improve fallback for link content ([cdf0993](https://github.com/mdn/rari/commit/cdf09930a5bfa09cca6e270bb185bbcffe11c94c))
* **serve:** don't cache by default ([5ccf670](https://github.com/mdn/rari/commit/5ccf670248eb0d234c2bc9ca1e3baa852a3230c9))

## [0.1.0](https://github.com/mdn/rari/compare/v0.0.26...v0.1.0) (2024-12-05)


### ⚠ BREAKING CHANGES

* **cli:** Rari only builds build basic components by default. Use --all for old behavior.

### Features

* **cli:** new cli args ([5f0f7e6](https://github.com/mdn/rari/commit/5f0f7e69147772d198bd893677cce6fd49c9ec33))
* **serve:** 404 for document not found ([3435feb](https://github.com/mdn/rari/commit/3435feb071af72742983214db17f2878e69f46e2))


### Bug Fixes

* **generic_content:** fix locale in sitemap ([48d540c](https://github.com/mdn/rari/commit/48d540ce1d39576484b6c0f3f13c50e52b6508e7))
* **sidebars:** support listsubpages with code ([e287d44](https://github.com/mdn/rari/commit/e287d44cb8430267f89513a5cbcd323bfb7c5c6d))

## [0.0.26](https://github.com/mdn/rari/compare/v0.0.25...v0.0.26) (2024-12-01)


### Features

* **issues:** support sidebar name ([fd4ca80](https://github.com/mdn/rari/commit/fd4ca8082eadc80f0ec879c49affc07ee122c889))


### Bug Fixes

* **css-syntax:** support debugging ([ca2377d](https://github.com/mdn/rari/commit/ca2377dd180477ecbce0228a4666ba941d297642))
* **popularities:** update if not existing on 1st ([3f3c3d3](https://github.com/mdn/rari/commit/3f3c3d3a5a3db9e79b0b35acffea5bf5beb979c6))

## [0.0.25](https://github.com/mdn/rari/compare/v0.0.24...v0.0.25) (2024-11-27)


### Features

* **content:** add sync-sidebars command ([a4d4686](https://github.com/mdn/rari/commit/a4d4686fb432e312d0889368b6d6c40216f54cc9))
* **popularities:** move popularities to deps ([8e4b4aa](https://github.com/mdn/rari/commit/8e4b4aab2d33e31eaacd90c23ca8f7fa4b5a1f27))
* **spas:** default values for SPAs ([1ef6e16](https://github.com/mdn/rari/commit/1ef6e16a47502d6fee50a9a79d275649381a6d94))


### Bug Fixes

* **contributors:** support missing contributors ([d408b52](https://github.com/mdn/rari/commit/d408b5242d6e03fcae9f2be24b2afac68faa8d6f))
* **rari-npm:** fix download tmp folder ([5207886](https://github.com/mdn/rari/commit/5207886329cbc0645c805e22b629edd016a2a476))
* **spas:** fix default ([5acc69b](https://github.com/mdn/rari/commit/5acc69b581d1708bf39c9ba192d95a00ac3837f0))

## [0.0.24](https://github.com/mdn/rari/compare/v0.0.23...v0.0.24) (2024-11-25)


### Features

* **rari-npm:** use bin folder ([be311ef](https://github.com/mdn/rari/commit/be311ef84e1edc7da2d4cb50cfddaff3aed58b9a))


### Bug Fixes

* **build:** don't display error for files in files ([f3d4d15](https://github.com/mdn/rari/commit/f3d4d15eca4c3bddda738cd0ca53a03589e5164f))

## [0.0.23](https://github.com/mdn/rari/compare/v0.0.22...v0.0.23) (2024-11-22)


### Features

* **generics:** use config for generic content and some spas ([a717537](https://github.com/mdn/rari/commit/a7175374dc087372dffca0ee517fe48fb5d276f5))


### Bug Fixes

* **rari-npm:** don't ignore types an schema ([811ca0e](https://github.com/mdn/rari/commit/811ca0ee0a5a45fda44be9532706759b059cce9b))
* **sitemaps:** fix xml ([857d3f2](https://github.com/mdn/rari/commit/857d3f236a06a987933c72cad1e2814150d2a8a8))

## [0.0.22](https://github.com/mdn/rari/compare/v0.0.21...v0.0.22) (2024-11-21)


### Features

* **npm:** export ts types, json schema ([#42](https://github.com/mdn/rari/issues/42)) ([242b078](https://github.com/mdn/rari/commit/242b078d430eee15ef51e0a41da73d7bc898c4c5))
* **sitemaps:** write xml sitemaps ([a450474](https://github.com/mdn/rari/commit/a45047430772e9830e7055253c02bc403680cc5c))
* **templ:** new embedlivesample iframe ([e5382ca](https://github.com/mdn/rari/commit/e5382ca43e150b94a4391b36e3b9494073355270))


### Bug Fixes

* **templ:** cssxref and jsxref double issue reporting ([c20851b](https://github.com/mdn/rari/commit/c20851bcfb2b9bd94eff1afdc24905efcec0fff3))

## [0.0.21](https://github.com/mdn/rari/compare/v0.0.20...v0.0.21) (2024-11-18)


### Features

* **build:** generate contributors.txt ([b37d92b](https://github.com/mdn/rari/commit/b37d92b5ba76176a7702efbce2d222079f31dd16))
* **serve:** support contributors.txt ([5dfe87a](https://github.com/mdn/rari/commit/5dfe87a57cf1a42002e43da32f2b9a1fb1631d26))

## [0.0.20](https://github.com/mdn/rari/compare/v0.0.19...v0.0.20) (2024-11-16)


### Features

* **issues:** add data-href to broken links ([02833be](https://github.com/mdn/rari/commit/02833be0e5a11c705c2a9f7285748ada68adf2c8))
* **serve:** fast local search-index ([7076a81](https://github.com/mdn/rari/commit/7076a81092303b413b898d7e81d017c132d8faa1))
* **sidebars:** support hash links ([26a7a13](https://github.com/mdn/rari/commit/26a7a13f0e47123302bee47386d084a676495a4e))

## [0.0.19](https://github.com/mdn/rari/compare/v0.0.18...v0.0.19) (2024-11-13)


### Features

* **issues:** add initial support for macro issues ([5e23b0f](https://github.com/mdn/rari/commit/5e23b0fb3424fb5bc7d89a5a6de38ba851750338))
* **templ:** livesamplelink ([a95f39b](https://github.com/mdn/rari/commit/a95f39b4b70a9dbe00bcff09f4740735e23ae4ab))

## [0.0.18](https://github.com/mdn/rari/compare/v0.0.17...v0.0.18) (2024-11-08)


### Bug Fixes

* **templ:** fix wrong en-us-only ([54d6359](https://github.com/mdn/rari/commit/54d6359c11264438fdc4e7d061c11a1daef8c8e6))

## [0.0.17](https://github.com/mdn/rari/compare/v0.0.16...v0.0.17) (2024-11-07)


### Features

* **diff:** update html template ([7432365](https://github.com/mdn/rari/commit/74323653ae2cb44b86cf03d725519c88ed6e0442))
* **html:** post process dts ([#34](https://github.com/mdn/rari/issues/34)) ([ef6fbd7](https://github.com/mdn/rari/commit/ef6fbd7321a4d3c3aa9ce96b73ddfe0a37e82461))


### Bug Fixes

* **cssinfo:** add warning on empty result ([bdcca17](https://github.com/mdn/rari/commit/bdcca17a667c9fe00910f584b040b1cdc3af6f7c))
* **frontmatter:** update fm_types ([53f3711](https://github.com/mdn/rari/commit/53f371149ffabbe5cdcf491e7443226cbf7638f2))
* **html:** split out prose after specification ([a0af5e8](https://github.com/mdn/rari/commit/a0af5e8569cd8d7beea8e2289ec79ad8b2fcaabf))
* **templ:** don't trim string args ([dbb6d42](https://github.com/mdn/rari/commit/dbb6d425d7d9946e6dce40f0a0528a5a722fa1b8))
* **templ:** escape closing curly braces ([ef70385](https://github.com/mdn/rari/commit/ef70385545513fc66ca237027e5f75a747d04457))
* **templ:** fix listsubpages order ([6175e8f](https://github.com/mdn/rari/commit/6175e8f9842b829889a7b9c01d2d311dfaba3a68))
* **templ:** natural sort for utf8 ([3e86604](https://github.com/mdn/rari/commit/3e8660491d7f88a594360aeca828b4bb087e860a))

## [0.0.16](https://github.com/mdn/rari/compare/v0.0.15...v0.0.16) (2024-10-31)


### Features

* **html:** no href for page-not-found ([1a0695b](https://github.com/mdn/rari/commit/1a0695b9db2c7a048d757023a3b2889e7b3e6605))
* **issues:** issue counter ([bf9984e](https://github.com/mdn/rari/commit/bf9984e374b9c34183e009b15e119c0418f9badb))


### Bug Fixes

* **html:** unify code tags in pre ([d66b941](https://github.com/mdn/rari/commit/d66b94114fa89b19c4b708643b061595e1f1ffec))
* **release-please:** update self package ([14c6b97](https://github.com/mdn/rari/commit/14c6b97d9409e6018997fba8e8710d9b0bc3891b))
* **templ:** fix summary and inheritancediagram ([c0890a4](https://github.com/mdn/rari/commit/c0890a4c1c6962a70099f57bc5dd2830e343d229))

## [0.0.15](https://github.com/mdn/rari/compare/v0.0.14...v0.0.15) (2024-10-25)


### Features

* **issues:** initial flaw compat ([dc0c131](https://github.com/mdn/rari/commit/dc0c131c911ba026e97e8c160e9117f2fc033aa5))
* **rari-doc:** write metadata.json ([6244c4b](https://github.com/mdn/rari/commit/6244c4b2bb74afe84282eb1d10bcc91fd0f231c8))


### Bug Fixes

* **rari-npm:** fix windows arm ([9bba930](https://github.com/mdn/rari/commit/9bba9307b9bf24e40471354ca048ce6365f1cb7e))
* **rari-npm:** publish action ([62ad708](https://github.com/mdn/rari/commit/62ad708bf1ee6ba3e2ec4bc026d2b15c797eb986))

## [0.0.14](https://github.com/mdn/rari/compare/v0.0.13...v0.0.14) (2024-10-24)


### Features

* **cli:** sync translated content ([#24](https://github.com/mdn/rari/issues/24)) ([a3e3e87](https://github.com/mdn/rari/commit/a3e3e871d78319cd0f85dde1cee638d088442215))
* **rari-npm:** add initial support for npm ([e6ba05b](https://github.com/mdn/rari/commit/e6ba05b20b253a98d2f6646aceff1d6e094030a1))
* **rari-npm:** add workflow ([9c7baa4](https://github.com/mdn/rari/commit/9c7baa488daafdec18239059471bc1aa6d73d9fe))
* **rari-npm:** include cli script ([ee9a1d9](https://github.com/mdn/rari/commit/ee9a1d9f832f3789757841dedea8237f29e1fcc2))
* **rari-npm:** rename package ([4376a82](https://github.com/mdn/rari/commit/4376a8257fb82514fc8e532d41e9608205ebc4f4))


### Bug Fixes

* **css-sytax-types:** support &lt; rust 1.83 ([45f66b1](https://github.com/mdn/rari/commit/45f66b1f92df05e2879c6ec0b5ce646763be2bf2))
* **rari-npm:** fix download and node &lt; 22 ([11ec9ee](https://github.com/mdn/rari/commit/11ec9ee7a7c4135565d37caa5e85ba50892594b8))
* **rari-npm:** use version from package.json ([cf07c78](https://github.com/mdn/rari/commit/cf07c7873a772cae4e3e9b582dca0fdc8b1608fc))

## [0.0.13](https://github.com/mdn/rari/compare/v0.0.12...v0.0.13) (2024-10-18)


### Features

* **cli:** add content add-redirect ([#21](https://github.com/mdn/rari/issues/21)) ([df26184](https://github.com/mdn/rari/commit/df26184b880f3131e4fba46a88a66ed305b03510))
* **release:** add aarch64-windows ([54c02fb](https://github.com/mdn/rari/commit/54c02fb10dfd9a6e8eb40e8728a73a55b4151733))
* **spa:** 404 spa ([53db274](https://github.com/mdn/rari/commit/53db27437eb3c93fe15cde063a3919a1500b5776))
* **templ:** new unicode escape delimiter ([5740118](https://github.com/mdn/rari/commit/5740118a9902ed9ef03a3cd5b0b4b19ba9e2afe2))


### Bug Fixes

* **api_ref:** stabilize sort ([0a41adc](https://github.com/mdn/rari/commit/0a41adc644f1d71e942c17256292df56225aa31e))
* **diff:** fix subpages and banners ([309f6bf](https://github.com/mdn/rari/commit/309f6bf5fc81b9dff64e67e87a3f091a51f4de3c))
* **generics:** support community page and fixes ([c955a66](https://github.com/mdn/rari/commit/c955a6615a3d4ae80c786d60d93ec275c80b09d9))

## [0.0.12](https://github.com/mdn/rari/compare/v0.0.11...v0.0.12) (2024-10-14)


### Features

* **cli:** content delete ([#20](https://github.com/mdn/rari/issues/20)) ([b92bdec](https://github.com/mdn/rari/commit/b92bdec8d81c1f446b542c5acc9f45432b7950ba))
* **locale:** add German ([#4](https://github.com/mdn/rari/issues/4)) ([ba457cf](https://github.com/mdn/rari/commit/ba457cffb07fb320ae1bad35f13dcf1dd0d41380))
* **serve:** use axum ([b8ae516](https://github.com/mdn/rari/commit/b8ae516ba85adca6a93792b6fc06132bda9d5709))


### Bug Fixes

* **diff:** fast diff and various fixes ([560f198](https://github.com/mdn/rari/commit/560f1981be2067b57f7b98e9d7d9190dbc8c72ef))
* **diff:** pretty html diff and fixes ([c32b5d8](https://github.com/mdn/rari/commit/c32b5d87ed96048f656cd8e77c3b49144d15e200))
* **history:** enable translated content history ([7821bd2](https://github.com/mdn/rari/commit/7821bd204fd3600481b17f9cf6224d4f1d929338))
* **html:** don't remove p's in li's ([#19](https://github.com/mdn/rari/issues/19)) ([6cf911a](https://github.com/mdn/rari/commit/6cf911a526303072117f1106b448c8d454c0d2ea))
* **templ:** corrects ids from templates ([d4398c8](https://github.com/mdn/rari/commit/d4398c8f523ca577e55f3868bd218220803c357b))
* **templ:** escapte titles ([a0cdc7a](https://github.com/mdn/rari/commit/a0cdc7a91923d6ca2f3fbd86490be6d7963d9dee))
* **templ:** fix delimiter usage ([ac5d606](https://github.com/mdn/rari/commit/ac5d6067d36ca0f3e18c4fb733fc31cbfa4d3db6))
* **templ:** unescape strings in parser ([0d6b6ec](https://github.com/mdn/rari/commit/0d6b6ece9373c2843425460fb34a3d84373ddc36))

## [0.0.11](https://github.com/mdn/rari/compare/v0.0.10...v0.0.11) (2024-10-02)


### Bug Fixes

* **blog:** copy author avatars ([ccd5231](https://github.com/mdn/rari/commit/ccd5231df56e4d3d07a3812de293828c4cc6b821))
* **shot_title:** derive short_title for tags ([28f461f](https://github.com/mdn/rari/commit/28f461fd30f7b10a7f9e2601c88da743e6518c69))

## [0.0.10](https://github.com/mdn/rari/compare/v0.0.9...v0.0.10) (2024-10-02)


### Bug Fixes

* **rewriter:** don't wrap eveything in em ([7fe90a7](https://github.com/mdn/rari/commit/7fe90a76a9d83f1b4826b29e1b2bb2c9f8abe00a))

## [0.0.9](https://github.com/mdn/rari/compare/v0.0.8...v0.0.9) (2024-10-02)


### Features

* **generics:** prepare support for community page ([05d39f2](https://github.com/mdn/rari/commit/05d39f2a238feb32fe8969ef4cf225405d6566d6))
* **issues:** add initial support for issues ([df326d5](https://github.com/mdn/rari/commit/df326d5cf456cbed6e53d870ca2a33291fc038ea))
* **locales:** filter translated locales ([9cf56b4](https://github.com/mdn/rari/commit/9cf56b4ce90957251c349e374176bb26a64367e9))
* **tools:** implement move command ([#1](https://github.com/mdn/rari/issues/1)) ([51e04dc](https://github.com/mdn/rari/commit/51e04dc383ca4ff2ce211f863a2e7f01043d242b))


### Bug Fixes

* **locales:** rename all to for generics and spas ([e1721d1](https://github.com/mdn/rari/commit/e1721d171f5b0316a833c8bd32d5f10c91b35476))

## [0.0.8](https://github.com/mdn/rari/compare/v0.0.7...v0.0.8) (2024-09-19)


### Bug Fixes

* **ci:** no default features for self_update ([5b67dd3](https://github.com/mdn/rari/commit/5b67dd311779daa29d2520aa8871e3837bc9b69f))

## [0.0.7](https://github.com/mdn/rari/compare/v0.0.6...v0.0.7) (2024-09-19)


### Bug Fixes

* **ci:** use rustls for self_update ([79259c5](https://github.com/mdn/rari/commit/79259c5a05a5961b490d29bb185a1b73654687d4))

## [0.0.6](https://github.com/mdn/rari/compare/v0.0.5...v0.0.6) (2024-09-19)


### Bug Fixes

* **ci:** split pr and release ([2d10174](https://github.com/mdn/rari/commit/2d10174a837414163c8a5aac3b17f12bd9a62730))
* **ci:** use PAT ([c5f211a](https://github.com/mdn/rari/commit/c5f211a708428a134d1ff10336521c07cb55a0a7))

## [0.0.5](https://github.com/mdn/rari/compare/v0.0.4...v0.0.5) (2024-09-18)


### Bug Fixes

* **ci:** use tag as trigger ([2a06ed1](https://github.com/mdn/rari/commit/2a06ed1bbd388376e1ab71d4a8e1531909f3ee14))

## [0.0.4](https://github.com/mdn/rari/compare/v0.0.3...v0.0.4) (2024-09-18)


### Bug Fixes

* **ci:** use published as trigger ([a0c7a9a](https://github.com/mdn/rari/commit/a0c7a9a7b158dae57c8238ad6bc134fb556821d7))

## [0.0.3](https://github.com/mdn/rari/compare/v0.0.2...v0.0.3) (2024-09-18)


### Bug Fixes

* **ci:** release build ([257e3bc](https://github.com/mdn/rari/commit/257e3bc99e08f0102b009d067fbcbce4974ba170))

## [0.0.2](https://github.com/mdn/rari/compare/v0.0.1...v0.0.2) (2024-09-18)


### Features

* **ci:** use release-please ([ded5373](https://github.com/mdn/rari/commit/ded5373d9b487d8714934fe0089ee81880309272))


### Bug Fixes

* **ci:** add release-please manifest ([ca1d06e](https://github.com/mdn/rari/commit/ca1d06ea0f11eef5680fbe554cea8686d2490630))
* **ci:** correct tag ([28b0d4d](https://github.com/mdn/rari/commit/28b0d4d2a329e8f4f4d1170127174911faad7c7d))
* **ci:** empty release-please  manifest ([2c6baba](https://github.com/mdn/rari/commit/2c6baba226db676b9f28436bca2bf56751ea4bfe))
* **ci:** fix release-please files ([323e26a](https://github.com/mdn/rari/commit/323e26a9012b7646a98c92ee584a7a852c11ed96))
* **ci:** release-please again ([2dc9b7f](https://github.com/mdn/rari/commit/2dc9b7fda4e4a3b4aceaa6158a9d26d68506a844))
* **ci:** release-please again ([c843529](https://github.com/mdn/rari/commit/c843529bf7a89573372fb934f53da8be245cb84e))
* **ci:** release-plz again ([a95bb03](https://github.com/mdn/rari/commit/a95bb03677735860226c03f5d20f674c4dfd0704))

## [Unreleased]

## [0.0.1](https://github.com/mdn/rari/releases/tag/v0.0.1) - 2024-09-18

### Added

- *(release-plz)* add release-plz and use lto
- *(redirects)* short cuts
- *(seach-index)* build search index
- *(homepage)* build homepage
- *(generic_pages)* add support for generic pages
- *(SPA)* basic SPA support
- *(spas)* initial support for spas
- *(translations)* use en-us front matter
- *(translations)* add other translations field
- *(sitemap)* build sitemap.txt
- *(tmpl)* css_ref
- *(baseline)* support new baseline
- *(templ)* apilistalpha
- *(templ)* add webextallexamples and listgroups
- *(templ)* webextallcompat
- *(templ)* addonsidebarmain
- *(templs)* more on subpages and fixes
- *(templs)* lots of sidebars
- *(templ)* more sidebars
- *(templ)* addonsidebar
- *(deps)* remove once_cell
- *(templs)* glossarydisambiguation
- *(templs)* add js prop attr and svginfo
- *(sidebar)* l10n support
- *(templs)* embeds
- *(templs)* banners and http links
- *(templs)* prev next menu
- *(templs)* default api sidebar
- *(templs)* embed gh live sample
- *(templs)* many
- *(templs)* more banners
- *(templs)* add securecontext
- *(templs)* svgattrs and seecompattable
- feat(templs) webextapiref
- *(apiref)* heavy lifting
- *(templ)* post process inline sidebar
- *(sidebars)* start supporting inline sidebars
- *(templ)* first half of cssinfo
- *(templ)* template before html conversion!
- *(templ)* jsref + fixes
- *(rari)* initial commit

### Fixed

- *(ci)* fix release-plz
- *(ci)* fix upload and release-plz
- *(homepage)* use hyData
- *(build)* orphaned and conflicting
- *(various)* fix issues from testing
- *(build)* locale and redirect fixes
- *(search-index)* path
- *(many)* fix path related issues
- *(ids)* fix fixing ids
- *(l10n)* fix trimming
- fix p and summary
- *(banners)* add p
- *(templ)* cssinfo at 99%
- *(ids)* more dl issues
- *(ids)* more on dl ids
- *(ids)* start with 2?!
- *(ci)* remove openssl-sys dependency
- *(ci)* remvoe codeql

### Other

- *(deps)* update all and move to workspace
- *(deps)* update dependencies
- *(errors)* add io error with context
- *(md)* update note cards
- *(deps)* major
- *(deps)* all minor
- *(comrak)* 0.26
- rename macros -> templs
- move templs
- add custom sorter
- apiref
- templ stats and performance
- quicklinks and fixes
- missing page support
- update dpes
- more templs
- prefix img src
- new template escape
- add parser
- move l10n to content
