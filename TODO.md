# Meshlit current implementation and acceptance queue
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

The [desktop release guide](docs/DESKTOP_RELEASE.md) covers four portable targets. [ARTEX review](docs/ARTEX_REPORT_REVIEW.md) now has a local draft and an explicit counts-only HTTPS request. The standalone app supports memory-aware loading of additional GGUF workers and switching the active chat. Mobile and the earlier VSIX have separate capabilities.

Next, measure memory under simultaneous long requests, test a consented staging provider and qualify a lower Linux and Apple silicon runtime baseline. Check the extracted app on every target before promoting the release. Simultaneous model residency does not imply parallel decoding or distributed inference.

## Next-agent acceptance queue

- [ ] Start with Studio packaging. Record the edition, source commit, expected chat actions and VSIX digest. Check the archive contents, then install it into an empty editor profile and invoke each expected action from chat. Save the observed result for each action. Rebuild and repeat if a promised action is missing.
- [ ] Exercise a configured provider through the installed client, including cancellation. Qualify the desktop package on Apple silicon and Windows x64. Track Windows ARM64 separately because the audited legacy local-engine detector returns `unsupported`.

- [ ] Extend physical ARM64 and desktop pairing verification beyond the tested saved peer and retry path. Cover cancellation, extended outages, duplicate detection, cellular handoff and revocation.
- [ ] Qualify physical speech output and keyboard input, background/resume, and a sustained session. Record hardware, package digests and elapsed time.
- [ ] Port one missing Android journey end to end. For ARTEX, qualify Android file selection and compare its offline report handling with the restored desktop viewer.
- [ ] Implement persistent, user-editable memory and reviewed workflows. Verify pause, deletion and once-only execution after interruption.
- [ ] Qualify one provider event stream and model-pool budget before expanding routing and distributed decode.

[Full queue and acceptance criteria](docs/architecture/UPGRADE_PLAN.md)


Remaining companion qualification includes physical Android audio routing, accessibility with third-party TTS engines, and non-Intel desktop Studio packages.


## Companion acceptance · 14 December 2026

Exercise long-running sessions, IME composition in additional languages, physical ARM64 performance, background/resume and low-memory recovery. Track these separately from x86_64 emulator launch and scoped routine tests.


## Native follow-up · 14 December 2026

Qualify the packaged desktop app on Windows and Linux. Restore Android chat with cancel and reconnect, then port saved history and approved workflows. Compare FreeHand-style task memory in Studio on a small local model and a capable model. Track these separately from the HyperL compute and SDK milestones.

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

## Cross-platform hosting, security and bots — 2026-11-06

These requests cover desktop and mobile: unified Management, credential/SSH
controls, optional full-app password/biometric lock, supported hardware-backed
keys, and device client/host roles. iOS comes later with native Apple glass UI
and accessibility alternatives; HarmonyOS NEXT retains its own native gates.
Bots need detailed separate windows, General Chat access, explicit local/cloud/
device/cluster model assignments, and browser/network access with manual or
scoped automatic approvals. Whole-app lock, persistent workers and training/RL
remain distinct from current passwordless local autonomy.

[Per-feature status](docs/CHAT_STUDIO_REQUEST_RECONCILIATION_2026-11-06.md) ·
[Platform and hosting matrix](docs/CROSS_PLATFORM_HOSTING_PLAN_2026-11-06.md).

## Unified Management dashboard — 2026-11-06

Group model/compute, device/cluster, network/connection, health/resource and
usage/storage management under one main-window Management overview and settings
group. Reuse real controllers and runtime status; keep Chat settings and
Studio-specific tools distinct. Preserve planned SDK/pipeline/HyperL/provider,
security/recovery and audit dashboards with honest migration/qualification gaps.
[Design and acceptance](docs/CHAT_STUDIO_REQUEST_RECONCILIATION_2026-11-06.md#management-navigation-design).

## Current integration queue — 2026-11-06

- Deliver and retest the final preview: runtime identity, model/source labels,
  Copy, local export, read aloud, personality settings and visible Bots.
- Exercise settings save/reload, cancelled dialogs, failed clipboard/file writes,
  changed-model history boundaries and large-text/narrow-window layout.
- Qualify audible read-aloud and human live voice/transcripts/translation;
  native inline microphone/subtitles and Bengali speech remain open.
- Build actual Studio image/video/sound/music generation; Android adapter source
  and TTS playback do not qualify these desktop features.
- Implement durable bot workers and reviewed skills/hooks separately from saved
  chat profiles. Define scoped feedback, evaluation, promotion and rollback
  before enabling self-improvement; actual weight training/RL remains open.
- Preserve all old model-library, durable chat/search/branch/RAG, model lifecycle,
  router/fallback, training, managed sharding, recovery and platform gates in the
  [reconciled inventory](docs/CHAT_STUDIO_REQUEST_RECONCILIATION_2026-11-06.md).

## Final main-window and access acceptance — 2026-11-06

- Qualify the final candidate after the latest source changes. Native screenshots
  verified the main shell, but the final package still needs cold-start, separate
  IDE, navigation, persisted settings, and integrity checks.
- Verify passwordless local chat and session-only usage without disk history,
  optional require-unlock on next launch, and separate protected hosted/remote
  accounting. Preserve existing encrypted data and credentials.
- Exercise both project security choices and all three saved action presets.
  Confirm bounded unsaved edits, revocation, and independent external-tool grants.
- Verify task-scoped app grants on native macOS with OS Accessibility consent,
  the 25-operation/10-minute limits, exact app/model/task/chat binding, and
  Stop/completion revocation. Current source tests do not requalify native actions.
- Repeat identity regression in the final packaged UI, including misleading
  prior history. The isolated live test passed; self-description is not provenance.
  Qualify every provider dashboard and external route separately.

## Main application window acceptance — 2026-11-06

- Package and visually qualify the new full-width main shell. The earlier
  Chat tab inside IDE chrome did not meet the requested application layout.
- Verify cold start and restart after a project session, Chat/Models/Workspaces/
  LLM settings navigation, collapsed Studio tools, and the Usage/Settings footer.
- Open a real project from Workspaces and verify that its separate IDE retains
  independent chat/agents while the main application window remains available.
- Verify the rebuilt workbench integrity manifest and absence of the corruption
  warning without suppressing integrity checks. Source suites passed five shell,
  five main-page, and nine packaging tests; native visual acceptance is pending.

## Studio, source selection, and device acceptance — 2026-11-06

- General Chat startup after an IDE session and the separate IDE window passed
  the native test. Qualify the rest of the settings and source paths against live
  provider, device, coordinator, agent, bot, and MCP services.
- Verify local, hosted, LAN, and remote selection against approved endpoints.
  Check cancellation, deleted credentials, revocation, endpoint failure, and
  usage accounting. Qualify remembered unlock and persistent encrypted review
  on a protected-storage build and a Mac with working OS secret storage.
  The current QA package uses session unlock and volatile editor secrets.
- Run a cluster-backed coding task in a trusted workspace. Verify the selected
  endpoint, tool approval, actual diff, explicit review, and cancellation.
- Qualify managed Mac/Android enrollment, placement, generation, and restart on
  physical devices. The current Studio JVM route passed over scoped USB with
  real Mac and Samsung CPU workers. Use that run and the earlier development
  Tailscale run as baselines. Compare measured memory and latency with a
  single-node run, then test a model that exceeds one node's usable budget.
- Qualify managed private WAN reachability, worker loss, and safe recovery.
  Scope custom hooks, coordinator takeover, and live KV migration separately.

## Meshlit continuation gates — 2026-11-05

- Run managed Android coordinator CPU + one approved worker on physical devices;
  then confirm opt-in reload after killing an assigned worker while another
  approved placement can fit. Verify that the interrupted request stays idle.
  Qualify mixed managed Mac/Android placement separately.
- Repeat the tested private TLS quorum handoff on three or five physical
  Android devices, including listener lifecycle and a revoked member. Automatic
  takeover by another coordinator and live KV transfer are still open.
- Qualify approved hosted web search and bot routes against live endpoints.
  The signed Bot inbox now has a foreground receiver and a review queue.
  Automated channel replies and sandboxed custom skill execution remain open.
- Verify microphone, transcript correction, wired headset interruption and
  repeated on-device camera frames on an ARM64 phone. The native Studio
  development fixture verified the changes panel, file open, Git diff and
  right-click review. Repeat those checks and exercise saved review and undo
  in the packaged app after unlocking the Mac.
- Sign the optimized Android release for distribution. Sign and notarize the
  Studio installer with Developer ID, then verify Gatekeeper acceptance on a
  clean Mac. The current packaged candidate is Intel and ad-hoc signed.
  [Implementation and limits](docs/AGENT_CHAT_CHECKPOINT_2026-10-31.md#meshlit-continuation--2026-11-05).

## Explicit Android Chat / Agent continuation — 2026-11-04

Implemented saved per-conversation Chat / Agent choices, replacing English-keyword
activation. Selected groups alone cannot run chat tools; old chats default to Chat.
Settings and the composer expose the mode, final tool removal returns to Chat, and
device connection cards respect it. Existing grants and session-only exact-call
approval remain independent. Android unit tests, debug builds and lint subsequently
passed at the managed recovery checkpoint. Physical mode and tool acceptance
remain open.
[Details and next gates](docs/AGENT_CHAT_CHECKPOINT_2026-10-31.md).


## Agent and provider continuation — 2026-10-31

- Finish current-source tests/lint, Samsung update and real free-provider reply.
- Qualify web-source cards with actual tools, then replace English keyword gating with explicit agent mode.
- Preserve open voice/resource/desktop gates. [Resume guide](docs/AGENT_CHAT_CHECKPOINT_2026-10-31.md).


## Next open-resource gates — 2026-10-31

- Finish changed core/app/Studio checks and keep build/lint evidence separate from hardware proof.
- Qualify actual oversized-model layer placement on physical devices, then an approved WAN setup.
- Add authenticated measured capacity reservations and cross-owner fenced leases before admitting customer work.
- Qualify sync path changes, cancellation, identity changes and uncertain-write reconciliation on real links.
- Integrate carrier adapters into one reviewed pairing flow; never turn sound/QR reception into automatic trust.
- Implement one real external buyer contract and buyer-confirmed metering before prices, payouts or a sell control.
- Keep previous portable packaging, full lint, live human voice and upstream advisory gates open.

[Detailed architecture and fallback policy](docs/OPEN_RESOURCE_NETWORK.md) ·
[Current increment](docs/RESOURCE_NETWORK_PROGRESS_2026-10-31.md).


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

Implemented the owner's separate references: Gemini-style chat composition and an IDE-style coding window with explorer, editor, optional terminal and real assistant chat. Shared desktop typography, palette, settings selection and service cards are updated. See [progress](PROGRESS.md) and [desktop scope/validation](docs/desktop/ONLINE_MODELS_AND_CODE_WORKSPACE.md). Full VS Code engine/agent behavior, mobile visual port and installed package qualification remain open; this is a source/dev UI update.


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


## G1 hardening acceptance — 2026-10-26

- [x] Validate replayed accounting and reject ambiguous writes until reopen.
- [x] Commit Android provider/key changes together and recheck bindings before dispatch.
- [x] Add independent cost/replay/commit tests and review pinned math candidates.
- [x] Complete final regression/build/lint checks for this hardening increment.
- [ ] Qualify durable Studio credentials, all-adapter revocation, cross-device authority and live account/device boundaries before declaring G1 complete.

## Optional VPN dashboard acceptance — 2026-10-26

- [x] Implement bounded read-only Studio Tailscale status and Android app-network observations with official-client handoff.
- [x] Keep consent default-off, Basic navigation unchanged, technical fields collapsed, and provider identity unknown where Android cannot verify it.
- [x] Complete new contract tests, both debug builds/lints and native dashboard render inspection.
- [ ] Qualify a live tailnet and physical phones across VPN loss, sleep/wake, cellular changes and split tunneling.


## Usage and gateway acceptance — 2026-10-26

- [x] Implement encrypted append-only request metadata, reported input/output counts, price snapshots and manual bill corrections.
- [x] Reserve device-local currency allowances before text requests; preserve unresolved charges across failure/restart.
- [x] Wire Android online-provider chat/routes/agents and Studio chat to the authority; add dedicated history/budget controls.
- [x] Add explicitly optional OmniRoute and experimental FreeLLMAPI profiles without automatic fallback or assumed free entitlement.
- [x] Complete required final builds/lints and document exact results for this increment; one physical-phone SSH fixture remains skipped.
- [ ] Qualify live gateways and physical Android use; cover remaining adapters, archival/export, authenticated pricing and cross-device accounting.


## Active implementation increment — 2026-10-26

- [x] Capture the pre-change Studio destination audit and inspect the cancelled CI stage.
- [x] Run shared and Studio baseline tests before source edits.
- [x] Implement native dashboard entry points and six/four-entry Basic menus on Android/Studio; retain Advanced/search and current grants.
- [x] Expose only actual latest route/response observations; label missing billing and VPN backends.
- [x] Complete final changed-source tests, both Android debug builds/lints, scoped Core Candidate boundary test and offscreen Studio visual inspection; physical UI acceptance remains open. See [baseline report](docs/desktop/STUDIO_BASELINE_2026-10-26.md).
- [ ] Continue G1 durable usage, budgets and shared authority before adding automatic paid fallback or claiming account billing.

## Studio and mobile LTS queue — 2026-10-26

Plan-first scope: [full architecture, dashboard design and gates](docs/STUDIO_MOBILE_LTS_PLAN.md). Earlier pause/checkpoint entries below are historical; this pass does not resume application builds.

- [x] Inspect unified Git state, upstream repositories and existing Android/Studio integration boundaries.
- [x] Prepare consolidated LTS design including optional gateways, direct free/paid services, usage accounting, VPN, Studio parity and Basic/Advanced UX.
- [ ] G0: reproduce source/CI baseline and reconcile each Studio parity row.
- [ ] G1: implement shared contracts, migrations, credential authority and atomic usage/budget ledger.
- [ ] G2: qualify direct provider and optional gateway adapters with free/paid/mixed policies.
- [ ] G3: implement Models, Routing and Usage dashboards on Android and Studio.
- [ ] G4: implement verified VPN observations and official-client handoff/controls where supported.
- [ ] G5: scenario Auto settings, minimal Basic navigation and full visual/accessibility polish.
- [ ] G6: qualify saved reliability work, HyperL integration and remaining admitted Studio parity.
- [ ] G7: qualify packages, upgrades/rollback and maintenance readiness before an LTS designation.
- [ ] GX: independently qualify distributed/experimental capabilities and later operational backends.

[Current saved checkpoint](docs/PAUSED_CHECKPOINT_2026-10-24.md) contains the ranked next gates and [build/run handoff](docs/PAUSED_CHECKPOINT_2026-10-24.md#buildrun-and-agent-handoff). This source push does not complete the unchecked acceptance items.


## Current continuation — 2026-10-24

**Paused by owner: ship HyperL first.** The queue below is preserved for resumption.

- [x] Live / One turn voice, mute, tap interruption, audio focus, phrase captions and speech-memory admission source.
- [x] Correct review findings in silence handling, capture/transcription state, short-turn endpoint, caption truncation and AudioTrack cleanup.
- [x] Shared eight-reference defensive skill catalog; Android MCP/local chat integration and Android/Studio read-copy panels.
- [ ] Qualify updated physical microphone conversation, captions, interruption, mute, End/background and speech coexistence on Samsung.
- [ ] Integrate and qualify offline photo Chat; isolated SmolVLM probe took 82.686 s and omitted color. Online testing is deferred to the owner.
- [ ] Full-duplex acoustic interruption and online realtime speech adapters; no completion claim from current turn-taking voice.

- [x] Shared bounded persistent knowledge corpus and failure/grant tests.
- [x] Android encrypted import/search/remove and chat grounding source path.
- [x] Studio encrypted vault and opt-in chat grounding source path.
- [x] HyperL selected-backend estimate and repeat CPU measurement source path.
- [ ] Qualify latest Android/Studio UI, source attribution, native Qwen and actual offline spoken conversation.
- [ ] Re-run contract tests after catalog/template/remote changes; both flavor build/lint before APK delivery.
- [ ] Complete physical layer execution/recovery, multi-member encrypted delivery and reverse native relay; source additions above do not close them.
- [ ] Qualify real provider vision, training, operational runtimes/cloud billing and monetary rewards with the required hosts/accounts.

## Current priority — 2026-10-24

See the ordered [high-impact backlog](docs/HIGH_IMPACT_BACKLOG_2026-10-24.md). Photo-to-chat lifecycle and the Kandari-inspired compact Android UI are implemented in source; device and real-provider acceptance are tracked separately. The older build41/install and draft-release notes below are historical gates: build43 beta.4 was published, with the Core Candidate CI timeout still open.

## Current device and security gates — 2026-10-23

- [ ] Reconcile and qualify the older Android Studio requests using [the source audit](docs/OLD_ANDROID_STUDIO_REQUEST_AUDIT.md); prioritize voice input, model transfer, Auto Pilot repair, safe imports, persona/adapter selection and distributed LoRA by real backend evidence.

- [ ] Install and exercise the current build41 APK on Xiaomi; the verified ARM64 file is in its Downloads folder.
- [ ] Run the Samsung UI, model load/generation, discovery and approved-device revocation acceptance checks.
- [ ] Prove two-device direct chat and hostile pairing denial; prove layer sharding with coordinator plus two live workers.
- [ ] Build authenticated multi-member Mesh chat, desktop worker/agent/MCP backends and a real server/container runtime before claiming parity.
- [ ] Publish release assets only after on-device and signing/package gates; keep the existing prerelease draft until then.

## Paused Android/desktop peering continuation — 2026-10-12

[Future build plan](docs/PEERING_UI_BUILD_PLAN.md) · [Exact handoff and validation](docs/PEERING_UI_HANDOFF_2026-10-12.md). Implementation is partial and paused at the owner's request; resume from the saved working tree. Both platforms are in scope. Android Studio is the reference, not the target.

## Rewards and performance follow-up — 2026-10-23

- [x] Review the older Android reward plan and keep the implemented ledger tied to completed, measured hosted inference.
- [x] Remove redundant Android/Desktop receipt verification and reduce large Studio reply redraw frequency.
- [x] Improve Android and Studio rewards screens with clearer balance, history, backup and empty states.
- [ ] Benchmark Android hosted-job completion and Studio long-reply rendering on actual devices; profile further changes against those measurements.
- [ ] Connect Studio hosting to rewards only after its real hosted-job lifecycle supplies measured native output tokens and failure/forwarding evidence.

## Pairing, remote workers and custom compute — 2026-10-23

- [x] Verify both QR and manual worker approval against live pinned TLS identity, token and capability revision; add token rotation.
- [x] Select mixed LAN/VPN/direct Internet worker groups and expose live resource/admission risk assessment to users and delegated agents.
- [x] Add bounded custom HyperL graph editing to Studio's actual native CPU executor.
- [x] Build and package pinned ARM64 native layer executables in both debug APK flavors; verify both APK entries.
- [ ] Run genuine two-phone model-layer execution, worker-loss and oversized-model cases on independent devices.
- [ ] Implement an end-to-end authenticated reverse layer tunnel through the built-in relay for NAT traversal; measure relay behavior and worker loss.
- [ ] Audit each missing Studio setting against its Android backend and implement/qualify the corresponding desktop operation; do not count menu entries as parity.

## Reward metering and monetary design — 2026-10-23

- [x] Define service-specific usage units, reciprocal receipt evidence, offline reconciliation, fraud controls, settlement stages and regulatory gates in [the metering plan](docs/REWARD_METERING_AND_SETTLEMENT.md).
- [ ] Instrument authoritative native usage for each sellable service and prove cancellation/loss/forwarding cannot earn rewards.
- [ ] Build reciprocal signed receipts, anti-replay/idempotent reconciliation and independent fraud checks before any spendable balance.
- [ ] Complete jurisdiction-specific legal/payment review and processor integration before purchase, rental, payouts or exchange.


Updated 2026-10-10. This list tracks current user requests; older task IDs and phase claims are preserved in docs/history/TODO-before-studio-2026-10-10.md. A checked item is qualified only within the scope named here.

## Landed and locally checked

- [x] Capacity-aware shared CPU sharding admission, complete integer/manual layer proportions and weak optional-worker exclusion.
- [x] Intel SSE4.2/verified AVX2 engine selection, context/thread/batch/f16-q8_0 key-cache controls, memory admission, lazy human loading and idle unload.
- [x] Bundled Qwen2.5 1.5B starter; real recovered DMG/PKG generation, authentication denial and owned listener unload.
- [x] Seven compact desktop management groups, distinct Basic/Advanced menus and bounded global/settings/chat/saved-model/node search.
- [x] Real local monitor sampling/charts/process rows, bounded human batch terminal, scoped SSH source/contracts and native HyperL CPU recipe checks.
- [x] Current Full Android V1/V2 assemblies/lints and 521 valid JVM executions; existing warnings retained. Nine crawler contracts pass separately.
- [x] Source pushed and draft PR #2 updated; installer publication tracked independently in docs/RELEASE_EVIDENCE.md.

## Proposed stabilization milestone — planning complete, implementation not started

[Detailed acceptance plan](docs/desktop/STABILIZATION_PLAN.md) · [Build guide](docs/desktop/STABILIZATION_BUILD_GUIDE.md). These unchecked gates supersede the broad queue as the proposed next priority; prior evidence remains scoped to its original build.

- [ ] S0: freeze baseline inputs, measurements and disposable acceptance fixtures.
- [ ] S1: durable protected sessions and interrupted-turn recovery; engine Stop/reload; 20-cycle/two-hour lifecycle acceptance.
- [ ] S2: real import/download/verify/activate, resume validation, cancellation and storage failures.
- [ ] S3: timestamped/stale monitor data, bounded charts and real disposable-process Stop.
- [ ] S4: common action scopes, secret references, durable redacted audit, expiry/revocation and denied-action cases.
- [ ] S5: two independent devices with actual layer contribution, measured allocation/output/timing, peer loss and explicit safe retry.
- [ ] S6: installed-app workflows, separate local/cluster release gates and qualified bounded agent adapters.

## Immediate acceptance

- [x] Intel Experimental release published; all eight GitHub asset names/sizes/states/SHA-256 digests match local files.
- [ ] Clean-machine Intel installation/Gatekeeper acceptance, lifecycle/leak/crash/cancel/idle stress and wider model quality tests.
- [ ] Real HF verified download/cancel/storage failure acceptance; resume/gated entitlement work is separate.
- [ ] Actual desktop process-stop and remote interactive SSH/Ghostty acceptance.
- [ ] Reconnect owner-approved Samsung; test current Android build, then Xiaomi and Windows device categories.

## Core and desktop/server implementation

- [ ] Desktop live-worker RPC controller and explicit worker enrollment; independent-device/oversized model/memory/latency/peer-loss proof.
- [ ] Replicated task/session journal, fencing/quorum and compatible distributed KV recovery.
- [ ] Common desktop authority, durable audit and real agents/MCP/A2A/hooks/runners.
- [ ] Optional long-term memory/personality and both offline/online voice adapters, including separate Dolphin speech/chat qualification.
- [ ] Durable chats and document/RAG workspaces; exact sources and independent embedding backends.
- [ ] Native Ollama tags/pull/show/create/ps/keep_alive lifecycle and versioned LM Studio APIs; current compatible hosts are not complete app parity.
- [ ] OS firewall/packet capture, qualified VM/container/Kubernetes controllers and governed agent operations.
- [ ] Cloud credential vault/billing, measured power/electricity/hardware costs, bounded repair/reset/rollback and signed updates.
- [ ] Windows/Linux/Apple Silicon hardware packages, actual NEXT DevEco/HAP/device and iOS implementation/qualification.
- [ ] Production-channel privacy, signing/notarization, dependency review, clean-target and physical fleet gates.

All detailed categories, statuses, source anchors and missing controls: docs/DESKTOP_FEATURE_TRACKER.md. Do not mark an entire category done from a menu, unit fixture, same-host trial or dependency.

- [ ] Explain file-picker grants on App permissions and expose the existing optional all-files settings handoff under Advanced; test on supported Android versions.

## Prerelease continuation — 2026-10-26

Four-platform prerelease: complete Samsung storage regression, Intel Mac package/runtime checks, Windows/Linux CI installers, source checkpoint and checksummed GitHub prerelease. Clean-machine Windows/Linux installation and verified publisher signing remain separate gates.

Prerelease evidence update: Samsung storage/native/usage checks and Windows/Linux installer CI passed. Intel Mac payload inference/render/native checks passed. Finish final Android lint and publish checksummed prerelease; physical Windows/Linux installs, signing, live Tailscale and paid account tests remain open.

## Final prerelease validation — 2026-10-26

Completed final build/lint gate for Android and Intel Mac; Windows/Linux CI installers and Samsung regression checks passed. Remaining delivery gate: finish beta.5 asset uploads, verify remote digests and publish. Platform signing and physical Windows/Linux acceptance remain open.

Delivery recovery: finish verified temporary-part transfer and GitHub reconstruction workflow; verify all 13 final assets and remove temporary parts before publication. Preserve the exact locally tested Android APK signature. Do not rebuild or publish a differently signed replacement as the tested binary.

## Beta.5 delivery completed — 2026-10-26

- [x] Publish [beta.5](https://github.com/sabbirimon/meshlit/releases/tag/v2.0.0-beta.5) for Android, Intel macOS, Windows x64 and Linux amd64 after verifying all thirteen remote asset names, uploaded states, sizes and SHA-256 digests.
- [x] Complete the [relay](https://github.com/sabbirimon/meshlit/actions/runs/40273491384) and remove temporary parts; keep the equivalent Mac PKG local-only.
- [ ] Complete physical Windows/Linux installation, production signing/notarization, broader device acceptance and live provider/VPN qualification. These remain separate from successful prerelease delivery.

This supersedes the pending upload/publication delivery gate above.

## Natural voices — 2026-10-31

Kokoro/Pocket host adapters and ElevenLabs free-tier/paid speech are implemented
in source. Real voice catalogs and previews replace guessed voice lists. Local
host samples, 802 core/app tests, 37 Studio tests and Samsung playback of both
engines passed. Both debug APKs and app lints passed with zero errors. Native phone Kokoro/Pocket and live ElevenLabs account checks
remain separate gates. See [voice setup](docs/NATURAL_VOICES.md).
