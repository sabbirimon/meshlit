# Meshlit progress and evidence
<!-- meshlit-document-tracking:start -->
Tracking reconciled 2026-11-14: [Plan](PLAN.md) · [Progress](PROGRESS.md) · [Document status](docs/DOCUMENTATION_STATUS.md).
Scope: cross-platform tracking; feature and device gates remain separate. Phase labels in older sections retain their original scope.
<!-- meshlit-document-tracking:end -->

## Paired models preview · 16 December 2026

[Mac and AQUOS R7 evidence](docs/MAC_R7_LINK.md) covers encrypted peer storage, foreground reconnection, independent answers and five verified calculations between a remote Linux host and the R7 through imon.com.bd. For two-model answers, open Settings → Pair devices and remember the same peer on both sides. Model prompts are never automatically replayed.

[Paired preview downloads](https://github.com/sabbirimon/meshlit/releases/tag/peers-2026.12.16) cover Android ARM64 and Intel Mac. Three routing tests loaded Qwen 0.5B and 1.5B together, switched models and reloaded an idle worker. Their highest observed combined worker RSS was 1.85 GiB.

The slower USB experiment matched all 32 tokens at four layers. At 12 and 20 layers the two leading choices flipped at tokens 8 and 27 respectively. Next, compare matched numerical kernels, qualify cellular handoff and test the peer UI on Windows, Linux and Apple silicon.

## Wireless pairing and local AI · 16 December 2026

[Mac and AQUOS R7 tests](docs/MAC_R7_LINK.md) verified direct Wi-Fi, the imon.com.bd gateway, Android local chat and desktop model routing. The native pairing preview checks five HyperL sums and closes the connection. The earlier four-platform desktop release predates pairing.

Earlier live tests covered refused access and expiry. The follow-up above covers retry and a remote peer.

## Desktop packaging and assisted review · 16 December 2026

The desktop router selects one resident model per prompt. Twelve checks passed on Intel Mac, including two real Qwen servers, role selection and switching back without restarting. The optional 0.6B Q4_K_M model passed two local adult romance prompts. This is a smoke test only.

The [desktop release guide](docs/DESKTOP_RELEASE.md) covers four portable targets. [ARTEX review](docs/ARTEX_REPORT_REVIEW.md) now has a local draft and an explicit counts-only HTTPS request. The standalone app supports memory-aware loading of additional GGUF workers and switching the active chat. Mobile and the earlier VSIX have separate capabilities.

Next, measure memory under simultaneous long requests, test a consented staging provider and qualify a lower Linux and Apple silicon runtime baseline. Check the extracted app on every target before promoting the release. Simultaneous model residency does not imply parallel decoding or distributed inference.

## Studio release audit · 14 December 2026

The native host passed 30 Rust tests on Intel macOS. Six Studio-runtime tests passed for Suparagent profile import/export and Mesh-LLM preset routing. Live provider behavior still needs a configured endpoint. These suites exercise separate source paths from the installed extension.

The inspected Studio 2.0.53 Intel Mac VSIX matched the published SHA-256, `b0d9d0b1fc71e5075bcdcbc957eac089b1af218f9cc13dddb2efe69001b77e80`. The package and its activation entry point lack several features present in another Studio source line. Each edition needs its own list of expected features and an installed-package check. Apple silicon and Windows execution remain unverified in this audit. [Preview asset](https://github.com/sabbirimon/meshlit/releases/tag/desktop-review-2026.12.14) · [Acceptance queue](TODO.md)

## Released baseline and remaining evidence

The December preview qualified packaged local chat on Intel Mac and the Android emulator. Studio 2.0.52 exposed 42 distinct controls across five dashboards. All four Mac voices produced audio. Physical Android speech and sustained multi-device decoding remain open. The follow-up desktop preview restores offline ARTEX report review, with search, severity filters, reported verification and counts-only copy. Historical Android candidates and the 2.0.48 Mac package contain the earlier Kotlin implementation. See the [phase-by-phase status and ARTEX audit](docs/architecture/UPGRADE_PLAN.md).


The packaged Studio 2.0.52 extension installed in an isolated editor profile. An extension-host test opened the companion room and Settings and enumerated 42 distinct controls across five dashboards. The installed Rust bridge returned “4” from the local Studio model and passed adult opt-in, wardrobe, scene exit and voice preference checks. Android emulator tests verified a local composer reply and the end-scene flow. Physical Android audio playback still needs device testing.


## Native companion preview · 14 December 2026

Twelve original characters share a Rust companion room, six illustrated backgrounds and a local Qwen chat worker. Room selection, nicknames, care counters, appearance and permission choices persist. Adult human profiles have opt-in romantic scenes with a separate setting and role. The private premise and transcript live in memory. Multi-step composer routines validate their complete scope before changing settings.

Five companion tests, 29 native host unit tests, the console subprocess test and nine crawler service tests passed. The Intel Mac bundle includes Qwen2.5 0.5B. The Android x86_64 NativeActivity launched on an API 34 emulator and rendered the shared workspace. ARM64 handset validation and archived Studio feature parity remain open. See [the guide](docs/COMPANIONS.md).

## Native rewrite audit · 14 December 2026

Public and private native branch tips matched at 77ec9af. The ledger records 54 features removed with the JVM and 38 archived operations. The Rust host reaches three native engines. Graph admission now checks its retained-element budget and both operand indices before allocating output vectors. The Python crawler companion passed nine fixture tests. The native crawl command passed a loopback FastAPI integration check for credentials, exact domain scope and a marked fixture response. The Rust chat client generated a reply using the real bundled Qwen2.5 0.5B GGUF. The Android rewrite remains open.

## Optional upstream integrations — 2026-11-14

[Suparagent and Mesh-LLM](docs/SUPARAGENT_AND_MESH_LLM.md) have explicit ownership:
Suparagent belongs to Meshlit's bot companions; Mesh-LLM is an optional HyperL
API backend and an independent direct Studio model connection. The updated Intel
Mac QA package passed scoped native General Chat/model-dialog/bot-export checks;
236 extension tests passed. It is ad-hoc signed, not notarized.

The actual Suparagent frontend/backend runs on loopback, and authenticated
synthetic import/export passed. Its clean workspace requires first-owner setup;
no password is preassigned and tools/browser/host execution remain off. Optional
local speech dependencies are unavailable on this Intel build. Mesh native hosting
is blocked by absent official Intel macOS runtime assets; its real unavailable
catalog error was verified. No Samsung is currently connected for retesting.

Pending: live model/task execution through these integrations, private peer
admission, physical sharding/recovery and Intel/AMD or Android Mesh hosting.
Skippy stages, KV tiers and expert streaming remain HyperL evaluation work;
routines, memory and approval inbox integration remain Meshlit companion work.
Health/catalog/UI checks do not establish inference or sharding readiness.
Native companion Save/Check passed; default-browser handoff is blocked by the user's
Safari Browser Guard warning. Independent in-app browsing reached owner setup.
Browser-security diagnosis remains open. The updated native companion page fits
at the checked 3508-pixel width and no longer shows the spurious Unknown companion
message. Narrow-window layout qualification remains pending.

## HyperL engine priority — 2026-11-06

The owner moved the custom model engine into standalone HyperL; Studio will be
its application client. [Engine plan](docs/STUDIO_HYPERL_ENGINE_PLAN_2026-11-06.md)
separates specialist-model routing, native MoE expert paging, layer sharding and
cloud API calls. Plan-first, bounded implementation and focused tests take priority
to conserve credits. Agreement onboarding is explicitly deferred until engine work.

HyperL's first increment extends its existing residency planner with exact total/
active expert metadata, shared/router weights and cache accounting. All experts
remain counted; this does not execute expert paging. Standalone checks: 13 focused,
84 Python passed / 5 optional JAX skipped, Gradle distribution build successful,
5 native tests passed. Existing HyperL native CPU/RPC model evidence is separate.

Studio now has compact SVG navigation, a native Studio menu and source support for
a second desktop-only Qwen3-4B Q4_K_M reasoning model. The verified artifact is
2,497,280,256 bytes; Qwen2.5-1.5B stays the default. Integration checks: 225 Node,
46 packaged Python, 17 focused desktop backend tests passed. Native Qwen3 loaded
and answered 2+2 correctly after idle build daemons released memory; preserve the
memory admission guard. Native Thinking off returned 4 for 2+2; Thinking on returned 8 for 3+5;
Stop closed a further active request. Package provenance/launch evidence is
recorded separately. No Android model/default change.

An isolated AMD560X prototype passed 11 numerical cases and produced the same
short text as CPU with 4/29 layers on GPU. It was slower (0.75 versus 11.23 decode
tokens/s in that short probe), so it is not promoted into the app. See
[hardware evidence](docs/desktop/evidence/studio-amd560x-partial-offload-20261106.json).
Actual tiered MoE inference, efficient GPU kernels and the new Studio→HyperL client
remain pending; no general throughput or production claim is made.

Obsolete QA bundles, an old QA DMG, the abandoned Qwen3.5 partial and regenerable
Android intermediates were removed. Current/rollback builds, verified models,
final APKs/reports and user data were preserved. APFS shared blocks/snapshots mean
logical deleted bytes do not equal immediately reclaimed space; use the
[cleanup record](docs/desktop/evidence/build-storage-cleanup-20261106.json).

## Verified delivery checkpoint — 2026-11-06

Bots is a primary General Chat sidebar destination. The dashboard creates and
edits reusable bot profiles, assigns local or saved cloud/device/cluster model
connections, and opens per-bot Details in a separate native window. Starting
chat from detached Details keeps that chat in the detached window; General Chat
remains open. Details shows actual model/source, instructions, capabilities and
links to workspace agents, teams, companions, connectors and permissions.
Native window creation and chat placement passed. Saved notification handling
was corrected so it cannot block subsequent bot actions.

Management groups models, devices/clusters, network, health, credentials, SSH
and usage. All 36 Settings destinations are registered; ten main pages passed
native navigation checks. Credential controls and reviewed built-in/system
Terminal SSH handoff have contract coverage; live key rotation and SSH login
are not claimed. The native bundled Qwen reply correctly identified local
Qwen2.5 inference. Copy and Markdown export passed using a synthetic chat.

Final extension suite: **221 passed**. Android V1/V2 settings tests passed
(seven each), both debug variants assembled and both lint tasks passed. The final
APK rebuild passed with the synchronized offline manual verified in all six APKs. Samsung
UI acceptance remains blocked by its locked/off screen; no data was replaced.
This is a development candidate, not a production/notarized release. Native
voice playback, hosted media, persistent browser bots, training/RL, hardware-
bound full-app lock, iOS and HarmonyOS qualification remain open.

[Native evidence](docs/desktop/evidence/studio-chat-settings-native-20261106.json) ·
[Current feature matrix](docs/CHAT_STUDIO_REQUEST_RECONCILIATION_2026-11-06.md).

## Requests reconciled and integration checkpoint — 2026-11-06

Reviewed archived requests/plans, older Android request audit, desktop and LTS
plans, media routing, local-behavior/training notes, and all Android settings
categories. The [reconciliation matrix](docs/CHAT_STUDIO_REQUEST_RECONCILIATION_2026-11-06.md)
retains old gaps and records personalities, voice/translation, image/video/sound,
message actions, visible bots and evaluation-based improvement as separate work.

Personality preferences and native macOS read-aloud now have modules with four
and eight contract tests respectively. Live natural/translation preferences use
OpenLive's supported settings; seven related tests passed. Main Chat integration
and native package navigation tests passed. No human-audio, hosted media-generation,
persistent cloud-bot or actual reinforcement-learning result is claimed.

An isolated live Qwen test passed local identity, rejection of the Anthropic
claim and arithmetic with session-only usage and no created vault. The owner
subsequently reproduced the false identity in the still-running old preview;
that delivery defect stays open until the updated package is tested and launched.
[Live test evidence](docs/desktop/evidence/studio-passwordless-local-identity-20261106.json).

## Chat access, project controls, and model identity — 2026-11-06

- Local chat now defaults to passwordless, in-memory session usage with no usage
  history written to disk. Protected hosted/remote accounting and credentials
  remain separate. LLM settings can require local-chat unlock on the next launch.
- Project setup has two choices: Local workspace or Protected workspace, followed
  by a saved project action preset: Ask each action, Auto workspace reads, or
  Autonomous workspace edits. Autonomous edits remain bounded and unsaved for
  review; these presets do not grant shell, device, MCP, or provider access.
- The sidebar's Chat settings group exposes Models & modes, LLM & reasoning,
  Tools & permissions, model/gateway setup, connectors, devices, memory, and
  Protected Usage. Models includes provider dashboards. The composer shows its
  actual selected model/source, supported reasoning, mode, and tool permissions.
- Optional app-access task grants bind the exact app, model, human task, and
  chat for at most 25 snapshots/actions or 10 minutes. Stop/completion revokes
  the grant. macOS Accessibility approval remains required; actual native
  actions have not been requalified in this increment.
- A screenshot showed local Qwen claiming an Anthropic identity. The running
  process was confirmed as the pinned Qwen GGUF in offline mode. Chat now
  receives model identity from the local load result, or configured remote
  model/source with explicit upstream uncertainty. Fifteen host tests passed.
  The isolated and final packaged local identity tests passed. No replies are rewritten.

Native screenshots verified the dedicated main-shell layout. Final candidate
startup, window separation, settings and integrity checks subsequently passed.
This checkpoint supersedes earlier mandatory-local-unlock wording below.

## Separate main-window shell correction — 2026-11-06

The earlier General Chat opened inside the IDE frame. Its separate-project
window test passed, but that did not satisfy the requested main application UI.
Current source adds a full-width empty-window shell with Chat, Workspaces,
Models, and LLM settings; Usage and Settings stay at the bottom. Collapsed
Studio tools exposes agents, bots, devices/clusters, MCP, and resource controls.
Dedicated Models, Workspaces, and LLM settings pages reuse existing backend and
settings routes. The conversation list selects actual open transient sessions.
Opening a project requests a separate native IDE window with its own chat and
agent sessions; it does not replace the main window.

The package now refreshes the existing workbench integrity checksums after
branding and startup changes. Integrity verification remains enabled. Source
validation passed five shell tests, five main-page tests, and nine packaging
tests at that checkpoint. Native screenshots subsequently verified the shell;
final candidate native qualification subsequently passed. Local unlock behavior was then
updated as recorded above. The Mac's protected-storage limitation remains.
This entry supersedes the earlier UI-completion wording below.

## Studio chat and cluster routing — 2026-11-06

- The original Studio chat path added a timestamp and coding instructions via
  the agent SDK. General Chat now sends standard role messages and the
  original user text through the usage-gated completion path. A local
  comparison with the same Qwen2.5 1.5B Q4_K_M file produced a normal greeting
  for `hello` and the correct answer to `2 plus 2` in both direct Studio and
  an isolated Ollama instance. Captured Studio requests contained zero agent
  tool definitions or injected timestamps.
- The redesigned General Chat exposes Models and LLM settings in the Studio theme and groups
  saved provider, device, and LAN or remote coordinator choices. The picker
  also opens workspace agents, teams, bots, reviewed MCP connectors, and device
  checks. The packaged app kept Chat open while opening a separate IDE, then
  cold-launched into General Chat with a prior IDE window in its saved state.
  Live account and every provider-route acceptance remain open.
- Studio's backend sent a real request to a loopback coordinator and returned
  `2 plus 2 equals 4.` The pinned native runtime logged layer buffers on two
  CPU RPC workers, all on one Mac, and the encrypted Studio ledger recorded
  one request. A separate physical USB test sent a Studio JVM completion to a
  coordinator using a Mac CPU worker and Samsung Galaxy A20s SM-A207F ARM64
  CPU worker. The Qwen2.5 0.5B Q4_K_M model assigned layers 0–19 to the Mac
  and 20–24 to the Samsung. The phone held a 176.13 MiB model buffer and its
  worker CPU ticks rose from 135 to 355 during inference. Studio received
  `4` and recorded one Usage request. The test removed the scoped USB forward
  and temporary APK worker fixture and left the installed app and permissions
  unchanged. Managed pairing, the IDE UI, TLS, and an oversized model were
  outside this run. [Physical USB evidence](docs/desktop/evidence/studio-mac-samsung-usb-native-20261106.json) ·
  [Earlier development WAN evidence](docs/desktop/evidence/mixed-mac-samsung-wan-native-20261103.json).
- The current Mac returned `Keychain Not Found`. The QA package uses volatile
  editor secret storage and manual session unlock. Remembered unlock and
  persistent encrypted workspace review and project memory require a
  protected-storage build. The passphrase-encrypted Usage ledger persists
  separately. The native test stored an isolated editor secret for the running
  session and found no persisted key after quitting.

## Chat-first Studio — 2026-11-06

- Empty windows default to General Chat. Welcome and Editor are also available
  under Startup View. The sidebar separates open chats, workspaces, workspace
  agent sessions and reusable bots. The native editor is available from Open IDE.
- First-time setup asks the owner to choose and confirm a usage passphrase.
  The macOS remember option uses SecretStorage after a successful unlock.
  The owner can remove the saved unlock from Usage or Settings.
- The signed Intel QA copy opened General Chat in one editor group, opened
  Welcome, and returned to the same chat. The bundled backend and model
  started successfully. The extension and SDK suites passed 119 and 24 tests.
  The remember tests used a fixture secret store and no owner's vault.

## Release hardening and remaining acceptance — 2026-11-05

- Android replicas can bind an explicitly configured private IPv4 address and
  use exact device certificate pins. The default listener remains loopback.
  A real TLS socket test confirmed wrong-pin rejection before HTTP credentials,
  a signed ownership transfer with one replica down, and rejection of stale
  writes by the original coordinator. This was one host with three endpoints.
- Android's foreground Bot inbox verifies a timestamp and HMAC before storing
  a bounded encrypted queue. Real HTTP tests cover origin rejection, stale and
  conflicting events, deduplication, revocation and a failed durable write.
  Reviewed messages can become idempotent local drafts. The receiver does not
  automatically dispatch a model or tool request.
- Live camera observations reuse one on-device vision process for sequential
  frames. The camera is unbound when the screen pauses. A native Intel Mac test
  with the pinned [SmolVLM Q8 pair](https://huggingface.co/ggml-org/SmolVLM-256M-Instruct-GGUF/tree/b9e4379657e1450d04d02eec8e345667265b0a00)
  correctly distinguished a square and a circle in the same process. A
  wired-headset interrupt option uses verified microphone routing and discards
  its trigger samples. Physical camera and headset acceptance remain open.
- Studio can save one encrypted last-turn review per workspace and reopen it
  within seven days. Undo opens an inverse diff and checks the exact editor
  version and contents before applying. The extension suite passed 115 tests.

The portable Intel Studio QA app bundles the pinned Code OSS and SDK, Java,
OpenSSL and model resources. The DMG mounted read-only and its bundled app
passed deep signature verification. The packaged runtime produced two real
local replies, restored usage and budget after restart and used zero provider
requests. The workbench launched and registered its changes and undo commands.
The locked Mac prevented the remaining visual UI checks. The bundle is ad-hoc
signed and macOS Gatekeeper rejected it for normal distribution.

The broad Android and JVM run reported 1,506 passing tests, one skipped
physical SSH fixture, and zero lint errors across both debug flavors.
Observability and SSH added 20 passing tests and one skipped live SSH fixture.
The Studio extension, SDK and crawler suites passed 115, 23 and 9 tests
respectively. Three Android 35 x86_64 emulator tests passed. The inbox test
exercised signed intake, deduplication, draft review and closure of the
listening socket. The other tests exercised reply rendering and persisted
Chat / Agent mode and tool selections. The settings test used a preconfigured
installation with the first-run prompts already dismissed.

The optimized Android V2 APKs passed R8 and release lint. An x86_64 copy
signed with a disposable QA key installed and cold-launched on the emulator.
The build artifacts are unsigned. Production signing and physical ARM64,
camera, headset, replica and live-provider acceptance remain open.

## One-time Android worker-loss reload — 2026-11-05

Layer pipeline has an owner-only, per-launch reload option. When the native
coordinator exits, Meshlit checks the same model and approved group, verifies
fresh worker identities and capacity, and attempts one replacement placement
if a previously assigned worker is unreachable. Stop cancels recovery. A stale
attempt cannot replace a newer model. The interrupted request is left for the
user to resend, and any partial reply stays out of future prompts.

On one Intel Mac, separate native loopback processes ran the bundled Qwen2.5
0.5B GGUF with coordinator CPU layers and two RPC workers. The answer was
`4`. Stopping one worker caused the coordinator to exit with SIGABRT on the
next request. A fresh coordinator with the surviving RPC worker allocated
244.33 MiB remotely and returned `6` to a new question. The test drove the
native processes directly. ADB listed no phone, so Android orchestration,
automatic takeover by another coordinator and live model context transfer
remain separate gates. Both Android debug APKs and lints passed. The two app
flavors and core inference passed 1,069 unit tests.
[Workflow and limits](docs/layer-pipeline-and-recovery.md#reload-an-android-coordinator-after-worker-loss).

## Meshlit continuation — 2026-11-05

The source now includes managed Android coordinator CPU placement, explicit
replica-backed conversation recovery, approved hosted web search, custom agent
profiles and reviewed bot requests, offline photo analysis, transcript review,
and Studio workspace changes and file actions. Both Android debug flavors and
the V2 instrumentation APK assembled. Both lints passed. The two app flavors,
shared inference, federation and desktop engine passed 1,142 unit tests in total.
All 112 Studio extension tests passed. The updated extension also passed a native
Git diff and right-click review test.
[Workflows and evidence boundaries](docs/AGENT_CHAT_CHECKPOINT_2026-10-31.md#meshlit-continuation--2026-11-05).

## Explicit Android Chat / Agent continuation — 2026-11-04

Implemented saved per-conversation Chat / Agent choices, replacing English-keyword
activation. Selected groups alone cannot run chat tools; old chats default to Chat.
Settings and the composer expose the mode, final tool removal returns to Chat, and
device connection cards respect it. Existing grants and session-only exact-call
approval remain independent. Android unit tests, debug builds and lint subsequently
passed at the managed recovery checkpoint. Physical mode and tool acceptance
remain open.
[Details and next gates](docs/AGENT_CHAT_CHECKPOINT_2026-10-31.md).


## Native WAN execution and illustrated manual — 2026-11-03

Real Mac Metal/CPU plus Samsung CPU layer execution passed over Tailscale with the phone on LTE and Wi-Fi disabled: 19 local assigned layers plus six remote layers returned `4`, with a 186.51 MiB phone model buffer and observed native RSS/CPU growth. Setup took 84.406 s and the request 29.011 s; no fair speedup or oversized-model claim. Controlled mid-generation TLS loss failed the run and exited the coordinator; phone memory was released and fresh authenticated capability reads worked, without transparent resume or automatic replay. The exact original firewall policy, worker-off/LAN-only state and temporary credentials were restored. [Physical WAN evidence](docs/desktop/evidence/mixed-mac-samsung-wan-native-20261103.json).

The [illustrated guide](docs/visual-guide.html) has 20 chapters, seven labeled original screenshots and four vector graphics, with a 22-page PDF under output/pdf. Modern Guide and tutorial plus the legacy V1/V2 manual link to the full offline manual. Only embedded PNG data resources are allowed by its viewer; scripts, network and file loads stay blocked. Both final Android builds and lints passed (zero errors/fatal; 415 warnings per flavor), all six APKs contain the identical offline manual, and the V2 arm64 update installed on Samsung with the existing draft preserved. The physical viewer passed contents navigation, Find, embedded PNG and inline-vector display. All 97 Studio extension tests passed, and the development Hosts candidate was refreshed and signed. A separately observed scroll-opening-drawer defect is owned by the coordinated UI chat for its subsequent package. [Manual verification](docs/desktop/evidence/manual-final-install-20261103.json). Their source tests and physical acceptance are tracked separately; no commit, push or release was made.

## Tailscale physical setup — 2026-11-02

The official 1.104.4 clients are installed on the Intel Mac and Samsung; vendor hashes and signatures were verified. Both owner-enrolled clients connected and the physical LTE tunnel passed five warmed direct probes, median 57 ms. Native service execution was qualified on November 3 as described above; Web/API enrollment and cross-owner testing remain separate. No auth key, exit node, subnet route or public Funnel was created. [Setup scope and evidence](docs/TAILSCALE_AND_VPN.md#physical-setup-checkpoint--2026-11-02).

## Supplied Samsung public-IP WAN retest — 2026-11-02

The owner resumed WAN testing with supplied public IPv4/IPv6 addresses. With the real phone TLS bridge listening, the exact phone certificate verified through USB; the unchanged HTTP port rules returned 403. Public IPv4 timed out at TCP connect (5.01 s), and the phone's matching global IPv6 returned EHOSTUNREACH before TLS. Direct WAN pairing therefore did not pass. The phone's IPv4 service-continuity interface was not the supplied public IPv4; the precise upstream ingress restriction is unproven. Original endpoint and bridge-off state were restored, no firewall/enrollment/model/keyboard policy changed, and Accessibility remained connected. [Live evidence and cleanup](docs/desktop/evidence/samsung-public-ip-wan-20261102.json).

## Ollama/LM Studio, chat following and physical mixed execution — 2026-11-02

Added named Ollama and LM Studio connections to Android and Studio using the existing compatible-provider catalog, credentials and request paths. Android connects to a configured desktop/server; RunAnywhere and the existing Native llama.cpp CPU option remain the on-phone runtimes. Current LM Studio hosting excludes this Intel Mac, while Ollama supports Intel CPU inference. No new runtime or model download is triggered by the presets. The [platform plan](docs/LOCAL_INFERENCE_HOSTS_2026-11-02.md) records official sources, host/cloud execution boundaries and remaining acceptance.

The installed Ollama 0.40.13 passed real buffered and streamed requests in an isolated, cloud-disabled instance using the existing bundled GGUF. Samsung's actual compatible client then read its catalog and generated the correct answer with reported usage through explicit USB loopback forwarding. The production chat-follow helper passed long streamed text, viewport resize, manual history and Latest-resume checks on Samsung (2 tests total). Both initial APK builds/unit/lint gates passed; subsequent agent-example changes have separate final qualification owned by the coordinated backend chat. [Physical UI/host evidence](docs/desktop/evidence/samsung-chat-follow-ollama-20261102.json).

A genuine native completion now split layers across the Mac's local Metal/CPU scheduler and Samsung CPU/RAM through certificate-pinned authenticated TLS over USB. Actual per-device buffers, Metal operations, phone CPU/RSS changes and returned token IDs are retained. This qualifies the tested mixed topology, with unsupported Radeon operations on the local CPU. It does not prove WAN, arbitrary shared RAM, private VRAM pooling, oversized models, faster execution or a managed Studio/HyperL mixed adapter. [Native topology and limits](docs/MIXED_NATIVE_EXECUTION_2026-11-02.md).

Direct enrollment to Samsung's mobile IPv6 failed with NoRouteToHostException from the Mac; the later Tailscale native WAN proof is recorded above. Pending-enrollment denial, OBSERVE-only status/resources and mutation rejection passed through USB; these Web/API results remain USB qualification. The portable Studio Hosts development candidate is signed and self-contained, with native desktop visual acceptance still blocked by unavailable native computer-use access. The earlier backend checks passed and its candidate was refreshed; latest connection/manual/UI packaging and final checks are tracked in the current checkpoint. No commit, push or release was made.

## CPU, teams, connected capabilities and UX continuation — 2026-11-02

The working tree adds shared adaptive CPU/headroom policy, separate Overdrive and Overdrive+ overrides/warnings, live Android/Studio resource dashboards, scoped device observations/sensors, bounded user-directed/supervised agent teams, the attributed Agency role catalog, original OpenViking/Google Artemis service adapters, and Strata-compatible model-provider setup. Chat now opens during model preparation and retains unsent drafts. Retired modem/wallet/lab entry points and unused role bodies are pruned while preserving owner data.

Samsung's unlocked SDK sweep measured 1/2/3/4/6/8 hints; six was fastest for the short request (median 1.737 s versus 2.206 s at eight). Performance/six is now saved on this phone. A separate native six-worker load-policy test passed five actual 16-token generations (median 1.867 s, native-reported median 10.58 tokens/s), cancellation and recovery. Those are distinct backend measurements. Full raw profiles and limits are in [verification](docs/VERIFICATION_2026-11-02.md).

Both final app unit suites passed 311 tests each; both APKs built and both lints passed with zero errors (410 warnings, 19 hints). Shared/core/desktop suites and Studio's 90 Node plus 21 final packaged-Python tests passed. The portable Intel Mac candidate passed signature/runtime verification and real three-role local team runs at contexts 1024 and 4096, including a cold 4096 start. Final Samsung dashboard/mode/draft checks, all 12 HyperL recipes (including 8192 elements), native generation/cancellation/recovery and editor/settings/permission navigation passed. Actual native child CPU/RSS/thread readings were observed. Temporary phone startup/awake preferences and desktop test policy values were restored. See the [final artifact and scope manifest](docs/desktop/evidence/multicore-20261102/final-verification.json).

The [connected-capability review](docs/CONNECTED_CAPABILITIES_2026-11-02.md), [UX acceptance](docs/UX_REVIEW_2026-11-02.md) and [multi-device gates](docs/MULTIDEVICE_TEAM_BUILD_2026-11-02.md) distinguish implementation from live proof. WAN testing is deferred by the owner. Optional OpenViking/Artemis/Strata services are unconfigured; distributed HyperL tensors/RAM/GPU, live fleet reconciliation and multi-device allocation remain unfinished. No new commit, push or release was performed.

## Agent and provider continuation — 2026-10-31

Source checkpoint: managed-agent access, task presets, tool-count/template/parser fixes, real source/activity UI and Android OmniRoute dashboard/model discovery. Final tests/build/lint and Samsung/API qualification are tracked in [the agent checkpoint](docs/AGENT_CHAT_CHECKPOINT_2026-10-31.md).


## Open resource network checkpoint — 2026-10-31

Source improvements cover model/shard admission, native launch limits/freshness,
pairing/replay, fair bounded dispatch, external-client limits/catalog, Studio
inspection, replica path routing/read fallback, integrity/refetch/resume,
new-load health caps and optional delegated prompt protection. The full inclusive
local/WAN/multicarrier/commerce direction and remaining failover/settlement gates
are saved in [the plan](docs/OPEN_RESOURCE_NETWORK.md). Current checks, exact limits
and continuation commands are in [the checkpoint](docs/RESOURCE_NETWORK_PROGRESS_2026-10-31.md).
1,192 source/contract/socket tests and both final Android debug assemblies passed.
The new V2 ARM64 APK installed on Samsung SM-A207F with data preserved; package
version and update time verified. Exact hash and scope are in the checkpoint evidence. No universal device support, antivirus, paid marketplace
or automatic distributed model recovery is claimed.


## Saved desktop/Android integration checkpoint — 2026-10-31

Source checkpoint saved at the owner's low-credit request: desktop companion
integrations, encrypted project notes/context preview, grouped boxed settings,
Android live-voice diagnostics/UI, persistence and tool-selection fixes, agent
memory consent, engine/HyperL consistency and hook cancellation/revocation.
Final checks: 538 Android unit tests; 78 desktop passed/1 physical SSH skipped;
71 workbench tests. Both final Android source variants compile; V2 test APK assembles.
Full current-source APK/lint, portable desktop installation and actual human live
voice remain open. Upstream advisories are unresolved; no security clearance claimed.
[Checkpoint and next gates](docs/CHECKPOINT_2026-10-31.md) ·
[Plan](docs/DESKTOP_EVOLUTION_PLAN.md) · [Manual](docs/USER_MANUAL.md) ·
[Smaller-model repair guide, including mobile](docs/SMALL_MODEL_MAINTENANCE_GUIDE.md).


## Natural and free voice options — 2026-10-31

Added Android adapters for OpenLive Kokoro/Pocket and ElevenLabs, actual voice
discovery, saved selection, previews and local speech speed. Kokoro/Pocket run
on the approved host; native Android execution of those engines is not claimed.
ElevenLabs free-tier-only defaults on, checks the reported account tier/allowance
before synthesis and blocks paid/unknown/exhausted accounts. It is not a provider
billing cap; there is no automatic paid fallback. Credential/profile validity is
rechecked at every HTTP dispatch. Studio has real local speech previews and Stop.
Both host engines generated finite real speech and Studio previews. 802 core/app
tests passed (298 core; 252 per app flavor). ElevenLabs live account verification
requires the owner's key; none was requested in chat or used. Samsung SM-A207F/API30 playback qualification passed for both engines over the
owner USB tunnel. Both APK variants assembled; full app lints passed with zero
errors (399 warnings/19 hints each). The final V2 ARM64 debug APK was installed
without clearing app data. All 37 Studio tests and the pinned development-launcher
smoke check pass. Test services and the temporary USB reverse mapping were stopped.
[Evidence](docs/desktop/evidence/natural-voices-20261031.json). See [setup and model terms](docs/NATURAL_VOICES.md).


## Voice and vision tuning — 2026-10-30

Studio now has an optional OpenLive runtime/tuning dashboard with owned loopback
process start/stop, source selection, provider discovery and real model/vision
settings read/save. Local compatible servers and upstream provider configuration
are supported through OpenLive. Polling preserves failures; startup checks the
agent health contract; settings reads are bounded and qualification uses isolated
data. All 36 Studio extension tests pass. The real pinned companion installed on
Intel macOS with Node 24.18.0 and passed eight runtime checks, including settings
persistence after restart and shutdown of both services. See
[setup and remaining gates](docs/VOICE_AND_VISION.md) and
[runtime evidence](docs/desktop/evidence/openlive-20261030.json).

Android has persisted native voice tuning: PCM threshold/pause and Android TTS
speed/pitch. Defaults retain previous behavior, imported values are validated,
and capture stays capped at 30 seconds. The offline guide is synchronized. Review
fixed native cleanup failure reporting/admission, independent voice preview,
cancellation handling, SDK float-PCM playback and standalone playback Stop ownership.
Cleanup remains non-cancellable. All 797 changed-core/app tests passed (293
core-inference; 252 per app flavor), including Stop/replacement races and invalid
synthesis input admission before opening Android audio. Both debug APK variants
and the device-test APK assembled. Both full app lints passed with zero errors
(399 warnings and 19 hints each); changed core lint passed.

Both final V2 Samsung SM-A207F/API30 instrumented tests passed: real Whisper
recognition, Piper synthesis and AudioTrack playback, a real local LLM response
with both speech models loaded, and two microphone capture/cancel/reopen cycles
(100 PCM callbacks). No live speech crossed the detector threshold in the
microphone check; it proves capture lifecycle, not human recognition quality.
Microphone PCM was not saved or sent online. A real 2.875-second Piper sample
was exported separately. Both final ARM64 debug APK signatures, source-marker
presence and SHA-256 values are in the
[Android voice evidence](docs/desktop/evidence/voice-android-20261030.json).
Physical OpenLive audio/vision, live human conversation, acoustic barge-in,
OpenLive embedding on Android, unified usage and optional Pipecat/HF adapters
remain open. No hosted generation or camera capture was performed.

## AFK qualification, managed gateways and IDE usage — 2026-10-30

Implemented separate managed OmniRoute/FreeLLMAPI lifecycle controls in the Code
OSS development app, opening the real upstream dashboards in Meshlit. Reviewed
local runtime manifests, private persistent state, loopback listeners, scrubbed
credential environments, occupied-port rejection and owned-child shutdown replace
manual service startup on this development Mac. Portable runtime redistribution
and platform installers remain open; this is not a claim of bundled gateways on
Android or every desktop release. Gateway owner setup and provider credentials
remain human actions.

Usage is now a full encrypted-ledger history/budget page, with known token totals,
unknown counts, status/model filtering, per-currency spent/reserved estimates and
persistent free-only/monthly/per-request policy. Existing admission blocks opaque
gateways under spending budgets. Budgets are local estimates, not billing caps.
Unlock errors reach the chat and usage UI; broken backend pipes clean pending RPCs.

Real disposable-ledger validation on Intel macOS produced two independent SDK
chat replies through the bundled Qwen model, then recovered both usage and budget
policy after a backend restart. Wrong-password and locked-request rejection
passed. No owner vault was opened/reset. Both real gateway runtimes started,
returned 401 for unauthenticated API-key access, and released their listeners on
Stop; no accounts or provider requests were created.

Samsung tests found a repeated bundled-model load being charged against remaining
RAM after startup had already loaded it. Same-ready-SDK-model loads now reuse the
existing model, with gates and different-model memory admission retained. Settings
navigation selectors were updated to current labels and tests restore the owner's
Advanced preference. Physical results and build status are recorded in the
[evidence](docs/desktop/evidence/studio-afk-20261030.json).

Validation: 32 extension tests and eight SDK-host tests passed; desktop had 75
cases, one existing skip, zero failures. Both Android variants assembled and
passed lint. The Samsung produced a real bundled Qwen reply and reused the
already-loaded model; native token counters remained unknown. Harness navigation,
encrypted usage/credential mutation and native HyperL also passed. The final
interactive Settings navigation retest is blocked by the Samsung lock screen
(keyguard showing, not occluded); the startup wait and current-label fixes compiled.

Native Mac computer-use inspection repeatedly timed out. Updated development
files are staged for the next reload; new native Usage/gateway UI interaction is
not claimed tested. Remaining gates include owner's existing vault unlock,
provider account setup/live qualification, portable gateway packages, full mobile
IDE/operator parity and mixed-device cluster acceptance. Existing roadmap items
remain open; this checkpoint does not complete the entire product backlog.

## Default local chat and charcoal layout follow-up — 2026-10-30

The bundled Qwen model now loads automatically when a local Studio chat opens,
independently of the encrypted usage ledger. The real native UI reported Qwen2.5
1.5B Instruct Q4_K_M ready on this Intel Mac; no generation or provider request
was made. Remote routes never silently substitute for a missing local engine.
Loading failure has an explicit retry action. A ready model does not unlock the
ledger or bypass paid-route/budget checks.

Chat now shows an actionable Unlock chat state before a request can be sent,
retains drafts when blocked, aligns user messages right and reuses the chat editor
group instead of making another split for every conversation. Meshlit Dark uses
neutral charcoal surfaces, quiet borders and blue accents, including its no-folder
status bar; syntax colors inherit the bundled Code OSS Dark Modern theme. The
conversation has a centered width and a compact composer.

Validation: 21 JS cases and four SDK transport/load-contract cases passed. Desktop
72 cases, one existing skip, zero failures; jar build passed with configuration
cache disabled (generateStudioIdentity is not cache-compatible). Previous Android
builds and both lints also finished successfully. The native default model loaded,
but a chat reply remains unqualified until the owner unlocks the existing usage
ledger. No password reset, provider login or online generation was performed.


## Composer, model routes and device access — 2026-10-30

Studio now exposes Chat, Plan, Edit / Build and Autopilot directly in each chat
composer, alongside the selected model and API endpoint. Enter sends; Shift+Enter
adds a newline; IME composition does not submit. Buttons use compact workbench
styling with a round send control. The + menu opens model setup, provider pages,
MCP connections, workspace selection and Usage unlock. The review-policy control
explains actual tool/diff approval; it does not offer an unimplemented Full access
setting. Build currently means reviewed edits, not autonomous terminal builds.

Changing mode/model before a first request updates that session. After it has
started, selection opens an independent chat, retaining the old history/permissions.
Per-provider cached catalogs are selectable from the model picker. In the native
Mac UI, the picker opened and selected the bundled model, all four modes were
visible, and Plan without a local folder displayed the workspace requirement.
18 JavaScript cases passed, including runtime mode/route wiring, concurrent chat
creation, keyboard behavior, endpoint/cost labels and approval contracts. No model
request was sent during this qualification.

Separate OmniRoute, FreeLLMAPI and Hugging Face pages now expose catalog filters
and integrated dashboard navigation. Dashboard authentication does not configure
Meshlit's API connection. Catalog metadata is not proof of account access, usable
credits, free fallback, or generation. Bundled OmniRoute/FreeLLMAPI runtime packaging
is still in preparation; the npm artifact/pinned source are cached outside Git,
not shipped or running. Hugging Face remains a hosted account dashboard; official
huggingface.js hub/inference/gguf modules are candidates, not bundled integrations.

Source includes device-local/remote/group/cluster connection labels, the Studio
API/protocol directory, and a scoped native Mac app-access helper. Mac access is
off until the owner grants its separate Accessibility permission and chooses apps;
no real external-app action is qualified. Android shows the existing service's
connection state and opens its Accessibility settings. Group labels do not create
model sharding. Core-inference tests passed (289 cases); both APK assembly tasks completed.
Android lint remains running at this progress checkpoint, so no fresh Android
qualification or release is claimed.

Samsung SM-A207F/Android 11 passed the Harness connection/navigation instrumentation
with no model calls; its first screenshot showed a blank WebView despite DOM
success. A compositor-wait capture is added but visual requalification remains open.
Mac native Harness rendered its real workspace, settings and custom model API form.
No account login or provider call was completed. See the dated evidence files.

Remaining: bundled gateway lifecycle and authenticated account qualification,
physical Android visual recheck, enabled app-access device proof, provider-supported
reasoning controls, attachments/voice, task/terminal execution policy and complete
installer/mobile UI parity. These are not implied by the new composer.


## DeepSeek Harness hosted workspace — 2026-10-30

Implemented an optional connection to the real upstream Harness workspace inside
Studio's integrated browser and both Android flavors. Android has Settings,
Tools and automation, and Code workspace entry points; Studio has a rail/command
entry. Connector settings persist clean host addresses, never launch tokens. Remote connections
require HTTPS; literal loopback HTTP is supported for local hosts/tunnels.
Android exposes no native JS/device bridge and refuses certificate bypass.

The pinned Node host uses a separate private home, read-only initial permissions,
no inherited provider keys, and disables official-model session-log contribution
and session/product telemetry. Real Intel Mac host startup, cookie login, 401
without authentication and foreign-origin API rejection passed with zero model
requests. Adapter/launcher tests and Android build results are recorded in
[the evidence](docs/desktop/evidence/deepseek-harness-20261030.json).

This is a hosted-workspace integration, not a native Android Harness runtime or
shared Meshlit agent engine. Harness owns its model bills, tools, approvals and
jobs; disconnect is not Stop or logout. Shared model/usage admission, paired
operations, native phone task controls and physical/TLS/provider qualification
remain open in the [H1–H5 plan](docs/architecture/deepseek-harness.md).
No paid API call, device enrollment, VPN change or release publication was made.

## Device runtime and HyperL first implementation — 2026-10-29

The private [runtime feature branch](https://github.com/sabbirimon/meshlit-inference/tree/feat/worker-admission)
now contains a bounded capability codec and local worker-admission library: 23 JVM
contract tests pass. It checks exact backend/build/model identity, atomic memory
credits, headroom, expiry, ownership, revocation and authority epochs. Cancellation
retains running-job credits until native cleanup is confirmed. This library is not
yet wired into authenticated workers or the Studio/Android UI.

Standalone [HyperL native liveness](https://github.com/sabbirimon/HyperL/commit/69d2ad8)
releases intermediates after last use while preserving ABI, numerical rules and
conservative admission. Four Release CTest cases, three sanitizer CPU cases and
500 before/after bitwise/status comparisons pass. A controlled chain used 32,768
versus 212,992 bytes of live native buffer payload; this is not overall RSS or a
speed claim. Newly covered changes retain HyperL's separate license and are not
automatically imported into Meshlit's Android port.

Real llama.cpp local/two-RPC-worker generation was rerun on this Mac. Default
kernel settings produced different text; matched reference settings (no repack,
flash attention off) produced identical 32-token output with two-worker placement.
Both results are retained. Existing HyperL two-worker/eight-shard TLS tests also
passed on this host. No phone connected; physical-device, oversized-model, sustained
RSS/latency and production worker integration gates remain open. No paid API calls
or model downloads. See [implementation and evidence](docs/architecture/meshlit-inference-clusters.md).


## Device clusters and HyperL runtime plan — 2026-10-29

Created the private [meshlit-inference](https://github.com/sabbirimon/meshlit-inference)
repository with reviewed architecture, staged acceptance gates and source pins.
Scope includes device-to-device jobs, compatible model layer execution, an optional
HyperL adapter and measured HyperL improvements. DeepInfer is a future supported-host
backend, not a working Mac/Android engine. This delivery is a plan only; no new
cluster/HyperL runtime or performance claim. First gate: reproduce existing native
baselines, then capability admission and one approved pair. See the
[integration record](docs/architecture/meshlit-inference-clusters.md).


## Separate OmniRoute and FreeLLMAPI dashboards — 2026-10-29

The new IDE source now has an explicit per-connection catalog health check:
reachable/authentication/access/rate-limit/service/timeout states, timestamp and
model presence, without generation requests. Three fixture test groups passed.
Gateway upstream-provider health, real account qualification and installer/mobile
delivery remain pending; a successful catalog is not proof that generation works.

Source review confirms distinct desktop apps and authentication flows. Dedicated
service dashboards, per-service free/paid/other filters, installation-aware ports,
login/session isolation and chat selection are planned independently. Current
Compose model search and Code OSS ID-only catalogs do not implement these filters.
FreeLLMAPI desktop defaults to 31415 (may change on conflict); 3001 is the existing
server preset. No matching standard-location app or usual-port listener was found.
No installation, login or paid call was attempted. See the [separate integration
plans and pinned source evidence](docs/desktop/ONLINE_MODELS_AND_CODE_WORKSPACE.md#separate-gateway-integrations-source-review-and-plan-2026-10-29).

## Code OSS development integration and mobile follow-up — 2026-10-27

The development workbench now contains a Meshlit extension with Home/navigation,
independent chat panels, model connections, a configured MCP directory, and
Chat/Plan/Edit/Autopilot sessions through the actual Antigravity native runtime.
Native workbench validation opened Home plus two chats, a real JavaScript editor,
and the built-in Git extension; the terminal command exists (shell execution was
not part of that check). One earlier real bundled-local inference completed with
165 reported input and 6 output tokens; external provider accounts remain untested.
SDK transport/Stop and MCP approval/denial tests use synthetic model fixtures.

The Kotlin stdio broker reuses the durable usage vault and budget admission.
Provider keys use editor SecretStorage; the macOS Keychain request is separate
from Meshlit's usage-vault passphrase. Helper executable/name mismatch caused an
initial launch crash and is corrected. Packaging now consistently sets Meshlit
helper names, identifiers, icon and URL handler. Development signing is ad-hoc:
Keychain access may still need approval after rebuilds. A stable Apple developer
signing identity and notarization remain open; no Keychain ACLs were weakened.

Requested next: Android with the same visual language and simpler navigation;
paired-phone Studio task control with desktop approval, scoped access, Stop and
revocation; optional full mobile IDE. These are pending, not working controls.
The pinned Antigravity packages have no Android runtime. Evaluate an authenticated
hosted Code OSS/code-server workbench first, with optional on-phone Linux hosting
qualified separately. MCP Git import/removal/tool discovery, full vendor-dashboard
migration, durable chat recovery, mobile pairing and full device execution remain
open. The development workbench still depends on local SDK/JDK/Compose jars;
previous Studio and published beta installers remain separate.

## Reuse-first Studio IDE and operator foundation — 2026-10-27

The owner selected Antigravity SDK and a genuine built-in IDE with independent
chats, plus paired-device operator workflows. Pinned VSCodium 1.143.17183 and
Antigravity SDK 0.1.22 official artifacts; Intel macOS checksum, SDK import,
explicit no-tool/no-subagent/no-retry configuration and workbench archive checks
passed without starting an agent or making model calls. This is upstream
preflight only: existing Studio UI is unchanged and full integration remains open.
[Integration sequence and gates](companions/studio-runtime/README.md);
[evidence](docs/desktop/evidence/studio-upstreams-validation.json).


## Studio identity and assistant modes — 2026-10-27

Studio now displays generated version, source revision, dirty-source marker and build time in its title/About. A per-profile OS file lock covers packaged and development GUIs; a second launch requests focus instead of opening another process. On macOS the development launcher builds/opens **Meshlit.app** with bundle identifier `com.meshlit.desktop`, serializes builds and checks the instance lock before replacing a bundle. Old Java/JCEF notification registrations are not modified; no JCEF runtime is used or notification permission enabled.

Chat and coding share **Chat / Plan / Edit / Autopilot**, a separate approval policy, chosen assistant workspace, action review and activity list. Plan blocks writes, Edit stops after one file mutation, and Autopilot has eight model steps with a ten-minute coroutine deadline. Each model step passes the existing credential and durable usage admission/settlement path. The default is Chat with approval required for every tool. Broader workspace edit permission requires a user confirmation and resets on restart or scope change.

Registered tools list/read bounded text, create a file without overwrite, replace one exact text match after a read receipt, show local system readings, and navigate Meshlit views. No unrestricted OS/shell, administrator, browser-clicking, provider billing or credential-mutation tool is registered. File writes reject Plan, unsaved editor state, traversal/symlinks, stale content and private paths. Unsupported/invalid model action JSON stops the run without retry. Human terminal/settings remain separate. Reviewed dashboard text can be sent through the same chat modes; it does not become trusted instructions.

Native Intel macOS bundle startup, ad-hoc integrity, duplicate executable rejection and repeat-launcher no-rebuild checks passed. The running bundle identifies clean source revision `468f369`. Desktop suite: 71 passed, one physical SSH fixture skipped. Shared controls and chat renders were inspected. Validation and remaining gates: [desktop guide](docs/desktop/ONLINE_MODELS_AND_CODE_WORKSPACE.md). Contract tests use scripted model decisions, not a claimed live-model qualification. Complete Code OSS embedding, general computer actions, richer patch review/undo, live provider/model tool reliability and simpler mobile controls remain open. Published beta.5 installers are unchanged.

## Embedded vendor dashboards and page reading — 2026-10-26

Studio's service dashboard, catalog and guide actions now render the actual vendor page inside a Meshlit window using OpenJFX WebView 21.0.13. **Read page → review → Add to chat draft** captures bounded visible text, excludes input/password/editable fields, redacts common key formats and preserves the existing draft. Sending remains a separate action using the selected model and existing credentials/budget contracts. Vendor page content is marked untrusted; no host command bridge or API-key injection is exposed.

Live Intel macOS qualification passed with WebView embedded in Compose: JavaScript, DOM extraction/redaction, cross-origin redirect review, unavailable-service error and clean shutdown. Desktop regression: 62 cases, 61 passed, one physical SSH fixture skipped, no errors/failures. The initial Chromium candidate failed native shutdown on this Mac and is not included. OmniRoute/FreeLLMAPI are not responding on their standard local ports; no authenticated gateway account, other desktop OS, installer or full Code OSS workbench qualification is claimed. Mobile remains deferred. [Setup and limitations](docs/desktop/ONLINE_MODELS_AND_CODE_WORKSPACE.md).

## Vendor dashboards and desktop menus — 2026-10-26

Model services now have distinct Overview, Models, Connection and Usage pages. The initial external-browser dashboard links are superseded by the embedded view above; gateway dashboard addresses persist separately from API endpoints and reject credential-bearing URLs. OmniRoute and FreeLLMAPI use documented loopback server defaults, not invented installation status. Connected model selection still uses the real endpoint response. Native desktop menus and VS Code folder handoff are implemented; the built-in editor remains lightweight and full workbench embedding remains open. See [desktop scope and validation](docs/desktop/ONLINE_MODELS_AND_CODE_WORKSPACE.md).


## Studio visual redesign — 2026-10-26

The owner's Gemini screenshots guide chat only; coding follows the explorer/editor/assistant arrangement used by IDEs such as Antigravity. Studio now opens to chat even when a project path was supplied. Chat uses a centered Meshlit wordmark, responsive draft suggestion cards, a bounded conversation column and a composer containing model selection and Online models access. Suggestions only populate drafts. Unknown token statistics are hidden on an empty conversation and remain honest after a response.

A common desktop theme supplies dark neutral surfaces, soft blue/lilac accents, bundled Figtree with its OFL licence, consistent type weights and control shapes. The compact rail has line icons; settings selection and online-service cards use the same palette. Paper and the other appearance choices remain available. No Google branding, account identity or notebook data was copied.

The deliberate coding window contains a left file explorer, central editor, optional lower terminal and the existing real chat controller on the right. Opening code preserves the conversation and draft. File sharing requires adding code to the draft, then sending; dirty edits are guarded when leaving or closing. Native UTF-8 editing remains distinct from a complete VS Code engine: LSP, debugging, autonomous agent edits and full Monaco embedding remain pending. Mobile visual redesign remains deferred under the owner's desktop-first direction.

Design workflow: [Anthropic frontend-design skill](https://github.com/anthropics/skills/blob/main/skills/frontend-design/SKILL.md), adapted for Compose. Reference: [Google Antigravity side panel](https://antigravity.google/docs/agent-side-panel). Desktop tests and rendered evidence are recorded in the desktop workspace guide.


## Desktop-first online models and coding workspace — 2026-10-26

The owner prioritized Studio before a simpler mobile model selector. Studio now exposes a combined Online models dashboard for OpenRouter, Hugging Face, OmniRoute, FreeLLMAPI and compatible services, a direct chat model menu, saved non-secret addresses and collapsed technical controls. Requests still require explicit session consent and real catalog selection; no automatic fallback, live-account proof or billing cap is added.

The initial embedded coding workspace provides bounded local UTF-8 editing, conflict-aware atomic saves, unsaved-change prompts, explicit code-to-chat drafts, saved Focus/Code/Review/Custom views and the human-only terminal panel. The initial VS Code extension opens trusted local workspaces in Studio; it is installed locally and its launcher configured. Full VS Code/Monaco embedding, language servers/debugger, autonomous edits and VS Code chat integration remain separate work. [Setup, validation and scope](docs/desktop/ONLINE_MODELS_AND_CODE_WORKSPACE.md).


## Android app identity — 2026-10-26

The owner requested the mobile app use the same identity as Studio and remove the visible “v2” suffix. Both UI flavor labels now resolve to **Meshlit**; Play-review and core-candidate overlays use that same resource. Application IDs, version codes and signing settings are unchanged, preserving update/data identity. Android now uses the existing black M mark, with safe-zone adaptive and monochrome layers plus lossless density-specific legacy/round icons. Removed two empty unqualified XML icon files so pre-26 launchers use the real bitmap fallbacks. Legacy icons can be regenerated with `scripts/generate-mobile-icons.cjs` (Sharp).

The existing pinned bundled model was hash-verified without download. No physical phone is attached; installed-launcher appearance is not yet qualified. Both debug flavor assemblies and lints passed (zero errors). All six ABI/universal APK outputs report the Meshlit label and contain the exact updated legacy icons. The first offline attempt lacked a cached pre-existing QR dependency; normal resolution succeeded. Published prerelease assets are unchanged.


## Studio icon and development runtime fix — 2026-10-26

Follow-up: macOS development launches explicitly set `-Xdock:name=Meshlit` and `apple.awt.application.name=Meshlit` before AWT starts. The Java launcher otherwise retains its Java label even after the Dock icon changes. This affects the development launcher; packaged installer identity remains separate.

The owner reported Java error icons and `DesktopToolsKt` failures while the dev app remained open during recompilation. The current jar contains that class; the old process reported `ClassNotFoundException`. Development launches now copy the runtime classpath into a unique per-launch snapshot, preventing later builds from replacing an open JVM's jars/classes. The crashed earlier process was stopped for a fresh launch.

Studio now reuses Meshlit's existing black M vector mark for the window and supported taskbar/Dock APIs, with PNG/ICO/ICNS distribution icons configured for Linux/Windows/macOS. Reproduce assets using `scripts/generate-desktop-icons.cjs` with Sharp available to Node. Black UI styling is unchanged. This source fix does not replace published beta.5 installers; installed-platform icon qualification remains separate. Validation: Studio suite passed (51 passed, one physical SSH fixture skipped); PNG/ICO/ICNS decode checks passed; the actual settings menu/dashboard rendered successfully through the isolated development launch. A first Gradle task-registration attempt failed before compilation and was corrected. Published installers were not rebuilt.


## Studio credential continuation — 2026-10-26

The owner resumed development and requested keeping the black Studio UI. Optional saved host credentials now use a separate passphrase-unlocked AES-GCM vault, atomic replacement and exclusive process ownership. Save/use/forget/lock are explicit; loading a key leaves network access off. Credentials bind to the normalized host, protocol and interactive-inference purpose. Replacement/removal/locking invalidates issued leases; UI credential actions stop the current client and clear session access. Model refresh and chat validate saved credential access before dispatch. A failed write locks the vault rather than exposing uncertain state.

This is Studio interactive-host coverage only: CLI/agent adapters, cross-device authority, OS keychain integration, Windows/Linux installed-app qualification and live provider testing remain open. Forgetting a local key does not revoke the provider-issued token or undo accepted charges. Black appearance is preserved; no automatic routing, paid request or release rebuild is introduced. Validation results are recorded in the usage guide.


## G1 contract hardening and math assessment — 2026-10-26

Durable ledger replay now rejects invalid domains, duplicate currency policies, inconsistent terminal costs and illegal event shapes. Any uncertain write disables the current authority until reopen. Android profile/key edits use one checked encrypted transaction; a failed commit blocks further credentials in that instance, and current profile/local-key bindings are rechecked before dispatch. Independent integer accounting and write-then-fail regressions pass; full regression, both debug assemblies and both lints passed. Samsung device follow-up is in progress. Studio durable credentials, all-adapter revocation, cross-device authority and live account/device qualification remain open. No automatic routing or provider billing-cap promise was added.

The [OpenAI math assessment](docs/MATH_RESEARCH_2026-10-26.md) reviews the pinned 719-manuscript catalog and selected compute/security candidates. Standalone HyperL gained bounded exact-arithmetic reduction tests; no theorem-derived speedup or cipher replacement is claimed.

## Optional VPN observations — 2026-10-26

Studio now reads the installed Tailscale CLI's bounded JSON status after persisted opt-in and an explicit refresh. Android reads its app-effective VPN transport, validation, metering and interface details from public APIs, with separate companion installation detection. Both dashboards hand off setup to the official client, keep Basic settings unchanged and collapse technical details. Neither configures a VPN, enrolls devices or infers Tailscale connection from an address/app installation. Observations stay in memory, expire after 60 seconds and clear on failure or disable; Android clears on pause.

Final qualification passed: shared 25, Studio 48 (one physical SSH fixture skipped), Android 245 tests per flavor; core MCP 139, sandbox 14, network 46 and inference 287. Both APK builds and both lints passed with zero errors, 401 warnings and 19 hints each; the two added warnings are KTX convenience suggestions, including a deliberate checked commit result. Crawler 9 and both HyperL provenance checks passed. The native Studio render was inspected. Live tailnet and physical Android transitions remain open; no installed Tailscale client is available on this machine. No paid API calls, dependencies, commits or pushes were added. Budgets remain device-local estimates, not provider billing caps. [Setup and limitations](docs/TAILSCALE_AND_VPN.md) · [Evidence](docs/desktop/evidence/vpn-validation.json).

## Usage history, budgets and optional gateways — 2026-10-26

Implemented a shared encrypted, device-local journal for Android online-provider text calls (chat, route steps, delegated calls) and Studio interactive chat. Records retain actual reported input/output tokens, immutable price snapshots, request outcomes, reservations and separate manual reconciliation events. Decimal nanocurrency accounting, currency-separated monthly/per-request policies, reviewed-free-only admission, stale/unknown/gateway rejection under strict policies, synchronized concurrency and interrupted-request recovery are in source. Unknown charges are never silently refunded. Studio local inference records zero API cost without fabricated token counts.

Android uses committed Keystore-backed storage; Studio uses a passphrase-unlocked AES-GCM vault, atomic replacement and a single-process ownership lock. Dedicated dashboards expose monthly history, route/model summaries, price provenance, policies and manual bill corrections. Endpoint/protocol changes no longer reuse an Android provider's saved key. Optional OmniRoute and experimental FreeLLMAPI presets reuse existing compatible transports, with no server install, assumed entitlement, automatic retry or fallback.

Validation: shared workspace 20 cases; Studio 41 cases (one physical-phone SSH fixture skipped); core MCP 139, sandbox 14, network 46, inference 287; Android 242 cases per flavor. All executed tests passed. Crawler 9 passed; both HyperL provenance scripts passed. Both debug APK assemblies passed. Both Android lint checks passed with zero errors, 399 warnings and 19 hints each (same counts as the preceding baseline). The final Studio-only follow-up also passed after currency-only pricing selection, gateway/Colibri reset and POSIX journal directory sync. The compact native dashboard render was inspected; physical UI and live account/gateway qualification are not claimed. One intermediate packaging run was deliberately stopped to correct stale menu descriptions and Studio local-route grouping before final qualification.

No new dependencies, paid model calls, model downloads, releases, commits or pushes were made. Existing verified starter assets and build caches were reused. [Setup and scope](docs/USAGE_AND_MODEL_BUDGETS.md) explains that budgets are estimate guards rather than provider invoice caps, and that Android local/Colibri/media, Studio CLI/hosting, other devices, archival/export, authenticated account pricing and automatic invoice reconciliation remain separate gates. Detailed evidence: [usage validation](docs/desktop/evidence/usage-budget-validation.json).


## First LTS dashboard implementation — 2026-10-26

The owner authorized baseline checks, the missing-Studio-feature audit and step-by-step dashboard/Basic-settings work. [Baseline and scope](docs/desktop/STUDIO_BASELINE_2026-10-26.md) records 69 pre-change Studio destinations, of which 33 declared pending ports. This is not a qualified-feature count.

Source now contains a shared four-dashboard directory, native Android/Studio dashboard hubs, scoped usage snapshots, honest private-connection setup pages, and reduced Basic menus (six Android entries; four Studio entries, subject to channel availability). Advanced/search retain the other destinations. Existing route/model/host controllers remain in use. No automatic routing, durable billing ledger, hard spend limit or Tailscale control is claimed. User guide and offline guide are synchronized.

Baseline shared/Studio tests passed before source edits (8 shared tests; 37 desktop tests with one skip). The first combined Android check stopped before execution because the historical Gradle cache lacked EasyQRScan 0.4.0. That dependency was found in the newer local cache; validation completed there without downloading it. Both debug assemblies and lints passed (zero errors; 399 warnings/19 hints per flavor), as did the focused Core Candidate boundary test. Final counts, source digests and remaining device/backend limits are recorded in the baseline report.

## LTS planning and Git audit — 2026-10-26

Prepared [Studio and mobile LTS plan](docs/STUDIO_MOBILE_LTS_PLAN.md) after the owner chose planning before implementation. It incorporates optional gateways and direct free/paid services, four dedicated dashboards, detailed usage/budget management, missing Studio backends, minimal Basic settings, scenario automation and the shared visual direction. Runtime implementation and qualification are unchanged.

The unified checkout was clean at `5a7c5167ce6a32880c4e6354fde26af50773eb2c`; `git fetch origin --prune` and `git ls-remote --heads origin` confirmed `main` matched the remote. No open PRs were returned. Latest multiplatform preview CI succeeded; latest full CI was cancelled, with the preceding full CI successful. Created local planning branch `plan/studio-mobile-lts`; no commit, push or release performed in this pass. The plan records research HEADs for all three requested upstreams; none is a tested dependency pin.

Validation for this documentation-only change: documentation tracking write/check, feature-map validation and whitespace/local-link checks. No app build, device test, provider request, VPN operation or standalone HyperL change is implied.

## Repository consolidation and release verification — 2026-10-24

The established [Meshlit repository](https://github.com/sabbirimon/meshlit)
now carries the current v2 application source on `main` through [migration PR
#4](https://github.com/sabbirimon/meshlit/pull/4), preserving the earlier Meshlit
history and the tested v2 `dev` history. The final v2 `dev` source also reached
`meshlit-v2/main` through [PR #3](https://github.com/sabbirimon/meshlit-v2/pull/3).
The unified tree differs from that final v2 source only in project-home links,
legal/notice URLs, documentation, README graphics and discovery text; it does
not add a new app implementation or qualify build45 on hardware.

The migration PR passed both Android debug jobs and Ubuntu, Windows and macOS
host-client contract checks. The v2 `dev` to `main` PR passed all ten checks.
Five release entries were copied to the unified repository: four published
pre-releases and the still-draft beta.2. All **35 assets** (7,508,519,559 bytes)
match their source filenames, sizes and SHA-256 digests; the four published tag
refs point to the same commits as before. Release and screenshot provenance is
unchanged. Real phone and cross-platform hardware acceptance remains scoped to
the evidence linked in the README and the checkpoint below.

## Source-save and publication handoff — 2026-10-24

The owner subsequently requested saving and pushing the paused Meshlit source and documentation. The review branch was renamed to `feature/peering-ui-2026-10-12`; v2 PR #5 replaced v2 PR #4 after that rename and merged into `dev` before PR #3 reached `main`. [The current checkpoint](docs/PAUSED_CHECKPOINT_2026-10-24.md) lists the source additions, failed/incomplete evidence, ranked remaining work and build/run links. This publication preserves the reviewed source without resuming physical phone operations. The older pause entry below records the state at interruption; its no-push statement is historical.

The previous PR run exposed `OnlineMediaClientTest.cancelledVisionCannotReturnAnAnswer`: OkHttp surfaced a cancelled request as `IOException`, which escaped the coroutine cancellation contract. `OnlineMediaClient.exchange` now rechecks coroutine activity when `call.execute()` throws `IOException`, preserving a real I/O error while reporting cancellation as cancellation. The targeted `OnlineMediaClientTest` suite passed locally with JDK 21 and the installed Android SDK (`:core-inference:testDebugUnitTest`); the full PR build remains the publication gate. The owner also requested consolidating the current source and release files under `sabbirimon/meshlit`; repository and release migration is in progress.


## Meshlit checkpoint — 2026-10-24, paused for HyperL priority

At the owner's explicit request, voice/device qualification is paused so HyperL
can ship first. The final Meshlit build was interrupted with SIGINT (client exit
130); partial output is preserved at `/tmp/meshlit45-final-qualification.log`.
Bundled-model integrity and pinned HyperL provenance checks passed before the
build. Its partial test tasks do not establish a complete validation pass. No new
APK was installed, copied, committed, pushed or released during this checkpoint.
All source fixes, regression additions and documentation below are preserved in
the working tree. Resume with changed-contract tests, both flavor assembly/lint,
then Samsung-only voice/knowledge/native qualification. Xiaomi was not operated.

## Reliability, knowledge library and HyperL continuation — 2026-10-24 (paused)

The owner requested all remaining work, then explicitly included HyperL and requested a record of each fix. Samsung is reserved for Meshlit; Xiaomi remains available to the concurrent Kandari work. No new APK or public release is claimed in this entry.

### Voice and defensive skill continuation

Voice source now offers Live / One turn, manual Start/End, microphone mute,
tap-to-interrupt with cleanup before the next turn, an audio-focus boundary,
memory admission and optional phrase captions. Live mode remains sequential
recognition → selected chat model → synthesis; automatic acoustic interruption,
full-duplex speech and cloud realtime protocols are not implemented. Online
testing remains deferred by the owner. [Voice setup and limits](docs/MEMORY_AND_VOICE.md).

The source review found and corrected five further issues before final assembly:

| Cause | Fix | Validation gate |
| --- | --- | --- |
| Android recognition treated ordinary silence/no-match as a fatal session error | Classify these as no speech so Live can listen again; permission/network errors stay fatal | New error-classification regression; device rerun pending |
| UI said Listening after microphone capture had ended | Publish Transcribing and track capture ownership separately; allow interruption while transcribing; reject stale recognition callbacks | Physical state/mute/interrupt checks pending |
| Short speech passed acceptance but failed the silence endpoint's stricter threshold; valid speech at the wall deadline was discarded | Shared bounded detector uses consistent speech qualification, retains valid captured audio at deadline and caps PCM at exactly 960,000 bytes | Short-utterance, continuous/silent limit regressions |
| Captions hid speech after three lines on small screens | Keep full current phrase/transcript in the scrollable panel | Samsung narrow-screen check pending |
| Playback cleanup could release AudioTrack before the cancelled meter finished | Join the meter under non-cancellable cleanup before release | Review fix; no device crash was claimed or reproduced |

Android and Studio also expose eight independently written defensive security
references. Android MCP and local chat can read them under existing CYBER grants;
Studio supports read/copy. This is a reviewed subset inspired by Claude-Red revision
`a8de813edc9f66f60d44cfe42d47750e89d9930b`, not the upstream attack catalog or a new
permission bypass. [Scope and usage](docs/SECURITY_LAB_AND_HARDWARE_ACCESS.md).
The initial voice/skill shared, desktop and both-app unit run passed in
`/tmp/meshlit45-voice-skills-contracts.log`; the later review fixes require rerun.
The earlier build45 assembly/test APK succeeded, but its lint run was deliberately
cancelled before these voice changes. No current lint pass is inferred from it.

| Finding / cause | Change in source | Evidence and remaining gate |
| --- | --- | --- |
| Provider setup Back discarded the originating workspace | Direct settings destinations remember the origin and leave nested history intact; provider button says Back | Compiles; physical new-build navigation still pending |
| Existing RAG vector helper was in-memory and had no ingestion path | Added shared bounded lexical corpus, Android encrypted document import/search/remove, explicit local/remote/agent grants, source labels supplied to chat, read-only `knowledge_search` MCP | Shared persistence, bounds, corruption and grant tests passed; physical import/chat and MCP integration still pending. This is text retrieval, not semantic embeddings or training |
| Studio lacked persistent knowledge ingestion | Added passphrase-unlocked AES-GCM vault, atomic replacement, bounded UTF-8 import, search, delete, local/remote chat grants | Desktop tests passed, including wrong password and tamper preservation. UI render and real grounded model answer still pending |
| Remote RAG manufactured a provider `.example.com` URL | Requires an explicit HTTPS bridge and credential reference; no redirect, bounded request/response, timeout and cancellation | New no-endpoint/insecure-endpoint tests queued; no vendor vector DB or paid account has been qualified |
| HyperL Validate omitted JNI snapshots from its displayed estimate | Selected-backend admission now includes native snapshots | Reference/backend-estimate regression passed; real native measurement pending |
| HyperL had only one-shot elapsed timing | Added one warm-up plus five bounded CPU runs, median/p95, graph/output hashes and repeat consistency | Real reference recipe unit tests passed; not a claim of GPU, NPU, cluster speed or billable work |
| Qwen recommendation still showed Load after successful loading | Card now observes inference state and displays Loaded / ready for chat | Compile/device check pending for this latest edit |
| Raw native CPU/RPC chat omitted role templates for known Qwen/SmolLM models | Native and SDK chat now share known-model ChatML selection; fallback identity names Meshlit | New backend-selection regression queued; native phone inference pending |
| Android and Studio model catalogs could drift | Moved four reviewed GGUF artifact pins into shared workspace; Studio uses host RAM/disk/engine estimates and its real verified downloader | New Studio recommendation tests queued; no extra model download triggered |

### Samsung build44 observations (existing installed build)

- Qwen3 0.6B Q4_K_M actually loaded through RunAnywhere. The recommendation card failed to show this, but the installed-model row said Loaded and Chat identified its managed file.
- Fresh `Hello` returned `Hello! How can I assist you today?` in 9.8 seconds.
- `What is 17 plus 25? Answer with the number only.` returned **32**, incorrectly, in 10.2 seconds. This is a retained failed quality case.
- Fresh `/think What is 17 plus 25?` eventually returned **42** in 38.4 seconds. Its intermediate reasoning was confused and exposed a closing think marker; this is not broad accuracy qualification.
- Token speed was unavailable. Source inspection confirms pinned SDK terminal counters were previously disproven as authoritative; `SdkStreamAccounting` intentionally withholds them. The fix must use genuine native counters, never count text chunks as tokens.

### Offline speech rerun on Samsung build44

The installed real Whisper/Piper test ran for 44.111 seconds. Whisper recognized the required reference phrase and Piper produced non-silent 22,050 Hz PCM; the subsequent local model check failed with `No real local reply`. Its raw `Say hello.` completion prompt did not use the known Qwen role format. The test source now uses the same model-specific ChatML selection as production chat and writes partial evidence on failure. This correction has not yet been rerun on the phone. Microphone capture and a live spoken conversation remain unverified.

### Validation checkpoints

Owner steering: both offline and online photo support are requested; online testing is deferred to the owner. Source inspection found Chat currently accepts only online vision profiles, while the SDK local vision wrapper lacks its native backend. Offline photo understanding is therefore still an implementation/physical acceptance gate. A separate bounded Samsung native CPU probe used official SmolVLM-256M Q8 and its matching projector (279 MB combined), pinned to Hugging Face revision `b9e4379657e1450d04d02eec8e345667265b0a00`. It identified the fixture's square but omitted its red color, taking 82.686 seconds for the request. [Retained probe evidence](docs/evidence/2026-10-24/samsung-isolated-vision.json) records actual native usage. The probe was stopped and its port forward removed. This was not in-app photo chat or general vision quality acceptance.

First compile and shared tests: `/tmp/meshlit45-knowledge-compile.log`, successful. First shared/desktop/app run: `/tmp/meshlit45-contract-tests.log`, successful; shared 8 tests, desktop 36 (1 skipped), V2 app 230, zero failures/errors. Later prompt/catalog/remote changes are not covered by that earlier run. Second contract run (`/tmp/meshlit45-final-contracts.log`) passed: shared 8, desktop 37 (1 skipped), cloud-MCP 67, inference 284, app 231 per flavor; zero failures/errors. Later reasoning-display/test-evidence/desktop-HyperL refinements still require a rerun. Full V1/V2 build/lint, physical RAG/voice/native checks and release remain open. See the [high-impact backlog](docs/HIGH_IMPACT_BACKLOG_2026-10-24.md) for work not closed by this iteration.

## Unified media chat and compact navigation — 2026-10-24

Source moves photo analysis into the chat controller: direct provider answers, ordinary Send/Stop, attributed history, bounded requests, configuration-change rejection and actual provider usage where supplied. The UI adds a compact mobile dock, wider composer and smaller manual voice panel inspired by Kandari. Hardware-aware, checksum-pinned Qwen recommendations and an optional first-run review entry are also implemented. The app unit suites passed 229 tests per flavor and core inference passed 284 tests. Required MCP (139), sandbox (14) and network (46) tests were confirmed up to date with no failures; all nine crawler tests passed in its disposable test environment. HyperL provenance, feature-map and documentation checks passed. Both flavor assemblies and lints passed (zero errors, 399 warnings, 19 hints per flavor); actual provider vision and physical spoken audio remain unqualified. See the [high-impact backlog](docs/HIGH_IMPACT_BACKLOG_2026-10-24.md).

Samsung SM-A207F installed build44 and displayed measured 3.5 GiB RAM, 8 CPU cores and ARM64 support. It recommended Qwen3 0.6B Q4_K_M with current-memory pressure clearly distinguished from hardware fit. The in-app download completed; the phone file contains 396,705,472 bytes and matches SHA-256 `ac2d97712095a558e31573f62f466a3f9d93990898b0ec79d7c974c1780d524a`. This establishes download integrity, not loading, speed or model quality. Loading/generation qualification paused when Samsung switched to the concurrently active Kandari project; its screen was left undisturbed.

Camera capture returned to the inline photo preview. Its ordinary composer and controls fit with the keyboard open; Send remained disabled without a vision profile. Provider setup and returning through the Chat dock retained both image and typed question. Android Back from provider setup still goes to Settings first, so that navigation cleanup remains open. Manual offline voice Start changed to Stop and manual Stop returned to Stopped; no spoken transcript or audible reply was established. The 566,925,570-byte ARM64 build44 APK has SHA-256 `500d2f7e3f11a10974d5642c59a16a9e232492ac89175ba447b29fc50444ae08`; its debug signature verifies. The bundled 491,400,032-byte Qwen2.5 0.5B asset also matches its pinned SHA-256. The matching build44 APK was copied to Xiaomi `/sdcard/Download/Meshlit-v2-build44-arm64-v8a.apk`; Xiaomi's copy matches the APK hash; installation/UI acceptance is separate. Mac Downloads also contains `Meshlit-v2-build44-arm64-v8a.apk` as a hardlink to avoid a duplicate large file; future rebuilds must unlink the build output before replacing that inode.

## Chat photo and voice usability — build43, 2026-10-23

Samsung SM-A207F accepted build43 (`2.0.0-v2build43`, versionCode 43). Its Chat mic opens inline voice controls without starting capture. Tapping Start changed the button to Stop; with no speech, the offline Whisper capture ended with an explicit no-speech message. A physical spoken transcript and synthesized response remain unverified. Photo camera capture returned to an inline card that identifies the absent vision model and opens Online providers. After visiting that setup screen and returning to Chat, the photo card remained selected. This Samsung has no enabled vision profile, so an actual provider image response and the Send photo request are not yet qualified. The bundled Qwen text model cannot decode images. A new plain “Hi” chat replied “Hello! How can I assist you today?” in about 9.5 seconds; tool-granted greeting behavior has a unit regression test but needs a separate physical rerun with that grant enabled. Runtime token speed remains unavailable when the SDK reports no token counts.

The same build43 Qwen 0.5B model refused the benign creative request “sing a song” with Web and Phone tools off. This remains a model quality issue beyond the tool routing fix; no blanket model reliability claim is made.

## Device identification and heterogeneous compute research — 2026-10-23

Saved device rows now display the local added date/time and a compact Meshlit ID,
with a button to copy the full ID. This distinguishes multiple phones of the same
model. Older records that never stored an add time say so; reconnecting them no
longer invents a new original date. Settings Essentials links to the actual Device
management destination. The standalone HyperL heterogeneous execution plan is in
owner PR #3, and Meshlit's Nemotron and sharding compatibility research is in
`docs/NEMOTRON_AND_HETEROGENEOUS_SHARDING_2026-10-23.md`. Cross-accelerator
execution and physical heavy-model sharding remain planned, not verified runtime
features.

The SSH settings enrollment now offers a live in-app QR camera reader for an
ECDSA P-256 or RSA 3072+ public key, with text entry retained as a fallback.
Each phone now creates a persistent ECDSA P-256 SSH client identity in Android's
encrypted credential store, displays its public key as a QR in **My SSH key**,
and uses that private key for outbound SSH when no other credential was saved.
The SSH key is generated once after the legal agreement at app startup.
The public QR can be copied or saved. Both key text fields are hidden by default,
and private-key reveal requires Android screen-lock verification. The scanner
opens in a centered dialog; unsupported QR contents remain visible for diagnosis.
The first Mac-displayed QR had no white quiet border, making phone scanning
unreliable even though desktop Vision decoded it. The replacement has the
standard four-module border. The Samsung-generated QR was decoded from an
actual phone screenshot and validated by `ssh-keygen` as an ECDSA key. Both the V2 live
pairing reader and photo/gallery reader now distinguish successful QR decoding
from an unsupported Meshlit pairing payload, showing and allowing copy of the
decoded content. The legacy Play Services scanner maps cancellation to a
cancelled result instead of a read error. Xiaomi camera scanning still
requires post-install physical acceptance.

Samsung Android 11 now generated its SSH identity at startup and started a
fingerprint-pinned listener after fixing Apache SSHD initialization for Android
EC parameters and the missing desktop home directory. A disposable Mac key
was enrolled with STATUS scope. macOS OpenSSH and the desktop Studio
`SshClient` each received a real `status` reply through an ADB USB tunnel;
`PhysicalPhoneSshTest` passed with zero skips. The temporary grant was revoked
and the listener/tunnel stopped. The Mac could not reach Samsung over its Wi-Fi
address despite Android reporting the listener bound there; direct Wi-Fi and
phone-to-phone SSH are still unverified. The Studio SSH transport was tested,
not the desktop panel UI.

The chat mic now remembers speech choices and attempts a ready offline route
directly. Samsung has verified Whisper tiny English and Piper Lessac medium
packs installed. A physical mic tap selected both offline packs with network audio
off, reached Listening, and Stop returned to Stopped. A transcript and spoken
LLM answer still need physical confirmation. Offline
camera image understanding remains unavailable with the bundled text model.
The known app-owned 135M starter is retired only after the new bundled Qwen2.5
0.5B asset passes its checksum, and an old implicit or explicit startup choice
is cleared so upgraded installations load the new starter. Other user models
and choices are retained. Samsung build 42 physically completed the migration:
the old app-owned file disappeared, `last-loaded` changed to Qwen2.5 0.5B,
Chat displayed that model, and one local “Hi, what is your name?” prompt returned
“My name is Meshlit” with IMON attribution. Its 10.4-second response did not
include a trustworthy token count, so token speed remained unavailable. This
single prompt does not qualify general response accuracy.

Final build 42 validation passed `:core-ssh:testDebugUnitTest`, both Android
flavor unit-test suites, V1/V2 debug APK assembly, and both flavor lints with
zero errors (395 warnings and 19 hints each). The ARM64 V2 APK reports
`com.meshlit.v2.debug`, versionCode 42, versionName `2.0.0-v2build42`, and
verifies with the Android debug certificate. Its packaged 491,400,032-byte
Qwen asset matches the pinned SHA-256
`74a4da8c9fdbcd15bd1f6d01d621410d31c6fc00986f5eb687824e7b93d7a9db`;
the native layer server and worker are present. The exact final ARM64 APK
installed successfully on Samsung. Xiaomi was offline for this final install.

Samsung and Xiaomi both accepted the latest V2 debug APK and opened Chat. Their
HTTP health and capability endpoints responded from each phone to the other on
the same Wi-Fi; both reported LITE, CPU-only and zero hosted shards. Each phone
shows the other as identity verified and compute approved. Samsung retained two
saved Xiaomi identities with the same model/IP; the currently responding Xiaomi
matches the newer ID. The device list now identifies records by ID and added time
and marks only IDs seen in the current discovery. Radar puts unlocated dots in a
labeled inset inside the circle rather than outside it; the inset is a list, not
a distance or bearing measurement. A real worker lease, two-worker model load,
bidirectional phone SSH and sustained inference still need physical acceptance.

## Agent, cloud and cost dashboard continuation — 2026-10-23

Latest Xiaomi Chat evidence showed the 135M starter inventing a "Dr Emily" identity and then repeating that answer for unrelated prompts because its earlier reply remained in conversation history. The next Android bundle is pinned to Qwen2.5 0.5B Instruct Q4_K_M (491,400,032 bytes, SHA-256 `74a4da8c9fdbcd15bd1f6d01d621410d31c6fc00986f5eb687824e7b93d7a9db`); the old ignored 135M asset was removed from the packaging directory. A separate macOS Ollama preflight with a stronger Meshlit identity instruction answered its name correctly and gave a relevant goals reply, but does not prove Android behavior. A local chat reply that near-copies a prior long answer for a different question now receives one fresh-context model retry. Chat shows its saved route and requested web/phone tool switches above the composer; actual tools still require separate grants. About shows "Created by IMON". Samsung has Chrome installed, but its Meshlit Accessibility service is currently disabled, so Chrome autonomy has not been demonstrated.

Current source adds separate Agent registry and filtered Agent logs destinations, a host-only MCP route catalog with exact HTTPS endpoint, encrypted token and explicit tool allowlist, and an Advanced RAG settings route whose existing in-memory/placeholder backend remains experimental. The Hugging Face dashboard verifies a personal Hub token before saving it in the existing encrypted model credential store and exposes the existing GGUF/hosted-inference controls. This is token authentication, not OAuth login, gated entitlement or live billing access.

Cloud management now shows a cost metric coverage card for AWS, Azure, DigitalOcean, OpenRouter and GCP, with unknown spend identified for GCP, Hugging Face and custom providers. Extra provider native adapters and normalized cross-provider totals are pending. Power and costs states that whole-device readings are not per-job energy or reward evidence. The online speech picker now rejects missing provider, network consent or model IDs and truncates long names to fit; a recognition-only microphone test can show the actual transcript without sending it to the chat model. No paid-provider speech response has been observed. Chat's Add sheet accepts any chosen file for type checking, inserts supported small UTF-8 files, routes one selected or captured photo through explicit online vision consent and an editable draft, and rejects unsupported binaries. Original pixels are not persisted as inline chat messages. Task manager links to emergency stop and labels active-job pause unavailable. Android routes can select up to three installed/online models by scenario but run local models sequentially; a resident multi-model pool is pending. The Operations emergency stop now disables Android delegated automation, disconnects OpenClaw, stops the web bridge and model sharing, and closes the gateway; completed remote effects still require separate reconciliation. Boot and root exit have animated transitions tied to real UI state.

Both Android flavor Kotlin compiles, documentation tracking, feature-map and HyperL checks passed during this edit. APK assemblies, lints, phone acceptance, GitHub CI and release assets for this new source are separate gates until recorded. [Old-project gap audit](docs/OLD_ANDROID_GAP_AUDIT_2026-10-23.md) names the remaining Android and Studio work.

## Android and Studio redesign plus security review — 2026-10-23

Latest physical checks: Samsung rendered the bundled offline Natural Earth host map and the separately enabled OpenStreetMap tile layer; the new Locate action centered a local-only GPS marker. An optional HTTPS IMON public-IP estimate preview is implemented but has no configured server to exercise. Radar now has indexed, shorter labels, a live pulse and a matching device table; unknown CPU/load/battery remain unknown until an authenticated resource offer exists. The reward view separates self-signed receipt totals from current-process counters and marks monetary proof fields unavailable. Verified upstream Whisper and Piper voice packs were copied to both phones' Downloads. Samsung's DocumentsUI listed ZIPs but did not return a selection; switching to the one-time content picker and choosing Samsung My Files imported both verified packs. The Piper sample returned to Stopped without a reported adapter error, though audible output was not independently captured. A full Whisper recognition → chat → synthesis turn remains unverified.

Final source checks for this pass: V1/V2 debug assemblies, unit tests and lints passed; the follow-up asset-only assemblies passed after normalizing the vendored Leaflet CSS line endings. Studio, GibberLink and peer-security tests passed. Both phones accepted the final V2 debug APK. The beta remains a debug-signed experiment, and the device, voice, Internet relay and layer-sharding gates in [pending features](docs/PENDING_FEATURES.md) are not release-qualified.

The current Android source adds a shared customizable menu, Device radar/dashboard, Security & privacy with discovery AUTO/ON/OFF, Resources, Chat target controls, bounded parallel agent prompts, model capability/admission explanations and a consolidated MCP/Hooks entry. Device QR/manual enrollment now records unverified endpoints until owner review and a successful live pinned-TLS handshake; a failed handshake cannot mark trust. Acoustic command requests remain unverified text, with a 96-byte parser limit. Reward-ledger reads are bounded even if the file changes after a size check. Studio adds a saved-address dashboard, session access revoke action and headless `--status` output. The offline illustrated guide and repository guide describe these limits.

Source and unit evidence: Android V1/V2 debug assemblies, Studio build/tests, GibberLink tests and MCP bridge/directory tests passed at the earlier checkpoint. Samsung SM-A207F and Xiaomi M2101K7AI now both accept the V2 debug APK through ADB. Samsung Dashboard, privacy discovery controls, radar, host map and the bundled model have been inspected; Xiaomi chat and device screens were captured, but MIUI blocks injected taps. The Xiaomi starter model produced an invented human identity in one reply, so the companion instruction now names Meshlit explicitly; model behavior still needs a fresh on-phone test. Native token count and token speed remain unavailable when the SDK does not report a trustworthy count. Full screen-by-screen device qualification, two-phone pairing and cluster layer execution remain open. A 965.4 MiB earlier Qwen 1.5B APK and 546.7 MiB older universal APK were inspected; the smaller bundled model is the main size difference and is less capable. Do not infer generation speed from package size.

Current source adds the rotating discovery sweep to Device radar and the Devices pairing page, colored saved/live markers, an opt-in relay member map, live countdown and expiry rotation for six-digit relay join codes, clearer direct/VPN/relay/web entry points, responsive settings shortcuts, tighter typography and smaller Chat action icons. "Mark as preferred" is a saved list preference only: the request router does not consume it. The offline guide and old Android Studio request audit state that limitation. The final rebuilt APK, physical radar animation, join-code expiry, both flavor lints and production signing are separate checks until recorded below.

Updated 2026-10-23. Historical 2026-10-07 validation ran 2026-10-06 UTC. Historical baseline `ff0cd771c12f3daa63cb8fe45e1476245ab7b01b`.
Current checkout: `/path/to/workspace/meshlit-v2-dev`; branch `feature/peering-ui-2026-10-12`.
Earlier review commit: `e7a07c9`; previous publication commit:
`baa8bcd`. Owner IMON authorized source publication
to `sabbirimon/meshlit-v2` on 2026-10-07, followed by GitHub beta APK release assets
and a separate Play review build. No force push or Play submission is authorized.
Historical upstream records in `docs/history/` are not current test evidence.

## Android build41 guide and release verification — 2026-10-23

The V2 network page now exposes the previously unreachable Mesh rewards wallet. The repository user guide and bundled offline HTML guide include pairing, cluster, rewards and Studio instructions with original diagrams and three clearly labeled screenshots from an earlier Android preview. The Studio custom HyperL graph control is current source only, not part of the published build40.1 installer.

The build41 V1 and V2 debug APK assemblies, both flavor lint tasks, app/core/security/desktop tests, feature-map validation and HyperL provenance check passed. V1 and V2 lint each report zero errors, 378 warnings and 18 hints. The ARM64 V2 APK identifies as `com.meshlit.v2.debug` versionCode 41, verifies under the Android debug signing certificate, contains both ARM64 native layer executables and the offline guide, and its packaged SmolLM2 model SHA-256 matches the pinned manifest (`2e8040ceae7815abe0dcb3540b9995eaa1fa0d2ca9e797d0a635ae4433c68c2d`).

A Xiaomi M2101K7AI (Android 12, ARM64) is attached, but its first `adb install -r` rejected the APK with `INSTALL_FAILED_USER_RESTRICTED`. On-device launch, settings, native inference, pairing and screenshots of build41 remain unverified until the phone permits USB installation. The three guide screenshots are earlier preview captures, not build41 proof. No second device is available for physical layer sharding or recovery acceptance. GitHub publication state is recorded separately below once verified.

## Rewards and UI performance review — 2026-10-23

Reviewed the current Android and Intel Studio sources against `/Users/code/AndroidStudioProjects/mllm/app/BUILD_GUIDE.md` and its signed-receipt implementation. The old idle, referral and region bonuses remain plans without a measured and independently verified earning event. Current rewards remain local, self-signed credits for completed hosted inference jobs with actual output-token counts; desktop hosting is not connected to the ledger.

The portable ledger now parses its P-256 public key once per chain verification and encodes hashes without per-byte string formatting. Android's successful receipt write updates its displayed state from the already verified chain, avoiding a second file read and full signature pass per job. Desktop duplicate jobs avoid a redundant write and a second verification pass. Studio coalesces redraws more aggressively as streamed replies grow; the complete text is still retained. These are source and contract improvements, not a measured device speedup. Physical Android and installed Studio latency/memory benchmarks remain open.

The Android and Studio rewards panels now group the verified balance, recent jobs and backup actions, with explicit empty states and platform limitations. Android's modern Settings/Network routes provide a visible Back action. The Android DI relay constructor and device-info navigation call were repaired after the first compilation exposed mismatched arguments. UI rendering on hardware remains unqualified.

Validation in this checkout: `:core-peer-security:test`, `:desktopApp:test`, both Android flavor Kotlin compiles and both debug APK assemblies passed after the final UI changes; documentation tracking and feature-map checks passed. `:app:lintMeshlitV2Debug` was started but interrupted during a long active source scan, so lint has no pass result. No Android device was attached; neither on-device performance nor installed Studio rendering was measured.

## Pairing, groups and custom compute continuation — 2026-10-23

Android pairing now probes a live worker over pinned TLS with its private token before either manual or QR approval is saved. The worker QR accepts a reachable LAN/VPN/DNS address, token rotation invalidates old QR credentials while stopped, and selected groups scope negotiation. Groups can mix locally and directly reachable remote workers. Worker assessment shows reported device class, ABI, CPU backend/threads, available memory, thermal state and measured capability-query RTT; the 0–100 risk score is a documented admission heuristic. Agent cluster tools can choose an existing group and read redacted assessments under the saved delegation gate. Native layer RPC through the built-in HTTP membership relay is **not implemented**; workers behind NAT require a configured VPN or reachable TCP endpoint today. Studio's HyperL panel now accepts validated custom bounded graph JSON and executes it with the verified native CPU library; reported milliseconds cover execution, not overall app or model throughput.

After these edits, `:app:testMeshlitV2DebugUnitTest --tests com.meshlit.pipeline.PipelinePeerApprovalTest`, `:app:compileMeshlitV2DebugKotlin`, `:core-hyperl:testDebugUnitTest`, `:desktopApp:test` and `:desktopApp:compileKotlin` passed. The bundled starter GGUF was verified. The pinned ARM64 build produced stripped Android ELF coordinator/worker executables; both V1 and V2 debug APK assemblies passed and both ARM64 APKs plus the V2 universal APK contain both executables. The short identity code and offline-network instructions are synchronized in the repository and bundled guide. No current physical device is attached, and no two-phone sharding, remote Internet path, relay path, installed Studio UI, or hardware speedup is claimed.

## Reward metering and fraud plan — 2026-10-23

The owner requested monetary purchase/rental/exchange design and stronger fake-reward defenses. [The plan](docs/REWARD_METERING_AND_SETTLEMENT.md) separates local self-signed activity credits from verified metering and final settlement. It defines measurable units by service, reciprocal buyer/worker signatures, offline pending reconciliation, anti-replay and collusion checks, disputes and a staged payment/legal gate. This is design only; no spendable balance, exchange, purchase or payout was enabled.

`FEATURE_MAP.md` and `docs/feature-map.json` current inventory **88 feature areas,
38 durable command operations and 39 registered Gradle modules**. Feature counts do not establish
an overall completion percentage. Source implementation, automated contracts,
emulator observations, host runtime proof and physical-phone proof are separate.

## Peering, wallet and UI continuation — 2026-10-12 (paused)

Owner clarified the target as `/path/to/workspace/meshlit-v2-dev`, for both Android and desktop; Android Studio `mllm` remains another agent's reference checkout. Portable security, discovery/settings fixes, Android peering routes and desktop wallet/connection/UI source are in progress and uncommitted. Owner requested a pause and future build plan. See [handoff](docs/PEERING_UI_HANDOFF_2026-10-12.md) and [future acceptance gates](docs/PEERING_UI_BUILD_PLAN.md).

Current Documents-checkout evidence: core-trust 12 tests and core-discovery 20 tests report zero failures/errors. The combined run was interrupted during desktop Kotlin compilation (exit 130); no current desktop/app/full-lint qualification is claimed. The earlier 154-test Android Studio repair is separate evidence. No push/release or scheduled continuation.

## Stabilization planning refinement — 2026-10-10

The owner requested a detailed plan and build guide before implementation. [S0–S6](docs/desktop/STABILIZATION_PLAN.md) now defines durable chat/lifecycle, model transfers, accurate monitoring, shared action authority/audit and physical two-device acceptance. [The build guide](docs/desktop/STABILIZATION_BUILD_GUIDE.md) documents current source commands, input verification, Intel packaging, Android checks, evidence and environment blockers. Initial worker-loss recovery means visible failure and explicit retry; transparent distributed failover remains a separate gate. Local desktop and cluster preview release decisions are independent.

This is documentation refinement only. No new runtime, installer, device qualification or production promotion is claimed. Milestone implementation awaits the next implementation decision. Current documentation coverage is generated in docs/DOCUMENTATION_STATUS.md.

## Desktop/server continuation — 2026-10-10

The owner requests desktop/server management dashboards, Android feature parity,
containers/Kubernetes, security/firewall tools, recovery, permitted full-auto
agents/hooks/MCP, terminal, Ghostty and both Dolphin speech/chat families.
[Full requested scope](docs/DESKTOP_FEATURE_TRACKER.md),
[43-old/49-current Android menu comparison](docs/ANDROID_DESKTOP_PARITY.md) and
[build update ledger](docs/DESKTOP_BUILD_LOG.md) now distinguish real code,
contract checks, package/runtime qualification and missing backends.

Working desktop sources add grouped Basic/Advanced menus, model references/HF,
saved nodes, live local OSHI monitor/process controls, crypto, scoped bidirectional
SSH, native CPU HyperL adapter, human shell and optional external Ghostty.
The system-role serialization bug was corrected and passed both serializer
contracts and actual offline generation. Global scoped search and the compact
seven-category management overview are implemented and rendered. The shared
sharding planner admits integer whole-layer counts against per-worker memory,
with bounded manual placement and weak optional worker exclusion. Desktop local
context/CPU/batching/KV/idle options, memory admission and native context identity
are implemented. Native f16/q8_0/q4_0 controls produce text and verify context;
q4_0 produced a poor arithmetic reply, so it is excluded from normal settings.
Auto AVX2 generates a real 82-token reply at 16.047 end-to-end tokens/sec during
background lint; this is not a matched speed comparison. Authentication rejection
and owned-process Unload pass. Targeted current
JVM executions total 324 (30 desktop, 12 desktop shared engine, 4 SSH, 4 workspace,
274 Android inference), without failures/errors/skips on this Intel Mac; duplicate
shared-source executions are not independent device proof. Actual OSHI local
sampling, HF metadata and all 12 HyperL JNI CPU recipes pass. Broader agent automation,
OS firewall, container/Kubernetes, VM, cloud vault/billing and full repair remain
pending. Intel Studio 40.1 DMG/PKG now pass recovered-payload checks with their own Java runtime, real local generation/authentication/unload, matching signed app/native/model hashes and all HyperL CPU recipes. The PKG additionally passes actual monitor sampling and inspected management rendering. The first trimmed-runtime failure and correction are recorded in the build ledger. These remain experimental, ad-hoc/unsigned and not notarized; clean-machine installation is unqualified. Intel Studio release is public with all eight remote asset digests matched: https://github.com/sabbirimon/meshlit-v2/releases/tag/v2.0.0-macos-intel-build40.1. Source target c1f2d60 includes documentation reconciliation and the portable CI fixture; application/native/model packaging source remains 12bd20a. Documentation tracks 153 Markdown files with 118 active guides and separate named workstream gates. About 5 GiB duplicate generated scratch was reclaimed. Current CI is observed separately from the 521 local JVM results.
Android starter/local defaults are retained. Shared planner and inference module
API-24 desugaring/voice permission-error handling changed; Both Android Full V1/V2 debug assemblies and lints pass in the serial regression
run (13m34s): zero errors, 374 warnings each; core inference lint zero errors,
7 warnings. The combined desktop/shared/MCP/network/sandbox valid JVM result
files contain 521 executions without failures/errors/skips; cached unchanged
suites and shared re-executions are not separate hardware proof. Desktop RPC worker execution, independent-device speed,
production acceptance and other platform hardware remain unqualified.

## Build 40: Studio, host clients and scoped connected tools — 2026-10-09

The current change adds shared Kotlin workspace contracts and a Compose desktop
host client, native HarmonyOS NEXT project source, compact Studio styling, optional
Colibri hosting, actual ggwave JNI with English transcripts, offline cryptography
and scoped peer/node tools. New connected routes remain Experimental and off by
default. Core Candidate remains separately installed and does not admit those
routes. Android's normal local model/prompt/history defaults are retained.

All **805 affected JVM cases** pass, as do three APK assemblies and Android lints
with zero errors/fatal. Actual host JNI PCM round trips, native desktop rendering,
bundled-runtime trusted/untrusted HTTPS checks and a same-Mac WebRTC browser
fixture pass within their limited scopes. Corrected APKs verify signatures,
versionCode 40, full pinned starter, four-ABI native alignment, Core boundaries
and current help/notices. A discovered stale policy-asset mismatch is corrected;
the new pre-build guard checks byte identity and version 2026-10-09.2 agreement.

Samsung remains absent from ADB, so build 40 has not been installed or phone tested.
DevEco/NEXT compilation and hardware, Colibri model generation, physical acoustic
communication, Internet NAT/relay and independent-device execution remain gates.
See [build-40 evidence and exact hashes](docs/VALIDATION_BUILD_40.md). Earlier
ledger entries below preserve their own versions and qualification scopes.

## Samsung, local tools and permission controls — 2026-10-08

The owner resumed single-phone tests on Galaxy A20s SM-A207F, Android 11/API 30,
ARM64, Adreno 506. Both USB and owner-paired TLS wireless ADB reach this device.
Full V2 installed over USB and Full V1 over TLS wireless, preserving the existing
signing identity and app data. Five scoped host-to-shell requests per transport
passed after a warmup; median wall times were 89.748 ms and 172.200 ms, including
Mac process/ADB overhead during builds. They are not network-only latency.

The standalone HyperL Vulkan runner passed all thirteen listed cases separately
over both transports: eleven exact CPU-verified finite outputs and two expected
overflow rejections, followed by temporary-file cleanup. Meshlit's earlier V2
app-UID CPU suite passed all twelve recipes and bounded benchmarks; its partial
UI run and failed model-admission harness are retained in the
[device record](docs/DEVICE_TESTING_2026-10-08.md). These are different backends;
the app's HyperL screen does not dispatch mobile GPU inference.

Current source adds always-visible permission Manage controls, explicit Android
11 notification status, bounded human-confirmed package administration, and
default-off local chat web/phone tool loops. Local inference and internet access
are separate. Saved delegation, target scope, OS grants and emergency controls
remain independent; in-app ADB, silent installation and root adapters remain
unimplemented. [Local tool setup and boundaries](docs/LOCAL_MODEL_TOOLS.md).

A fresh model UI test passed over both USB and TLS wireless on build 13: full
105,454,432-byte pinned hash verification, actual SDK Load, non-empty Chat Send
and Unload. Native CPU/TLS/checkpoint smoke passed on both transports. The short
reply regression was traced to the test leaving its 16-token chat selected; new
source persists/restores owner selection and retains normal 1,024-token defaults.
The owner confirmed the reinstalled recent build works. Model answer quality
remains model-dependent; longer output alone is not quality proof.

Targeted local evidence now totals **832 JVM cases**, zero failures/errors/skips:
common 27, GPU 36, MCP 133, sandbox 14, network 46, inference 266 and app 155 per
Full flavor. Common/GPU suites retain their unchanged prior evidence; required
changed module/flavor checks reran. New contracts cover scoped client keys, chat
restoration, optional memory, speech pack integrity, WAV bounds and transcription
requests and native float PCM normalization. Twelve benchmark-wire and nine
crawler checks pass. APKs contain the exact real starter and synchronized help
assets. Final required unit/APK/lint checks passed in **18m11s**. Full lint has
zero fatal/errors, 364 warnings and 18 hints per flavor; Play Review lint has
zero fatal/errors, 367 warnings and 18 hints. Review static permission/policy and
all 23 ARM64 ELF alignment checks pass; runtime 16 KiB testing, signing and Play
submission remain unqualified. Final Full APK hashes match device-tested build 28.

The workspace exposes Monitor/Networking/SSH/Labs, cards/rows and adaptive/focus
layouts. Model details separate declared tags from unknown quality and modality
adapter requirements. Client keys are scoped/expiring and loopback/screen-bound;
[remote deployment limits](docs/CLIENT_HUB.md) remain. Optional encrypted
[memory/personality/recovery and offline/online voice](docs/MEMORY_AND_VOICE.md)
are separate from the current LLM. Offline speech uses imported checked ONNX
weights; hosted audio is explicit. A build-28 prerecorded USB speech test passes
actual recognition/synthesis plus local LLM generation with both speech models
loaded and separate successful cleanup. Live microphone/provider sessions, unlocked
UI/engine acceptance, sustained thermal tests, two-phone sharding, configured
crawler/cloud/SSH and signed production distribution remain separate gates.

## Earlier HyperL app port validation — 2026-10-08

Subsequent owner-authorized **single-phone GPU experiment** passes on Samsung
Galaxy A20s SM-A207F, Android 11/API 30, Adreno 506 / Vulkan 1.1.128. HyperL's
separate native ADB-shell runner executes eleven finite-output cases matching
its CPU reference and two expected overflow rejections; temporary device files
are removed. [Hardware/build record](https://github.com/sabbirimon/HyperL/blob/67b30e09741f4bba1672a891644fc73abb1f9855/docs/ANDROID_VULKAN.md).
At that earlier checkpoint no Meshlit APK had been installed/run and no app
JNI/GPU backend was wired. The subsequent app installations and tests are recorded
above. Portable source hashes remain unchanged. Sustained lifecycle/thermal and
two-phone cluster tests remain pending. The build evidence below predates these
subsequent device tests.

The review branch adds Settings → HyperL libraries to both flavors: twelve actual
CPU recipes, strict JSON, complete-graph memory admission, editable examples,
Stop, Metal/Vulkan source generation and explicit clipboard copying. Source
port provenance pins six Apache-2.0 files to standalone HyperL tag source d330d2b;
namespace-normalized hashes match. Runtime/ABI remain version 1. The human-only
controller is bounded and shares HYPERL per-function/global emergency controls.

Local validation passes: 36 core-gpu, 27 core-common, 120 core-mcp, 14 sandbox,
46 network, 260 inference and 133 app tests per flavor: **769 cases, zero
failures/errors/skips**. The first app/core/build/lint run passes in 24m40s;
the required regression and final help/APK/lint run passes in 13m35s. Both Full
flavors build ARM64, x86_64 and universal debug APKs. ARM64 payload inspection
finds the real 105,454,432-byte starter model and HyperL controller classes.
Fatal lint remains enabled: **zero errors/fatals, 350 warnings and 17 hints per
flavor**. Nine crawler unit checks pass using the existing crawler virtualenv;
system/bundled Python initially lacked FastAPI. No live crawler/device proof is
inferred. Offline HTML help and its APK asset are byte-identical; the feature
map validates 75 areas, 38 durable operations and 33 modules.

At that checkpoint no APK had been installed on a physical phone; single-phone
tests have since resumed as recorded above. App GPU/NPU execution, distributed
HyperL jobs, SDK publishing, signing,
installation/lifecycle/thermal acceptance and independent security review remain
gates. Standalone desktop installers and Radeon evidence are separate from this
app port. [Use cases and boundaries](docs/hyperl/APP_AND_LIBRARY.md) explain it.

## Current publication validation (2026-10-07)

Final combined validation **passes** at source `2e37dcd` (Full production code
unchanged from `db3aaed`; Play Review overlay fix at `53ac70c`). Both Full flavors
and Play Review APK/AAB build. All **639 targeted unit tests** pass: 8 audit,
65 cloud, 46 network, 260 inference and 130 app per Full flavor. No failures,
errors or skipped tests in these suites. Android audit instrumentation passes
on API35 x86_64 (1 test, 9.343 seconds).

Full lint: **0 fatal/errors, 348 warnings and 17 hints per flavor**. Play Review:
**0 fatal/errors, 351 warnings and 17 hints**. `abortOnError=true` remains enabled.
Final log: `../meshlit-validation/release-final-validation.log` (BUILD SUCCESSFUL,
6m32s). Static Review checks pass for removed permissions/services, policy-copy
agreement and 23 ARM64 libraries with 16 KiB ELF LOAD alignment. Actual 16 KiB
runtime/AAB testing and Play approval remain open.

Earlier failure logs are retained: unavailable `android-37` package (fixed to
`android-37.0`), stale duplicate incremental Review resources (cleared), source-
analysis interruption, Review overlay telephony lint (fixed explicitly) and
transient test port bind conflicts (bounded fixture allocation/reuse, TLS/pin/
authentication assertions preserved). These failed runs are not final evidence.

Final V1 Chat, Models and Monitor were inspected on the emulator; the real bundled
starter was loaded and the runtime ready. Normal cold launch succeeded in 7.406s
once Gradle stopped; two launches during concurrent lint had startup ANRs. A visual
loader-animation capture and physical startup performance remain unverified.
See `../meshlit-validation/beta-ui-results.json` and `reference-ui/beta-*.png`.

The source includes actual-state boot animation/loader, compact Models/Monitor
status cards, both-build legal acceptance, encrypted optional audit export and
corrected PCAPdroid consent intents with bounded classic-PCAP imports. The legacy
built-in VPN dropped traffic without forwarding: it is disabled in Full and removed
in Play Review; companion live capture is still untested. Blue Team,
forensic, root/Magisk and other Security Lab tool sources were reviewed and pinned;
the companion assessment adapters remain plans. No listed security tool was
installed or run. Native phone sharding/recovery and hosted Grafana proof remain
open. Physical Samsung was not attached; only API35 x86_64 emulator is available.

## Audit telemetry and publication continuation

Source wires Settings → Audit and telemetry: opt-in encrypted bounded history,
source/actor/outcome/time filters, JSONL/CSV export, real process-lifetime Android
samples and typed human/agent command outcomes. Optional OTLP/HTTP traces/metrics
use an explicit HTTPS base URL and encrypted endpoint-bound headers. SDK exporters
close on replacement; collection/export boundaries exclude content/secrets and
strip exception events. A collector recipe and Grafana dashboard template are in
docs/observability/. No hosted Grafana account or complete fleet coverage is claimed.

Eight core observability tests pass, including actual loopback HTTP/protobuf trace
and metric receipt, private-text exclusion, retention and committed-write failures.
The final Android encrypted-journal test passes; see
`../meshlit-validation/audit-android-final.log`. Final full lint passes in all three variants. This is bounded best-effort
observability, not signed/transactional compliance auditing. Native phone sharding,
replicated recovery and vendor SDK telemetry opt-out remain separate open gates.

Publication includes a rewritten evidence-based README with real screenshots,
live repository badges, IMON credit, contribution forms and llms.txt discovery.
Source stays Apache-2.0; third-party notices remain. Repository metadata/topics are
published. Source is pushed to `sabbirimon/meshlit-v2/main`; destination history
is preserved as an ancestor. The About line and banners say “Many nodes. One mind.”
Hosted CI passes at `2e37dcd` (run 37536692867), using the actual
`android-37.0` SDK package. Historical commit trailers remain in Git history;
GitHub sidebar account association is independently controlled by GitHub.
Ranking is not guaranteed;
no external promotional posts or invented adoption is claimed. Beta release
assets are published at [https://github.com/sabbirimon/meshlit-v2/releases/tag/v2.0.0-beta.1](https://github.com/sabbirimon/meshlit-v2/releases/tag/v2.0.0-beta.1) as prerelease **v2.0.0-beta.1**,
targeting `ad2d3a86f5060ace52c1b46c7a5501253dcc01f7`. All eight uploaded assets have matching GitHub SHA-256 digests:
four Full/Review ARM64/x86_64 APKs, Review AAB, notes, metadata and checksums.
`../meshlit-validation/github-beta-publication-results.json` records verification.
The owner stopped for sleep, then explicitly requested saving and APK upload.
That upload is complete; all other work stops until the owner resumes.
Read `docs/SESSION_HANDOFF.md` before resuming.

## Agreements and Play review continuation

Both flavors now have an installation-local, versioned Terms/Privacy gate and
persistent offline policy pages in Settings. Application-owned SDK initialization,
startup loading, bootstrap and audit startup wait for acceptance. Android grants,
agent scopes and optional telemetry remain separate. Agreement preferences are
excluded from backups; old versions require renewed acceptance. Tests cover both
choices and persistence/version invalidation.

`playReview` supplies a separate debug-signed, non-debuggable APK and AAB candidate.
The narrower manifest removes autonomous Accessibility/VPN services, SMS, broad
storage/media grants, battery-exemption requests and Termux command permission.
Runtime controls cannot re-enable Android autonomy. Missing operator release keys
now produce unsigned release output rather than silently using debug signing.
`docs/PLAY_DISTRIBUTION.md` tracks AI reporting/prevention, SDK data flows, private
privacy contact, production identity/signing and actual Play/device review gates.
No Play compliance certificate or store upload is claimed.

## Latest verified UI checkpoint

The reference layout removes duplicated Settings headers/insets and the Appearance
banner. Chat uses a centered welcome, pale blue/cyan glow, compact model selector,
rounded composer above the keyboard and real Copy/Share actions. Models puts actual
models/import/search before optional device/startup details. Font and color controls
remain persisted; retained legacy tools still need individual redesign.

Both debug variants build; **128 app tests per variant pass**, with **0 lint
errors, 342 warnings and 17 hints per variant**. Evidence:
`../meshlit-validation/reference-ui-final-build.log` and `reference-ui-results.json`.
Final APK screenshots cover Chat, Settings, Appearance and Models. Earlier UI
iterations exercised light/dark keyboard placement, 320dp width/150% text,
real bundled-model generation and Android Copy/Share (no recipient selected).
Physical Samsung UX and live generated-media sharing remain unverified.

Actual SDK generation attempted its development telemetry endpoint; DNS failed.
No successful transmission or payload is established. This remains tracked in
`docs/remaining-engine-bugs.md`; SDK development mode is not a proven opt-out.
The audit continuation below adds local metadata history/export and optional
OpenTelemetry collector/Grafana integration.

## Previous verified backend continuation

Both debug flavors and instrumentation APK build. Full lint passes with **0 errors,
337 warnings and 17 hints per flavor**, with fatal errors still blocking builds.
Logs: `../meshlit-validation/final-private-browser-validation.log` (shared core)
and `final-bounded-browser-validation.log` (final app/browser).
Unit checks: inference **260**, MCP **107**, cloud **65**, app **128 per flavor**;
SSH **6 passed / 1 live-host test skipped**. No unit failures/errors.

The final API35 x86_64 emulator ran **7 tests in 82.671 seconds, 0 failures/ignored**:
real native worker authentication/context/KV checkpoint tests; three real model/
router tests; Android encrypted-vault repository reopening; a real credential-free
OpenRouter catalog; and actual WebView DOM test pages. Native snapshot occupancy
was 18 tokens, actual prompt reuse **2 tokens**; q8 K-cache snapshot 318,572 bytes
versus f16 415,772 bytes. SDK token/TPS counts remain unknown, not text-chunk counts.
The public catalog returned 80 bounded records; it is not authenticated vendor
account proof. Read `../meshlit-validation/final-emulator-proof.json` and its logs.

The browser has approved-origin bounded sessions, typed status/run/stop commands,
foreground/revocation checks, on-device-only dispatch and suppression of legacy
chat/history broadcasts. Viewport observations are bounded to 80 controls/24,000
serialized characters; oversized links are omitted. DOM fixtures verified stale
controls, password pauses, scrolling, bounds and navigation without site click
handlers. **No successful real-model real-site browser task or physical external
browser session is claimed.** Installed-browser Accessibility scope selection is
separate from the WebView loop. The 135M starter is not a proven browser planner.

Cloud/vault read adapters and reuse, AI text inspection/streaming ZIP tools,
persisted fonts/solid/glass choices and offline illustrated guide/tutorial are
wired. The guide has 19 chapters, 3 conceptual SVG diagrams and 8 reading lessons;
asset/export match. Local HTML visual preview was blocked by Browser Use's file
protocol policy and remains unverified. Large SAF/provider archive tests, actual
credentialed cloud/SSH/OpenClaw/VM/Soup tests, managed IaC and physical-phone
oversized layer execution/replicated recovery remain open gates. No percentages
or production successful stub data are used. The other Android checkout is untouched.

## Implemented in source

| Workstream | Source behavior | Current boundary |
| --- | --- | --- |
| App UI/settings | Shared chat/history, Models, Monitor, Network, Tasks, Logs, Settings/Tools; Basic/Advanced search; saved colors, fonts, text size and constrained-device solid/glass surfaces | Every retained legacy tool is not fully redesigned; final device UX checks remain |
| Model management | Actual pinned 135M starter, SDK/verified HTTPS downloads, SHA/atomic install, resumable transfers, multi-SAF import, remembered startup/load/unload | Real bundled emulator load/generate/unload now passes; physical phones pending |
| Model tuning/device identification | Real Android OS/ABI/RAM/storage/thermal/hardware readings, resource admission, GGUF metadata, native CPU context/KV/thread controls | SDK-managed context/GPU controls stay explicit/unknown; vendor plugins unavailable |
| Offline/online chat | Saved conversation options; encrypted OpenAI/compatible/Claude/Gemini profiles, real discovery/requests and usage-based cost estimate | Paid calls need operator credentials; online replies currently buffered |
| HF models/pricing | Revision-pinned Hub artifacts, encrypted access token, live router offers with source/time, search/free filter and provider-pinned price selection | Public catalog does not grant free/gated model inference or account entitlements |
| Human/agent control | 38 typed operations, encrypted durable local jobs, idempotent admission, scopes, bounded execution/status/cancel/retry; actual tools inventory | Fake Healthy AgentRuntimeStub removed; external-agent interoperability pending |
| Tasks/workspace | Durable tasks/subtasks, priority/tags/dates/search/bulk changes; bounded offline CodeMirror files and SHA write preconditions | No distributed claims/recurrence, full compiler/debugger or task execution from metadata |
| Pairing/web/API | Native worker QR/manual verification; optional TLS enrollment/approval/scopes/revocation; approved control groups | Control membership does not authorize native compute; physical LAN checks pending |
| Cloud/vault | AWS/Azure/DigitalOcean/GCP/OpenRouter/custom read adapters; resource/cost dashboard; encrypted environment references; independent human/agent controls | Authenticated accounts, OAuth, deployment and broader service adapters pending |
| Native recovery | Actual encrypted native CPU KV snapshots; committed local job/task records | Replicated journal, fenced failover and portable/RPC KV pending |
| Native layer execution | Actual CPU coordinator/workers, fresh offers, memory-weighted layer placement and authenticated pinned TLS | Desktop two-worker proof exists; physical-phone/oversized-model proof pending |
| Power/costs | Actual battery/thermal/network sensors, session estimates/export and saved transfer/new-load policies | Whole-device estimate; unknown sensors remain unknown; physical power validation pending |
| USB/OTG/storage | Actual descriptors/classes/permissions, mounted storage and SAF grants | No universal serial/GPU/camera driver; hotplug tests pending |
| SSH | JSch 2.28.7, mandatory host-key pin, encrypted credentials, bounded exec/cancel and per-host agent opt-in | Live server tests, PTY/SFTP and automatic deployment pending |
| Firewall | Validated persisted port/address policy wired to new legacy/control/RPC connections | Private IPv4 inbound app listeners; no OS-wide/outbound firewall |
| Portable settings | Strict non-secret schema-v1 export/import, preview, local preflight and partial-apply reporting | No trust, secrets, permissions, delegation or distributed transaction transfer |
| OpenClaw/autonomy | Gateway client, scoped signed Android-node adapter, optional loopback model provider, opt-in allowlisted Accessibility actions | Live gateway and physical consent/stop/revoke tests pending |
| Media/IoT | Main media settings; bounded image import/phone-camera thumbnail; existing voice wrappers; Pi/MCU/sensor/radio categories/role claims | Compatible media models/backends required; CCTV/UVC/MCU/radio adapters planned |
| Browser | Real local-model observe/act loop in visible WebView, 38-command backend browser controls, origin/site/agent permissions, deadline/limits/Stop; installed external-browser Accessibility scope selection | Real-model real-site task and physical Chrome/Samsung Internet tests pending; sensitive workflows stay human |
| Files/guide | Granted-storage browsing; bounded AI text inspection; streaming ZIP/unzip with safe paths, limits, cancellation and cleanup; 20 offline illustrated chapters and eight reading lessons | Large SAF/provider tests and interactive execution walkthroughs pending; browser preview of local HTML blocked |
| Terminal/VM/crawler | Optional bounded terminal/runtime/QEMU/SSH/VNC paths; scoped Crawl4AI companion | Real binaries/guest/physical runtime tests still required |
| Future platforms/recovery | Capability interfaces and detailed vendor/OS, journal/lease/checkpoint and internet federation plans | Linux/Windows/macOS/HarmonyOS apps, portable KV and automatic cluster failover not implemented |

## Latest completed validation

Sequential native/checkpoint and Cloud/vault validation is in progress. The updated
source, contracts and acceptance boundaries are recorded in BUILD_MILESTONES.md,
docs/native-checkpoints.md and docs/cloud-and-credential-management.md. The entries
below are historical checkpoints until the current evidence is appended.

- `../meshlit-validation/media-configuration-validation.log`: **BUILD SUCCESSFUL in 2m 49s**.
  Both app flavors and V1 instrumentation APK assembled.
- Core inference: **250 tests**; core MCP: **103**; firewall: **17**; SSH: **6**;
  training: **27**; app: **115 per flavor**. All report zero failures/errors/skips. Machine-readable
  result: `../meshlit-validation/test-results-2026-10-06.json`.
- Earlier sandbox **8**, network **40** and crawler **9** checks passed. They are
  earlier checks, not a new full-module run after every current source addition.
- Map validation: **52 features, 28 operations, 33 modules**, referenced paths checked.
- Desktop native RPC: `../meshlit-validation/native-rpc/proof.json` records two
  real worker processes, nonzero allocations and 32 deterministic tokens matching
  the local baseline. `physical_phone_proof=false`, `oversized_model_proof=false`.
- Actual public HF router fetch: **136 models, 317 provider offers, 206 priced
  offers, zero explicit free offers** in this captured catalog. No fake free row.
  Evidence: `../meshlit-validation/hf-public-catalog-evidence.json`.
- Real bundled asset: **105,454,432 bytes**, SHA-256
  `2e8040ceae7815abe0dcb3540b9995eaa1fa0d2ca9e797d0a635ae4433c68c2d`.
  APK contents were hashed, and the updated x86_64 APK installed on the API35
  emulator. Binary model/APKs are ignored by Git.

## Resolved startup regression and emulator proof

The earlier bundled test timed out at **180 seconds**. Buffered bounded GGUF
metadata parsing now resolves the observed startup delay: tokenizer-sized arrays
no longer require many tiny storage operations. Three regression tests cover
later metadata, truncated scalars and oversized arrays. Both flavors and the
instrumentation APK rebuilt (**BUILD SUCCESSFUL in 5m 23s**).

The same real bundled model now passes load → generate → unload in **8.723 seconds**
on the Mac's API35 x86_64 emulator. SHA-256 matched the pinned manifest; native
logs identify the actual 0.13B model and context 2048. The generated text was
`Hello, hello, hello.`. Evidence: `../meshlit-validation/bundled-model-emulator-proof.json`,
`bundled-model-emulator-pass.log` and `bundled-model-native-evidence.log` in that
same validation directory. Earlier failures remain saved; this is emulator proof,
not a physical-phone, model-quality or oversized-model result.

Native logs reported **6 generated tokens**, while the existing wrapper reported
**3 streamed text events as tokens** in that earlier wrapper. Chunk counting has
now been removed. SDK terminal counts still lack reliable provenance and are
reported as unknown; standalone native counts use actual metadata. See `docs/remaining-engine-bugs.md`. Current UI inspection confirms optional
permission setup, navigation and main Settings render; screenshots are under
`../meshlit-validation`. This is not acceptance of every legacy screen or feature.

Historical environment/media lint finished (**BUILD SUCCESSFUL in 17m 47s**) with
**51 errors, 330 warnings and 17 hints per flavor**, `abortOnError=false`.
`docs/lint-findings.md` and `../meshlit-validation/lint-summary-2026-10-06.json`
record its scope/results. The small buffered-parser follow-up came afterward;
that report predates the current source corrections. A subsequent full fatal-gate
lint pass found zero errors, 334 warnings and 17 hints per flavor. Cloud/vault
changes require their own final lint verification.

## Remaining implementation and acceptance

1. Preserve the resolved startup behavior, obtain trustworthy SDK-native token usage
   and prove physical-phone generation/stop/unload/reboot. Verify public/gated
   download, multi-import, interruption, storage,
   memory and power-policy failures on named phones.
2. Execute a genuinely oversized model across at least two physical phones:
   allocations, token correctness, latency, thermal/power, cancellation, loss and
   reconnect evidence. Desktop workers cannot substitute for this gate.
3. Build replicated compact task/session journals, fenced coordinator epochs,
   task leases, selected heavy-file holders and committed checkpoint replay.
   Portable KV export/import needs native compatibility checks. Automatic recovery
   after one/two node crashes must be demonstrated before it is advertised.
4. Validate current SSH, web/TLS/QR, OpenClaw, accessibility, permissions and
   optional native terminal/VM paths against real external hosts/devices.
5. Implement verified Linux/Pi companions, MCU telemetry/actuation firmware,
   CCTV/UVC/live audio and two-way radio adapters. Record drivers, actual hardware,
   scopes, rate/RTT, loss, revocation and stop results. RX-only is not TX support.
6. Implement actual accelerator adapters and platform apps one target at a time.
   SoC names and future settings reserves do not prove CUDA/NPU/vendor execution.
7. Implement cross-cluster task handoff and desired-state deployment after the
   real resource, durable lease and network-partition contracts exist.
8. Complete UI inspection and legacy tool modernization, richer settings indexing,
   chat export, interactive execution tutorials and IDE toolchains; reduce remaining lint warnings and validate release gates.

No production fake responses/devices/transfers/metrics/costs are acceptable.
Unsupported paths must report unavailable rather than fabricate success.

## Other Android checkout and continuation

`/Users/code/AndroidStudioProjects/mllm` source/Git were not edited. Only the
requested `MESHLIT_BUG_AUDIT.md`, `MESHLIT_FIX_GUIDE.md` and
`MESHLIT_UI_REDESIGN_GUIDE.md` were written there; copies are in `../meshlit-handoff`.
`docs/old-android-reuse-review.md` records reuse decisions.

Read `AGENT_BUILD.md`, `docs/layer-pipeline-and-recovery.md`,
`docs/online-power-peripherals-and-configuration.md`,
`docs/declarative-federation-roadmap.md` and `docs/media-iot-and-radio-nodes.md`.
Record date/commit, changed contracts, exact checks and evidence paths after work.
Never convert a UI control, DTO, unit pass or host proof into physical-device proof.

## Router/media execution evidence

Scenario rules, single/chain/compare modes, chat recipe selection and scoped MCP
route calls are wired. Real instrumentation executed two distinct installed local
models in a sequential chain and verified bundled/imported model generation:
three tests passed in 13.823 seconds (`../meshlit-validation/router-and-bundled-emulator.log`).
This proves single-device model routing; physical phone sharding and paid media
outputs remain separate gates.

## Latest router, media, behavior and training checks

Both flavors and V1 instrumentation assembled with the latest settings/router/media
source (`behavior-training-validation.log`: BUILD SUCCESSFUL in 2m 22s). Follow-up
training availability/gradient checks rebuilt both APKs successfully in 29s/10s;
`training-final-tests.log` passed 27 core-training checks. Current totals are 250
inference, 27 training and 115 per app flavor, zero failures/errors/skips. Earlier
MCP/firewall/SSH totals remain 103/17/6. The feature map has 52 referenced features.

The updated API35 emulator passed **three real model tests in 13.823s**: configured
TinyStories → bundled SmolLM2 chain, actual bundled load/generate/unload, and actual
imported model execution. Evidence: `../meshlit-validation/router-and-bundled-emulator.log`,
`router-real-model-outputs.log` and `router-and-bundled-emulator-proof.json`.
This is one-device sequential multi-model routing, not phone layer sharding.

Custom local model instructions are saved encrypted and default off. The optional
Soup 0.75.0 SSH host companion/UI provide actual-process job supervision/status/logs
and acknowledged cancellation. Ten Python companion contract tests passed.
The legacy synthetic-gradient/benchmark path is disabled; fake loss/peer deltas
and silent missing-desktop-gradient success are removed. Android training remains
unavailable. The local Soup diagnostic reports the package is absent; **no real
Soup training or trained-quality result exists**. Read
`docs/local-model-behavior-and-training.md` and `companions/training/README.md`.
Online paid vision/image/speech/video outputs and physical SAF behavior still
need operator/device acceptance. Their offline protocol checks are not live proof.

## Samsung physical test preparation

Owner authorized testing a connected Samsung. USB discovery identifies Samsung
and an ADB interface, but ADB 37.0.1 lists only the emulator. Its Mac log reports
`Unable to create an interface plug-in (e00002be)`. Owner restart/authorization or
wireless pairing is pending. No physical-phone tests are claimed yet. Test scope,
preservation rules and exact model evidence gates are in
`docs/physical-device-test-guide.md`. The updated APKs are in `../meshlit-install`.

## AI-assisted repair request

The owner requested diagnosis and evolution using local/online AI and web evidence.
`docs/AI_REPAIR_AND_EVOLUTION.md` records the bounded repair and isolated source-patch
workflow. This is a design milestone, not an implemented autonomous repair service.
Existing resume/retry/local checkpoint features must retain their narrower labels.

## Boot loader, hero cards and distribution split

The UI continuation adds an animated Android 12+ launch icon and an actual-state
Compose loader across supported Android versions. SDK initialization and startup
model loading drive the status; no timer or fabricated percentage marks completion.
Open app while loading bypasses the overlay without declaring the model ready.
Models and Monitor gain compact theme-aware hero cards with observed status;
Appearance and chat keep their compact reference layouts. These additions require
final rebuild/device verification before the beta assets are uploaded.

The owner explicitly wants two distributions: GitHub Full retains implemented
advanced features with their separate grants; Play has a narrower review manifest
and must meet its documented remaining gates before production publication.

## Hardware and authorized Security Lab request

The owner requested deeper hardware/core access and Blue Team/Red Team capabilities.
The capability-probed, scoped lab design is in
`docs/SECURITY_LAB_AND_HARDWARE_ACCESS.md`. Existing bounded DNS/TCP checks and runtime
plans are distinct from a working penetration-testing suite. Rooted physical-device,
VM, eBPF/perf, driver and process-tree cleanup acceptance remains unverified.

## Linux distribution and lab tool request

Alpine/Kali/Parrot/Ubuntu/licensed RHEL/custom profiles and optional Metasploit/lab
packages are documented in docs/LINUX_DISTRIBUTIONS_AND_LAB_TOOLS.md. These are
provisioning requirements, not installed APK assets or verified guest executions.
Current runtime plans require supplied compatible binaries/rootfs/images, with
restricted QEMU networking and ephemeral disk snapshots.


## Agent gateway and VM-gated lab continuation — 2026-10-07

Implemented an authenticated, manually started loopback gateway with buffered LLM,
stateless MCP JSON-response and A2A model-task subsets. Four Settings destinations
provide gateway configuration, manual commands/instructions, security assessments
and guest package lifecycle operations. Details and explicit outstanding milestones
are in `docs/AGENT_GATEWAY_AND_SECURITY_LAB.md`.

Security Lab and package actions require an SSH-ready VM on both root/non-root
phones. Root/PRoot/chroot alone cannot unlock the lab. Assessment grants bind to the
VM session; agents have separate expiring grants. Original read-only APK/PCAP
companions and optional tshark are implemented; other cyber tools remain planned.
Manual guest package managers and limited delegated pip are implemented; guest-root
is explicitly human approved. Guest internet is opt-in while stopped and applied
on next boot. No bundled Linux distro, Android Rust gateway or physical-device
qualification is claimed. Source, APKs and final validation notes belong to the
2026-10-07 continuation outputs, separate from the frozen earlier beta.


## Remaining-build continuation and GitHub push — 2026-10-07

The initial gateway/lab source was published to sabbirimon/meshlit-v2 main at
65eedca, preserving the newer contributor README commit. This next increment adds
explicit persistent qcow2 writes (ephemeral remains default), checksum/size-verified
VM setup artifact import from storage/HTTPS, a human-only bundled-companion setup
action, strict VM SSH port/session binding, and a bounded read-only fsstat adapter.
Imports never execute/unpack content. Tool process output/deadline failure contracts
and staging corruption/truncation/cancellation are tested separately from actual
phone/guest/provider acceptance, which remains open. Final build evidence is in the
2026-10-07 remaining-build outputs; do not claim the full protocol/cyber roadmap done.

## Continuation source and scope — 2026-10-08

Source is based on `77ac214`; physical-device testing remains paused and no live
cloud/provider/SSH account profile exists. Remaining areas 2–8 have additional local
implementation and explicit acceptance boundaries in `docs/CONTINUATION_2026_10_08.md`.
New work includes fixed signed crash-fault replica journal/manual metadata, authenticated
JSON MCP/A2A connectors and unified route dispatch, persisted managed stop/capacity
controls, original cyber metadata adapters, optional Terraform/storage/DSP companions,
SDK/topology observations and platform/driver/kernel qualification contracts.

Meshlit is intended as dynamic AI software across hosts/environments; phones are one
client. Current Android APKs remain Android applications. Hardware/OS installers,
privileged backends, GPU/NPU/FPGA execution and native transport integration require
actual implementation and qualification. HyperL originally lived on
`cdb06b6` based on `77ac214`. The owner merged its experimental
source into `main` through PR #1 at `851576b`. The earlier `cecd2d9` APKs predate
that merge; subsequent merged-source artifacts include the CPU library in
`core-gpu`, without an app workflow or native accelerator loader.

Real CPU native-host comparison uses the existing pinned binaries and a 19,077,344-byte
model (SHA-256 `66967fbece6dbe97886593fdbb73589584927e29119ec31f08090732d1861739`).
CPU baseline and two actual RPC worker buffers produced identical output. This is
same-host loopback evidence: no TLS, oversized model, independent-node or phone proof.

The optional node companion supports HTTP keep-alive and TCP_NODELAY. A real
authenticated same-host loopback benchmark on macOS/x86-64 used 20 warmups and 200
samples: p50 **425.779 µs**, p95 **520.665 µs**, p99 **643.717 µs**, maximum
**960.535 µs**, population deviation **61.015 µs**. This includes application/auth/JSON
and actual OS/storage probe work. No physical NIC, one-way, load, TLS, RDMA, hardware
timestamp or HFT performance is qualified. See `scripts/benchmark-node-network.py`.

Original Python suites: **30 pass** (13 cyber, 5 node, 3 actual installed Terraform
local plan/apply tests, 9 crawler). Terraform tests exercise only disposable local
`terraform_data`; no cloud account or infrastructure deployment is implied.

Final namespace/protocol revalidation **passes in 26m03s**. It rejects ambiguous
trailing-underscore route IDs and classifies by enrolled protocol. Both Full APK
flavors and Review APK/AAB build. Across the targeted Android suites, **869 pass,
one opt-in SSH fixture test skips, zero failures/errors** (870 total cases). The
MCP suite has 120 cases; both app flavors have 130 each. The preceding combined
check covered unchanged common/GPU/federation/SSH/cloud/sandbox/network/inference
suites; the final check rebuilt/retested MCP and both app flavors and all artifacts.

Full lint: **0 fatal/errors, 350 warnings and 17 hints per flavor**. Review lint:
**0 fatal/errors, 353 warnings and 17 hints**. The two new KTX style suggestions
concern preference writes whose commit result is explicitly checked for durable
policy saves. Fatal lint remains enabled. Final Review static checks pass for
permission/service removals, legal asset/source agreement and native ELF 16 KiB
alignment; runtime/device/AAB/Play acceptance remains open. Older APK/lint evidence
above is historical and must not be assigned to this source revision. Live SSH's opt-in fixture check remains explicitly skipped
without `MESHLIT_LIVE_SSH_DIR`. No physical or live-provider acceptance is inferred.

Final check logs: `continuation-current-final-build2.log` (combined pre-fix source)
and `federated-protocol-final-build2.log` (final affected source). Failed/interrupted
attempts remain in the local work directory and are not success evidence. Final
source did not change after validation except documentation. The separate HyperL
source commit `cdb06b6` passed 27 core-gpu checks, including actual host Clang execution;
that pre-merge validation does not qualify GPU/NPU/RISC-V/kernel hardware. The
owner subsequently merged its source into `main` through PR #1 at `851576b`.

## Owner-merged HyperL revalidation and standalone delivery — 2026-10-08

Merged source `851576bdd0c9daaea71f32f5daac8720671c6453` passes the combined
local JVM/APK/AAB/lint check in **1h 2m 52s**. Across 11 targeted suites:
**878 cases, 877 pass, one SSH fixture skip, zero failures/errors**. Core-gpu now
has 32 cases including the eight HyperL foundation checks; the actual host Clang
check passes without a skip. Both Full variants and Review APK/AAB build. Full
lint remains zero errors, 350 warnings/17 hints each; Review zero errors,
353 warnings/17 hints. Final static Review manifest/legal/ELF checks pass.

The fresh artifact set identifies source `851576b` and includes the merged HyperL
CPU library without an Android app workflow or accelerator loader. The earlier
`cecd2d9` counts/artifacts above are historical. GitHub merge CI run 37691300013
also passes; the owner's earlier pending PR status is not a final failure.

Standalone [HyperL](https://github.com/sabbirimon/HyperL) is separate, with a
published CLI/GUI alpha, memory-aware CPU admission and encrypted streaming
datasets. Its source `0203267` passes local 24 JVM, one C CTest and two installer
checks, skipping one actual GPU check because the host has no available OpenCL
GPU. Standalone CI run 37697211217 passes Ubuntu, Windows and macOS build/test
jobs. The owner requested a more polished UI and built-in developer tools; those
workbench/editor changes and detailed IDE plan evolve in the standalone repo.
Full SDK, real native mobile/accelerator, profiler/debugger, tensor/model and
distributed/telecom execution remain later gates. Physical-device tests stay paused.

## Reply presentation, token controls and search continuation — 2026-10-08

The owner resumed physical Samsung testing. The shared modern interface removes
the four app bottom tabs while retaining the searchable sidebar destinations.
Native bounded Markdown blocks, full reply reader, themed emphasis, preserved
emoji, selectable/wrappable code, tables and explicit-data charts replace the
single large reply card. The existing default local model, prompt/history and
streaming engine remain in place. Token settings persist per conversation; rates
use authoritative runtime counts and unknown SDK usage stays unknown.

Build 35 passes both Full app suites/APKs/lint and Play Review APK/lint. The
retained targeted JVM set has 856 cases with no failures/errors/skips. Two actual
USB UI tests pass in 27.701 seconds, covering reader/rendering controls plus
Cancel, Save, persistence, reopen and restoration. A separate fresh real model
UI test on build 34 passes in 92.336 seconds, including full pinned 105,454,432-byte
download/checksum, Load, Send and Unload. Details, hashes, individual wall times
and remaining gates are in `docs/DEVICE_TESTING_2026-10-08.md`.

Global/local chat search, imported article indexing, separate human/agent web
grants, fixed Brave API search and read-only approved device settings are added
in source. Manual remains the output default; Automatic cluster budgeting uses
only a recent authoritative native whole-cluster rate, the human ceiling and a
bounded context allocation. No rate is inferred from characters, memory, GPU
inventory or added device counts. Search and cluster contracts are passing in
build 36; final affected-source/UI validation is still recorded separately.

Standalone HyperL `dev` points to `67b30e0`. The owner's open PR #2 into `main`
has 28 successful checks, three skipped publication checks and none pending or
failed as observed at 15:29 UTC. It is unmerged; installer build success is
distinct from signing, notarization and actual platform installation.

Final build 37 passes the affected-source JVM/APK/lint set in 27m25s. The retained
targeted set totals 887 cases without failures/errors/skips, with unchanged
common/GPU evidence explicitly retained. Three actual Samsung USB UI tests pass
in 41.072s, including eleven local search checks; the clipped Web category from
the failed build-36 attempt is corrected with wrapping chips. A fresh real model
UI test on the same V2 build passes in 87.193s, verifying all pinned model bytes,
Load, non-empty local generation and Unload. Review static checks pass; live web,
remote settings, physical cluster, microphone and new wireless tests remain
separate gates. Exact artifacts, timings and limitations are recorded in the
device ledger. Human grants and the owner's selected chat/options are preserved.

## HyperL alpha.6, Core Candidate and bidirectional SSH — 2026-10-09

Build 38 integrates the separately licensed `core-hyperl` alpha.6 module with four-ABI
native C99 preprocessing, precise sum, twelve recipes and bounded encrypted
dataset import/verification/rekey/export. The human-only workbench is optional;
ordinary local model, prompt/history, streaming and modern reply UI remain in place.

Core Candidate installs independently from Experimental and blocks advanced
operations, hosted routes and model-directed tools. Shared inactive dependencies
remain, and development SDK network behavior is still a production privacy gate.
The owner's ordered three-stage/device-category qualification plan and supplied
architectural evaluation review distinguish implemented behavior from proposals.

Experimental supports both SSH directions: encrypted persistent host identity,
public-key scopes, private/loopback human-started lease and bounded JSON commands;
outbound profiles retain mandatory pins and explicit agent action allowlists.
Committed default-off VM agent permission, immediate revocation, registered work
cancellation, global/profile/remote checks and bounded local tool plans are wired.
Agents cannot configure keys/permissions or use human root/app-diagnostic paths.
A compatible installed runtime, trusted bootable guest and verified guest identity
remain necessary; no VM is bundled or automatically installed.

Final affected-app validation passes in 16m18s; final doc/notice packaging in 2m04s.
Retained targeted JVM evidence totals 894 cases: 893 pass, one older optional
external SSH fixture skip, zero failures/errors. Real TCP SSH denial/revocation/Stop
tests pass, as do host JNI, sanitized C contracts/4,096 seeded cases, nine crawler
cases and provenance/feature checks. All three APKs/lints pass with zero errors;
warning/hint counts and exact hashes are in docs/VALIDATION_BUILD_38.md. Core is
non-debuggable, with separate package/consent/keys and the expected three services.
Developer signatures, full pinned model/notices/policy/guide equality and four-ABI/
24 ARM64 ELF plus ZIP 16 KiB packaging pass. Production signing and device runtime
acceptance are not asserted. Notices version 2026-10-09.1 require fresh human
acceptance without changing optional grants.

ADB has no connected device: build-38 instrumentation compiled but was not run.
Samsung build-37 proof remains historical. Windows/Xiaomi configuration, physical
SSH/VM/lifecycle/thermal/privacy, multi-phone recovery and Internet client tests
remain gates. Final universal installers/test APK are kept outside the checkout;
0.963 GiB of duplicate generated ABI installers was reclaimed. No source, owner
keys, model assets or earlier retained fallback installers were deleted.

## Paused source backup — 2026-10-12

Owner authorized a GitHub checkpoint on `feature/peering-ui-2026-10-12`, separate from main. This saves the incomplete Android/desktop continuation and future build plan; it does not qualify or release the current changes. See docs/PEERING_UI_HANDOFF_2026-10-12.md.

## Android device inventory and pairing — 2026-10-23

The modern drawer now gives Devices its own workspace entry. Its device list shows actual Meshlit advertisements in compact rows with claimed name/model, address, discovery category, search and filters; detailed IDs and fingerprints expand on demand. Networking retains transport, relay and firewall controls. A QR review offers Verify & connect now, Save for later and Reject. Pairing progress remains visible through identity checks, owner approval, success or failure. Incoming approvals remain explicit. Saved QR inventory and bounded pairing inbox/history are also exposed. Successful receiver-side renewals now post an optional, rate-limited pairing notification. The Android legacy forwarding registry now receives the TrustStore, correcting a post-handshake false failure.

Samsung SM-A207F and Xiaomi M2101K7AI ran Meshlit Experimental with mutual local discovery on the same Wi-Fi; vendor/model surfaced through NSD. Both hosted identity endpoints responded to a malformed challenge with the expected HTTP 400 rather than the former firewall 403. Samsung showed a verified and approved Xiaomi entry after handshake, but this revision's new QR decision/progress UI and Xiaomi renewal notification still need final phone acceptance. The list covers Meshlit advertisements only; general LAN inventory, remote relay completion and heavy-model sharding are not qualified by these checks. Current work remains a beta branch pending final build, lint and artifact publishing.

## Samsung installed-app follow-up — 2026-10-26

On SM-A207F / Android 11 API 30, owner accepted first-run notices. VPN dashboard navigation, default-off state, real active-network observations and missing-Tailscale error were checked. Two new device tests pass for Android observations and actual Keystore-backed journal reopen/interruption/credential transactions. HyperL device-test runner correction is pending. [Sanitized evidence](docs/desktop/evidence/samsung-vpn-g1-validation.json). No live Tailscale or paid account proof. The owner requested GitHub progress checkpoints after validation.

## Prerelease continuation — 2026-10-26

Four-platform prerelease preparation: owner selected Android, macOS, Windows and Linux. Windows/Linux CI now builds MSI/DEB client packages with commit/checksum/scope metadata; Intel macOS uses the offline engine packager with explicit version parameters. No new installer qualification or release is claimed yet. Samsung HyperL native comparisons reached storage, exposing getFileStore SecurityException; the Android port now requires owner-only POSIX creation directly, with permission assertions in the device test. Rebuild/device rerun pending. HyperL roadmap and oracle tests saved to GitHub at 0675795.

Samsung follow-up: direct POSIX creation passed import, verify, rotation and owner-only permission assertions; export then exposed an Android hard-link denial. Export now verifies all bytes first, exclusively creates an owner-only destination with CREATE_NEW, and copies with bounded buffers/cancellation, removing incomplete output on handled failure. The adapter exposes the private staging file only after success. The intermediate validation was stopped before source edits; final rebuild and device retest are pending.

## Prerelease device and desktop evidence — 2026-10-26

Samsung SM-A207F final instrumentation: 3 tests passed in 3.227 seconds. HyperL native/reference recipe comparisons, precise reduction, encrypted multi-chunk import/verify/rotate/export and owner-only POSIX permissions passed after correcting Android-denied filesystem inspection and hard-link export. The owner is taking the phone offline; further physical tests are deferred. Usage and credential tests passed; no live Tailscale or paid model account was used.

Desktop CI run 40264273957 passed on macOS, Windows and Linux at source 4452c2b, producing Windows x64 MSI and Linux amd64 DEB. Subsequent application source changes affect Android-only LargeData, excluded from desktop compilation. Downloaded CI artifact checksums match. Windows and Linux installer runtime/release records both identify Java 21.0.12.1; corresponding source is included in the release inputs.

Intel Mac payload from application source 5a2b179: dashboard render inspected; 12 HyperL JNI recipes and precise reduction passed. Real bundled Qwen generation returned 82 tokens, rejected missing authentication and stopped its listener on unload. DMG integrity verification passed; signatures remain ad-hoc/unsigned and not notarized. Package script now accepts a separate pinned llama source tree for exact license verification. Final Android lint and GitHub release publication are pending; physical Windows/Linux installation remains unqualified.

## Final prerelease validation — 2026-10-26

Final Android/Studio local validation passed in 18m43s: both APK assemblies, instrumentation assembly, HyperL JVM tests (18 cases, one native-host skip), Studio distributable and both lints (zero errors, 401 warnings/19 hints each). Nine crawler tests and provenance/document checks passed. Samsung three-case instrumentation and Intel Mac payload checks are recorded in docs/desktop/evidence/prerelease45-validation.json. Four-platform beta.5 draft exists; large asset uploads and final publication are pending.

## Unattended publication handoff — 2026-10-26

The owner asked to continue while away with the Samsung disconnected. GitHub timed out the first concurrent large-file transfer; eleven small/source assets are now uploaded, with source archive digest verified. Android APK and Intel Mac DMG are retrying through independent streaming HTTP/1.1 connections. The redundant Mac PKG remains local-only to avoid a second 1.1 GB payload transfer. The release stays a draft until all thirteen asset digests match. Temporary thread follow-up `finish-meshlit-beta-5-release` checks every 30 minutes, stays quiet on unchanged progress, and must pause after publishing/pushing completion or when human intervention is needed. Final local evidence is saved; publication is not yet claimed.

## Byte-preserving upload recovery — 2026-10-26

Direct large-file retries again returned HTTP 408. No APK/DMG upload or publication is claimed. To preserve the physically tested APK signing identity and exact local Mac payload without another application build, the delivery path now uploads 107 bounded, SHA-256-verified temporary parts to the same private draft. A restricted GitHub Actions relay verifies each part, reconstructs and verifies the complete installers, uploads them without overwriting existing installers, and removes only its manifest-listed temporary parts. The release remains draft throughout. Manifest validation rejects path traversal, wrong release, incorrect totals and malformed hashes. The relay workflow is not yet qualified until it actually runs; existing application build/device evidence remains unchanged. The temporary follow-up now monitors this relay rather than retrying full-file transfers.

## Beta.5 published — 2026-10-26

[Meshlit v2.0.0-beta.5](https://github.com/sabbirimon/meshlit/releases/tag/v2.0.0-beta.5) was published at 06:52:57 UTC as a prerelease, without promotion to latest stable. [The byte-preserving relay](https://github.com/sabbirimon/meshlit/actions/runs/40273491384) succeeded. All thirteen final assets match the local release inputs by exact name, uploaded state, size and SHA-256; no temporary parts remain. Failed starter placeholders were removed before the final verification. The equivalent Mac PKG remains local-only. No application rebuild or replacement signing was needed.

Android/Intel Mac application source remains 5a2b179; Windows/Linux CI source remains 4452c2bc79c96865955b7edd647e5a6a36ce34ce. Release notes retain signing, hardware and provider limitations. Physical Windows/Linux installation, production publisher signing/notarization, live Tailscale and paid-account qualification remain open. This closes delivery, not full product acceptance. Publication evidence is in docs/desktop/evidence/prerelease45-validation.json.


## Android and Studio verification and performance — 2026-11-02

After generated-output cleanup, both Android variants built and passed unit/lint checks.
The expanded library run passed 1,031 cases with four skips; the peer-security JVM
module adds three passes. Studio passed its JVM/Node/runtime checks and was packaged
as a relocatable Intel Mac candidate with explicit Python, Java, model and native
resources. Relocation, SSL imports, real local chats, usage/budget persistence,
wrong-passphrase rejection and native HyperL recipes passed. Desktop computer-control
access was denied, so visual acceptance remains open. No new release was published.

Samsung settings/navigation, chat tools, rendering, search settings, VPN/usage,
knowledge imports, codec and HyperL CPU/storage/editor checks passed. The owner
manually accepted HyperL's optional terms. Real offline speech and a cued microphone
conversation passed; the owner heard the correct answer and reported slow processing.
The confirmed turn took 29.998 seconds from capture end to playback start, including
23.710 seconds in chat/model preparation and generation.

Search fixes preserve saved Brave routing, reject unsupported vendor credential
forwarding and surface DuckDuckGo verification challenges. Live DuckDuckGo remains
blocked by its upstream challenge. Native packaging fixes relocate library identities
and explicitly supplied OpenSSL dependencies while preserving notices.

Performance follow-up: Studio now streams local text instead of buffering a complete
answer. Final real first-text trials improved from 6.50–14.04 seconds to
0.41–2.09 seconds; completion/usage wait for durable settlement. Repackaged local
chat, budget/usage restart and signatures passed.
Samsung SDK short-prompt trials averaged 1.78 seconds, first text 1.09 seconds;
its separate native engine is absent from this APK. Android speech preparation now
overlaps offline output loading with capture, with cleanup/cancellation regression
coverage. Both final builds/lints and 309 app tests per flavor passed. Three
physical startup/Stop cycles and an owner-confirmed spoken turn passed: speech
preparation 19.061 → 10.557 seconds; post-capture reply wait 29.998 → 28.438 seconds.
The model still spends about 24 seconds thinking on that conversation. Original
phone startup/awake/chat preferences were restored.

See [verification and performance](docs/VERIFICATION_2026-11-02.md) and
[current evidence](docs/desktop/evidence/resume-20261102.json). Provider accounts,
optional companions, physical Studio-to-phone SSH, additional devices and accelerator
workflows remain separate gates; catalog coverage is not universal runtime acceptance.

## Adaptive multicore and device/team expansion — active 2026-11-02

Owner approved implementation of the adaptive CPU plan, then requested Overdrive,
Overdrive+, selected app CPU-limit overrides, live process/resource charts and
gauges, optional dynamic alarm notifications, local/external/paired sensor use,
bidirectional device results, dynamic task coordination and multi-device agent
team modes. Pairing and broad settings/function verification follow implementation.
See [active build and remaining gates](docs/MULTIDEVICE_TEAM_BUILD_2026-11-02.md).
Source compilation/core contracts pass for the initial increment; final installation,
full lints, native thread measurements and cross-device/team acceptance are pending.

## 2026-11-02 — Active connected-capability and UX continuation

Owner expanded the adaptive-resource/device-team increment to both Android and Studio, supervised autonomous teams, Agency Agents role adaptation, OpenViking unified context, Google Artemis phone automation, Strata compatibility, discretionary feature pruning and human-facing UI improvements. Current source and explicit live-service/runtime limits are recorded in [CONNECTED_CAPABILITIES_2026-11-02](docs/CONNECTED_CAPABILITIES_2026-11-02.md), [UX_REVIEW_2026-11-02](docs/UX_REVIEW_2026-11-02.md) and the [active multi-device build](docs/MULTIDEVICE_TEAM_BUILD_2026-11-02.md). Old installed APK/Studio artifacts do not yet represent this increment. Final build/lint, physical acceptance, live optional hosts and distributed runtime/fleet-control gates remain open. No new release/publication is claimed.


## 2026-11-03 — Chat effort and action approvals

Both owner-requested controls are implemented in Android Chat and the Code OSS Studio chat composer. Exact model/endpoint capability declarations gate external-model effort; unknown/local runners stay Auto-only. Android offers session-only Ask, Auto approved reads and Selected approved tools, with exact expiring decisions and independent device/OS gates. Studio uses scoped workspace approval modes and mandatory edit review. See [setup and platform boundaries](docs/CHAT_EFFORT_AND_APPROVALS_2026-11-03.md). The first Android suite and isolated HTTP contract tests passed; final build/physical acceptance is recorded separately in the evidence file, without claiming live hosted-provider execution.

Final Android control validation passed: both app suites 341/341, core-mcp 194, core-inference 334, core-sandbox 14 and core-net 46; both APK builds and lints passed with zero lint errors (415 warnings and 19 hints per flavor). Crawler 9 and isolated search companion 7 tests passed. Samsung composer/effort/approval confirmation checks passed; live hosted reasoning and new approval-dialog tool dispatch remain unqualified. Evidence: [Android controls](docs/desktop/evidence/android-chat-effort-approval-20261103.json). Source/docs checkpoint 18c3c13 was pushed to the existing GitHub checkpoint branch at the owner's request; this is source publication, not a new installer release.

## HyperL format implementation checkpoint — 2026-11-06

Standalone HyperL now provides read-only model inspection and a bounded standard-Llama SafeTensors → f32 JAX checkpoint importer. 106 Python checks passed with JAX enabled, plus 5 native checks; Gradle distribution build succeeded. Numerical proof uses synthetic fixtures, not pretrained quality or GPU evidence. Studio GUI import and ONNX/LiteRT/Core ML execution remain pending. See the canonical `HyperL-plan/docs/MODEL_FORMATS_2026-11-06.md` for commands, supported architecture and future adapters.

## Integration validation — 2026-11-14

The full Studio extension suite passed **235 tests**, zero failures/skips. New
checks cover the actual loopback catalog HTTP request, source selection, rejected
remote HTTP/missing credentials, setup cancellation, dashboard busy/error handling,
companion health and bot export contracts. HyperL passed 121 Python tests with JAX
and four logical CPUs; Gradle test/installDist/distZip succeeded. These are source,
protocol and packaging checks, not live Suparagent/Mesh execution or native UI
acceptance. [Evidence](docs/desktop/evidence/upstream-integrations-20261114.json).
