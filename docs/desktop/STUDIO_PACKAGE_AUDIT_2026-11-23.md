# Studio desktop installer audit and native migration baseline
<!-- meshlit-document-tracking:start -->
Tracking reconciled 2026-11-14: [Plan](../../PLAN.md) · [Progress](../../PROGRESS.md) · [Document status](../DOCUMENTATION_STATUS.md).
Scope: desktop/server; individual acceptance gates apply. Phase labels in older sections retain their original scope.
<!-- meshlit-document-tracking:end -->

Audited on 23 November 2026. The published build 45 files match the GitHub release digests. Package inspection was read-only. This review did not install either package or run its contents. [Published release and build provenance](https://github.com/sabbirimon/meshlit/releases/tag/v2.0.0-beta.5)

| Installer | Download size | Payload evidence |
| --- | ---: | --- |
| Windows x64 MSI | 73,752,881 bytes (70.34 MiB) | Embedded 72,201,570-byte cabinet. Its file table contains 246 entries totaling 145,919,363 bytes before compression. |
| Linux amd64 DEB | 67,327,318 bytes (64.21 MiB) | The Zstandard-compressed data archive has 201 regular files totaling 165,423,167 bytes. Java runtime files account for 96,240,080 bytes, application files for 67,360,876 bytes and remaining files for 1,822,211 bytes. |
| Intel macOS DMG | 1,210,940,277 bytes (1.13 GiB) | The release manifest records a 1,117,320,736-byte Qwen2.5 1.5B Q4_K_M GGUF and a native inference runtime. Size and contents are from the release and packaging manifest. |

The Windows and Linux manifests set `bundledLocalInference` to `false`. Their scope is a Studio client with an optional authenticated connection to an independently configured inference host. The different release profiles explain the large size gap. Archive compression explains the difference between each client download and its unpacked payload. Installed disk use can additionally include filesystem overhead, settings, caches and models acquired later.

## Integrity and reproducibility

| File | SHA-256 |
| --- | --- |
| MeshlitPreview-2.0.45.msi | `5abcba2f791ef9ae59e3e16273d202e7a98db5a3f8265c56f7c48d1aa882a840` |
| meshlitpreview_2.0.45_amd64.deb | `878774ec06012e39c7184644779076bfbf6d6f8652df6b35ff81a05669eb30f7` |
| Cabinet stream extracted from the MSI | `7d5c46f1ccb002cd884a06e1f13216efb7885c4d2fe820d977a6b0e4835c08c0` |

Read the MSI compound-file stream and check its hash against the cabinet inspected. Sum the declared uncompressed CFFILE sizes. For Linux, use `ar -p PACKAGE.deb data.tar.zst`, decompress with Zstandard, and sum regular-file sizes from the tar headers. Keep downloads, archive content and measured post-install disk use as separate quantities. Both installers identify source commit `4452c2bc79c96865955b7edd647e5a6a36ce34ce`. Signed publisher identity and physical install tests remain separate release gates.

## Later native Studio work

Use the newer Studio development checkout as the feature and design baseline. It includes local changes beyond commit `b1e8d46`. Build 45 supplies package evidence and backward-compatibility fixtures. The owner deferred application code changes during this audit.

1. Inventory current navigation, models, chat/history, cancellation, offline behavior, workspace/project isolation, credential storage, usage export and accessibility. Record actual data formats and representative flows from the newer checkout before porting them.
2. Make client and offline-host editions explicit in the packaging manifest. List executable, libraries, model identity, architecture and compressed/expanded byte totals. Verify the installed offline edition can produce tokens with the network disabled.
3. Evaluate a Rust desktop shell with a narrow native inference boundary. Use existing reviewed C/C++ kernels or an independently installed compatible inference service. Preserve separate project licenses. Benchmark optional Goose components only on a measured metadata bottleneck. HyperL's four-million-task trial favored C++ on its flat scheduling representation.
4. Migrate a vertical slice spanning model selection, streamed local response, Stop and history persistence. Compare results and recovery with the current Studio. Keep credentials in their current OS-backed store and test migration and rollback with copies of owner data.
5. Carry the existing design through a keyboard- and screen-reader-tested prototype first. Change tokens or layouts where the actual tests identify a gap. Qualify installer, upgrade, uninstall, retained user data, startup/RSS and offline generation independently on Windows x64, Linux amd64 and the supported Macs before replacing a release.
