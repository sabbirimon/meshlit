# MeshLit native roadmap and next-agent handoff
<!-- meshlit-document-tracking:start -->
Tracking reconciled 2026-11-14: [Plan](../../PLAN.md) · [Progress](../../PROGRESS.md) · [Document status](../DOCUMENTATION_STATUS.md).
Scope: Android/shared reference; desktop ports have separate acceptance. Phase labels in older sections retain their original scope.
<!-- meshlit-document-tracking:end -->

## Paired models preview · 16 December 2026

[Mac and AQUOS R7 evidence](../MAC_R7_LINK.md) covers encrypted peer storage, foreground reconnection, independent answers and five verified calculations between a remote Linux host and the R7 through imon.com.bd. For two-model answers, open Settings → Pair devices and remember the same peer on both sides. Model prompts are never automatically replayed.

[Paired preview downloads](https://github.com/sabbirimon/meshlit/releases/tag/peers-2026.12.16) cover Android ARM64 and Intel Mac. Three routing tests loaded Qwen 0.5B and 1.5B together, switched models and reloaded an idle worker. Their highest observed combined worker RSS was 1.85 GiB.

The slower USB experiment matched all 32 tokens at four layers. At 12 and 20 layers the two leading choices flipped at tokens 8 and 27 respectively. Next, compare matched numerical kernels, qualify cellular handoff and test the peer UI on Windows, Linux and Apple silicon.

## Wireless pairing and local AI · 16 December 2026

[Mac and AQUOS R7 tests](../MAC_R7_LINK.md) verified direct Wi-Fi, the imon.com.bd gateway, Android local chat and desktop model routing. The native pairing preview checks five HyperL sums and closes the connection. The earlier four-platform desktop release predates pairing.

Earlier live tests covered refused access and expiry. The follow-up above covers retry and a remote peer.

## Desktop packaging and assisted review · 16 December 2026

The [desktop release guide](../../docs/DESKTOP_RELEASE.md) covers four portable targets. [ARTEX review](../../docs/ARTEX_REPORT_REVIEW.md) now has a local draft and an explicit counts-only HTTPS request. The standalone app supports memory-aware loading of additional GGUF workers and switching the active chat. Mobile and the earlier VSIX have separate capabilities.

Next, measure memory under simultaneous long requests, test a consented staging provider and qualify a lower Linux and Apple silicon runtime baseline. Check the extracted app on every target before promoting the release. Simultaneous model residency does not imply parallel decoding or distributed inference.

Updated 14 December 2026 against the [Companions preview](https://github.com/sabbirimon/meshlit/releases/tag/companions-2026.12.14). The phase numbers follow the Gemini Carbon blueprint. Priorities below reflect dependencies. A legacy implementation, a passing unit test and a successful packaged-device run are different kinds of evidence.

## Start here next session

First reconcile the Studio candidate with the intended edition and run the installed chat actions. Record the digest, source revision, expected action and observed result. The [14 December audit](../../PROGRESS.md#studio-release-audit--14-december-2026) and [ordered checklist](../../TODO.md#next-agent-acceptance-queue) give the starting evidence.

Next use one physical ARM64 phone and one desktop. Record their package revisions, OS versions, transport and model digest. Complete a local chat, cancel a second request and reconnect. Then submit one uniquely identified job to the paired peer, interrupt transport and reconnect. Check both ends for completion, cancellation or a recorded failure and for duplicate execution. Revoke the pairing and verify the old peer loses access. Keep synthetic test conversations and anonymized receipts. This first milestone is job routing. Model-layer placement has a separate gate.

## Phase coverage and upcoming tasks

| Phase | Current evidence | Missing work and completion check |
| --- | --- | --- |
| 0 · Inventory | The companion release inventory tracked 106 features. Desktop findings review brings the development count to 107. It records 54 removed with the JVM and 38 archived operations. Older desktop and Android branches retain individual implementations. | Map remaining user journeys to their entry points, licenses, target packages and tests. Finish the file-level migration matrix and original design-token comparison. |
| 1 · Chat and companions | Native Android and Intel Mac chat, the Studio room, 12 offline characters, six backgrounds, deterministic routines and saved approvals shipped. | Qualify ARM64 audio, keyboard input, suspend/resume and low-memory recovery. Add independently editable style and avatar history, accessible activity states, memory pause/edit/delete and opt-in session recall. Exercise a named teammate handoff and a reviewed saved routine after restart. |
| 2 · Model activity | Local chat supports cancellation. Studio has model and tool activity surfaces. | Normalize provider-supported summaries, answer deltas, tool calls, approvals, usage and continuation metadata. Test cancellation and fragmented events across local and configured provider fixtures. Check observability exports for secrets and private model state. |
| 3 · Routing and compute | The packaged local model answers real prompts. Known care and appearance routines run without model inference. Older Studio has scoped multi-worker experiments. | Add per-model byte budgets, pinned slots, eviction, thermal admission and a measured routing decision. Compare one local decode with the same model split across peers. Capture placement, output agreement and interrupted-worker behavior. |
| 4 · Pairing | Studio exposes device setup and previously approved device controls. Older USB and WAN experiments provide reference receipts. | Qualify offline LAN and relay paths, expiring enrollment, revocation and reconnect on two physical devices. Repeat with three peers and verify stale credentials and duplicate job IDs are rejected. |
| 5 · Permissions and tools | The native crawler bridge and scoped companion grants exist. Studio groups web, device and named-agent approvals. | Implement per-tool scope, credential isolation, signed skill manifests, structured action receipts, durable approval and replay. Verify a revoked grant blocks retries and a resumed job performs a mutation once. Evaluate task-local memory and budget accounting in Studio. Embedded JavaScript Code Mode and remote Code Mode remain deferred design decisions. |
| 6 · HyperL integration | HyperL ships a separate native SDK with measured CPU and Metal examples. | Consume a versioned worker contract. Verify model selection, cancellation, output provenance and numerical agreement before exposing a route. The compute roadmap owns kernel qualification. |
| 7 · Release qualification | Public and private preview artifacts have matching published checksums. Mac and Android emulator chat and packaged Studio settings were exercised. | Test physical ARM64, extended sessions, offline speech, accessibility, Windows, Linux and Apple silicon packages. Record exact builds and devices for each result. |

## ARTEX in earlier versions

The historical public Strong Stools branch contains Android and Kotlin desktop entry points for importing and reviewing findings from an external ARTEX installation. Its shared parser, desktop client and UI are present in source. The December native companion branch has no corresponding ARTEX importer entry point. Inspection of the Studio 2.0.51 and 2.0.52 VSIX packages found no ARTEX integration. A source entry alone cannot establish which historical installer shipped it. [Historical findings feature](https://github.com/sabbirimon/meshlit/commit/29a40f3)

The follow-up [desktop review preview](https://github.com/sabbirimon/meshlit/releases/tag/desktop-review-2026.12.14) restores **local findings import** in standalone MeshLit and Studio 2.0.53. Both use one Rust parser. The older reference suites passed 11 parser tests and 15 desktop tests. Packaged classes were also confirmed in historical Android candidates and the 2.0.48 Mac DMG. [How and why to use ARTEX findings review](../ARTEX_REPORT_REVIEW.md)

Next qualify the native Android import journey, accessibility and larger sanitized reports. Record the exact package and device.

## Where to record results

Update the release evidence in [Progress](../../PROGRESS.md), close the corresponding [to-do item](../../TODO.md) and attach the smallest reproducible artifact. Record actual versus expected behavior, target hardware and any skipped configuration. Historical Studio cluster results belong to their original revisions. [Companion guide](../COMPANIONS.md) · [Illustrated product guide](https://imon.com.bd/meshlit/)
