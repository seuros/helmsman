# Changelog

## [0.6.4](https://github.com/seuros/helmsman/compare/v0.6.3...v0.6.4) (2026-12-28)


### Bug Fixes

* resolve current model families and fast-path common globs ([da6171b](https://github.com/seuros/helmsman/commit/da6171b331b422b7052898aba1a6d8bd865cdae1))


### Performance Improvements

* parse embedded models once on default startup ([d00284e](https://github.com/seuros/helmsman/commit/d00284e90ec3634210d31e5cb8aec86c3195e1c4))

## [0.6.3](https://github.com/seuros/helmsman/compare/v0.6.2...v0.6.3) (2026-12-26)


### Bug Fixes

* require stateful MCP sessions for goal hydration ([6a9f077](https://github.com/seuros/helmsman/commit/6a9f077cbe3034e855e093e99ee31b8d870bb6ba))

## [0.6.2](https://github.com/seuros/helmsman/compare/v0.6.1...v0.6.2) (2026-12-18)


### Bug Fixes

* **deps:** require mcp-host 0.41 ([18d28e1](https://github.com/seuros/helmsman/commit/18d28e1beeb5b48cec4382c9195fbe1d6461cda9))

## [0.6.1](https://github.com/seuros/helmsman/compare/v0.6.0...v0.6.1) (2026-12-18)


### Bug Fixes

* **deps:** require mcp-host 0.40 ([c1d06fb](https://github.com/seuros/helmsman/commit/c1d06fb0a173721f5ed119e1ef6f70d195ab194b))

## [0.6.0](https://github.com/seuros/helmsman/compare/v0.5.6...v0.6.0) (2026-12-17)


### Features

* serve stateless clients on mcp-host 0.37 ([2f1aca0](https://github.com/seuros/helmsman/commit/2f1aca01102804f1f95555bce3f62710426dfe10))

## [0.5.6](https://github.com/seuros/helmsman/compare/v0.5.5...v0.5.6) (2026-12-13)


### Bug Fixes

* **deps:** lock mcp-host 0.30 and rama 0.5 ([5095bed](https://github.com/seuros/helmsman/commit/5095bed50c2d2356663248ca4b7608073027c598))

## [0.5.5](https://github.com/seuros/helmsman/compare/v0.5.4...v0.5.5) (2026-11-19)


### Bug Fixes

* **deps:** mcp-host 0.28.1 ([8e190d5](https://github.com/seuros/helmsman/commit/8e190d55f46a58373b92a8b07309f2660323d928))

## [0.5.4](https://github.com/seuros/helmsman/compare/v0.5.3...v0.5.4) (2026-11-17)


### Bug Fixes

* **deps:** move to mcp-host 0.27 ([5541532](https://github.com/seuros/helmsman/commit/554153297fde8b60f186fd7b5e20c66b8de909f4))

## [0.5.3](https://github.com/seuros/helmsman/compare/v0.5.2...v0.5.3) (2026-11-10)


### Bug Fixes

* update MCP host dependency to 0.23 ([7280156](https://github.com/seuros/helmsman/commit/728015698670d56ce1d979ade02d28d24e33d346))

## [0.5.2](https://github.com/seuros/helmsman/compare/v0.5.1...v0.5.2) (2026-11-05)


### Bug Fixes

* update MCP host dependency to 0.20 ([62bda37](https://github.com/seuros/helmsman/commit/62bda37502445b9eddda057dc75c3a3e25c6c431))

## [0.5.1](https://github.com/seuros/helmsman/compare/v0.5.0...v0.5.1) (2026-11-03)


### Bug Fixes

* update MCP host dependency to 0.19 ([415d426](https://github.com/seuros/helmsman/commit/415d4268b8239a79e842f5e22c37cb7ca74fb607))

## [0.5.0](https://github.com/seuros/helmsman/compare/v0.4.1...v0.5.0) (2026-11-01)


### Features

* list in the MCP registry ([dbd8800](https://github.com/seuros/helmsman/commit/dbd8800b95ddbd26fe1ebd426cec0c3c2ccf1f29))

## [0.4.1](https://github.com/seuros/helmsman/compare/v0.4.0...v0.4.1) (2026-10-28)


### Bug Fixes

* **deps:** release mcp-host 0.15.0 upgrade ([efc0771](https://github.com/seuros/helmsman/commit/efc077108afe2a7bc75793c0ca6f8866edf5076b))

## [0.4.0](https://github.com/seuros/helmsman/compare/v0.3.0...v0.4.0) (2026-10-24)


### Features

* split core lib from cli binary ([5f7c5e0](https://github.com/seuros/helmsman/commit/5f7c5e03207f5120925e20ccbdb58518489200ef))


### Bug Fixes

* **deps:** refresh Helmsman dependencies ([464e3e3](https://github.com/seuros/helmsman/commit/464e3e31b9a92b41831b8391b598feb695d451b3))
* **mcp:** upgrade helmsman to mcp-host 0.12 ([aba454f](https://github.com/seuros/helmsman/commit/aba454fcb9ce5e94e12fdd59aaf47f4bdb51d189))

## [0.3.0](https://github.com/seuros/helmsman/compare/v0.2.2...v0.3.0) (2026-10-03)


### Features

* add FreeChaOS goal gate ([16bfecc](https://github.com/seuros/helmsman/commit/16bfecc13b7ff0bbc49e0608bafb4290e3c73ef9))
* persist driver-owned completion goals ([eb7f4e2](https://github.com/seuros/helmsman/commit/eb7f4e217614fa97b3c3ca1c970abf27c72b261e))


### Bug Fixes

* **resources:** emit compact skill catalog JSON ([574dee0](https://github.com/seuros/helmsman/commit/574dee0c7a78ca7f427504277a25ae6ade5e4fe7))

## [0.2.2](https://github.com/seuros/helmsman/compare/v0.2.1...v0.2.2) (2026-07-14)


### Bug Fixes

* **deps:** update mcp-host to 0.1.60 ([1c987d8](https://github.com/seuros/helmsman/commit/1c987d89c7d634ce9a314e15ea211b0be84b63ff))

## [0.2.1](https://github.com/seuros/helmsman/compare/v0.2.0...v0.2.1) (2026-07-14)


### Bug Fixes

* **deps:** update mcp-host to 0.1.23 ([d6f8821](https://github.com/seuros/helmsman/commit/d6f88218374ae394b9c269ef03ecb881f8442023))
* **deps:** update mcp-host to 0.1.51 ([bcec663](https://github.com/seuros/helmsman/commit/bcec663791950948f10a36fca92c09e330a750fa))
* extract shared helpers flagged by clone detection ([ec2b447](https://github.com/seuros/helmsman/commit/ec2b4472d52260ccee6a91ab0cf2f40b66cdb44e))
* update outdated dependencies ([2511020](https://github.com/seuros/helmsman/commit/2511020cfe6afb74075f9a1c3147185436f25940))
