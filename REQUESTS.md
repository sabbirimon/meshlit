# Current user requests and implementation tracking
<!-- meshlit-document-tracking:start -->
Tracking reconciled 2026-11-14: [Plan](PLAN.md) · [Progress](PROGRESS.md) · [Document status](docs/DOCUMENTATION_STATUS.md).
Scope: cross-platform tracking; feature and device gates remain separate. Phase labels in older sections retain their original scope.
<!-- meshlit-document-tracking:end -->

## Paired models preview · 16 December 2026

[Mac and AQUOS R7 evidence](docs/MAC_R7_LINK.md) covers encrypted peer storage, foreground reconnection, independent answers and five verified calculations between a remote Linux host and the R7 through imon.com.bd. For two-model answers, open Settings → Pair devices and remember the same peer on both sides. Model prompts are never automatically replayed.

[Paired preview downloads](https://github.com/sabbirimon/meshlit/releases/tag/peers-2026.12.16) cover Android ARM64 and Intel Mac. Three routing tests loaded Qwen 0.5B and 1.5B together, switched models and reloaded an idle worker. Their highest observed combined worker RSS was 1.85 GiB.

The slower USB experiment matched all 32 tokens at four layers. At 12 and 20 layers the two leading choices flipped at tokens 8 and 27 respectively. Next, compare matched numerical kernels, qualify cellular handoff and test the peer UI on Windows, Linux and Apple silicon.

## Companion room and mature scenes · 14 December 2026

Cover the fox, frog, raven, cat, otter, robot, ghost, daemon, stylist, martial artist, beach athlete and Bangladeshi photographer. Each has a distinct voice, greeting and reactions. Adult human profiles can opt into fictional girlfriend, boyfriend or custom roleplay with illustrated settings. Keep character selection, start, stop and general chat accessible from the composer.


## Gemini Carbon blueprint · 14 December 2026

The owner requested a native local-first app, a comparison with FoneClaw, retention of both private LittleBit paths, and a FreeHand assessment. Desktop chat and the native console have local implementations. Android parity, approved device workflows and private packed-model selection require separate acceptance. Build and migration details are in [the active plan](PLAN.md).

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

## Consolidated owner requests — 2026-11-06

Record and implement all of these, preserving older requests:

- Separate General Chat/settings window and independent workspace IDE chats.
- Sidebar Chat settings, models/modes/provider dashboards, exact runtime model,
  source, reasoning, tools and permissions; compare all Android settings.
- Passwordless ordinary local chat, optional project protection, new-project
  setup, reusable bounded approvals and task-scoped Accessibility/device work.
- Correct false Anthropic identity claims in the actual installed preview;
  selectable messages, Copy, Reply, read aloud, local export/sharing workflows.
- Multiple personalities, custom tuning, local candid-content preferences and
  explicit separation of content choices from security locks/tool permissions.
- Natural live voice with transcript/subtitles, interruption and tunable
  translation; image/video/media generation; sound effects/music generation.
- A clearly visible combined Bots dashboard: custom bots, external providers,
  teams, skills/hooks and local/remote execution. Persistent background workers
  must actually run on an available host; closing the laptop is not cloud hosting.
- App/bot/model self-improvement through approved feedback, measured evaluation,
  reversible skill/prompt changes and separately qualified training/RL jobs.
- Managed local/remote mixed-device LLM sharding, cluster-backed coding and
  continued Samsung qualification; update plans and remaining test gates.

[Per-request status and acceptance](docs/CHAT_STUDIO_REQUEST_RECONCILIATION_2026-11-06.md)
contains the current evidence. Vendor comparison text supplied by the owner is
product inspiration, not verified pricing, API support or a dependency contract.

## Chat defaults, visible controls, and identity correction — 2026-11-06

The owner asks for immediately usable local chat, visible model/mode/reasoning/
tool controls, grouped settings, and project-scoped autonomy choices. Current
source defaults local chat to passwordless in-memory usage, with an optional
require-unlock setting for next launch. Protected hosted/remote accounting and
credentials retain their own controls. Project setup separates security choice
from saved Ask/read-only/autonomous workspace action presets. App Accessibility
can receive a bounded exact-task grant without removing OS permission checks.

The owner also reported Qwen claiming an Anthropic identity. The actual runner
was pinned offline Qwen. Runtime facts now ground Chat identity per turn; remote
source labels remain configured claims, not verified upstream provenance.
The isolated live identity test passed; final running-candidate acceptance remains open. Update all
Markdown tracking without claiming complete platform or vendor parity.

## Main window correction requested — 2026-11-06

The owner clarified that a General Chat tab inside the IDE does not satisfy the
request. Default launch needs the separate main application experience shown in
the supplied reference, with conversations, workspaces, models, and settings.
Current source supplies a dedicated empty-window shell and grouped navigation,
plus real Models, Workspaces, and LLM settings pages. Agents, bots, devices and
clusters, MCP, and resources remain available under collapsed Studio tools.
A project opens in its own IDE window with independent chat/agents. Existing
backend and settings behavior is reused. Packaged visual qualification remains
pending; source tests do not establish that the delivered window meets the UI.

## Studio chat, IDE, and mixed-device project work — 2026-11-06

- Open Studio into chat and launch the native IDE in its own window from
  Workspaces. Show Models and LLM settings alongside agents and bots, using the
  current editor theme.
- Let chat select bundled inference, a third-party API, a model on an enrolled
  device, or a LAN or remote cluster coordinator. Expose workspace agents,
  teams, bots, and hooks with separate permissions. Current source exposes
  reviewed MCP connectors. Arbitrary event hooks remain open.
- Use the Mac for project work while eligible local and remote devices run
  inference or bounded agent jobs. Studio JVM native layer placement passed on
  the physical Mac and Samsung over USB. Managed placement, cluster-backed
  project edits, and a model larger than one node's usable memory remain open.
- Read older handoff notes, reconcile implementation with test evidence, and
  update the plan and progress files. [Plan](PLAN.md#studio-chat-workspace-windows-and-mixed-device-compute--2026-11-06) ·
  [Progress](PROGRESS.md#studio-chat-and-cluster-routing--2026-11-06).

## Agent and provider continuation — 2026-10-31

Owner requests Codex-like observable agents, app-wide versus per-chat controls, task roles, source links, Android OmniRoute dashboard parity, free provider setup, APK installation and an urgent checkpoint. These are distinct acceptance gates; see [current record](docs/AGENT_CHAT_CHECKPOINT_2026-10-31.md).


## Final owner additions before checkpoint — 2026-10-31

Corruption detection and bounded verified data recovery; adaptive sync modes based
on scenario/observed health; adaptive compute within each worker's limits; desktop
or mobile coordinator takeover with fencing/compatible committed state; graceful
degradation on remaining eligible nodes; optional prompt/malware protections and
explicitly delegated agent/LLM control. User requested save-all at low credit.
Prompt heuristic, new-load health caps and sync routing have source implementations;
automatic distributed takeover, continuous migration and antivirus remain open.

## Owner additions — open participation and interconnected resources (2026-10-31)

- Everyone can contribute or eventually sell spare compute/resources; no company-size gate.
- External clients/providers must be able to integrate without using Meshlit's UI.
- Carefully improve large-model sharding, engine admission, load balancing and pairing.
- Cover one/many local devices, LAN clusters, remote WAN devices and multiple/mixed clusters.
- Consider USB-C, Wi-Fi, Ethernet/LAN/fiber, Bluetooth, radio, sound, light/QR and other carriers.
- Add smart communication/data-sync routing and bounded, permission-preserving fallback.
- Update overall progress, guides and handoff; keep credit use bounded and save/push progress.

See [implementation plan](docs/OPEN_RESOURCE_NETWORK.md) and
[current evidence](docs/RESOURCE_NETWORK_PROGRESS_2026-10-31.md). Commercial income,
provider partnerships and new physical transports are not promised or activated.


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


## G1 contract hardening and math assessment — 2026-10-26

Durable ledger replay now rejects invalid domains, duplicate currency policies, inconsistent terminal costs and illegal event shapes. Any uncertain write disables the current authority until reopen. Android profile/key edits use one checked encrypted transaction; a failed commit blocks further credentials in that instance, and current profile/local-key bindings are rechecked before dispatch. Independent integer accounting and write-then-fail regressions pass; full regression, both debug assemblies and both lints passed. Samsung device follow-up is in progress. Studio durable credentials, all-adapter revocation, cross-device authority and live account/device qualification remain open. No automatic routing or provider billing-cap promise was added.

The [OpenAI math assessment](docs/MATH_RESEARCH_2026-10-26.md) reviews the pinned 719-manuscript catalog and selected compute/security candidates. Standalone HyperL gained bounded exact-arithmetic reduction tests; no theorem-derived speedup or cipher replacement is claimed.

## Optional Tailscale / VPN increment — 2026-10-26

The owner requested real VPN dashboards while keeping Basic settings minimal. Studio now reads optional installed Tailscale CLI status with bounded, cancellable local execution; Android reports its actual app-effective VPN transport separately from Tailscale package presence and hands management to the official client. Observations are opt-in, in-memory, timestamped and expiring. No unsupported connect toggle, paid API call, VPN reconfiguration or push is part of this increment. See [setup and evidence boundaries](docs/TAILSCALE_AND_VPN.md). Live tailnet and physical-device qualification remain open.


## Active request: usage history, budgets and optional gateways — 2026-10-26

The owner asked to continue with real free/paid model usage history on Studio/mobile, then optional OmniRoute and FreeLLMAPI, while conserving coding credits. This increment implements a shared ledger, currency budgets and dedicated controls for Android online-provider text calls and Studio interactive chat. Existing dependencies/caches are reused; no live paid API call, server installation, publication or background automation is performed. Remaining coverage and qualification are explicit in [the usage guide](docs/USAGE_AND_MODEL_BUDGETS.md).


## Begin staged implementation — 2026-10-26

The owner now requests implementation, starting with baseline checks and missing Studio capabilities, then dashboards and Basic-settings cleanup. Reuse research, assets and caches; avoid wasted credits and parallel agents. This supersedes the plan-first hold below. Current evidence and the first increment boundary are in [the baseline report](docs/desktop/STUDIO_BASELINE_2026-10-26.md).

## Studio/mobile LTS and dashboard requests — 2026-10-26

Current scope is **planning before implementation**. Record the full design in [the LTS plan](docs/STUDIO_MOBILE_LTS_PLAN.md):

- Optional OmniRoute and FreeLLMAPI gateways; direct free and paid providers remain independently usable.
- Dedicated Models, Routing, Usage & Costs, and VPN & Network dashboards with detailed management and explicit spending policies.
- Finish missing Studio capabilities by backend/evidence, with a refined font, palette, texture, icon and motion system on both platforms.
- Minimal Basic settings; scenario-based Auto defaults; searchable Advanced tuning and preserved user overrides.
- Preserve unfinished voice, RAG, model, HyperL integration and physical-device acceptance in the staged queue.
- Check Git and avoid wasting ChatGPT/Codex allowance. The owner clarified that “credits” meant account usage, not creator attribution or a standalone HyperL continuation.

## Save source and documentation — 2026-10-24

The owner requested saving Meshlit progress and pushing it to Meshlit GitHub, then asked for documentation coverage comparable to HyperL. [The paused checkpoint](docs/PAUSED_CHECKPOINT_2026-10-24.md) links build/run instructions, implemented fixes, incomplete evidence, prioritized pending work and agent handoff. Existing PR #4 is the review destination. No new voice work, APK build, device operation or release is authorized by this save step.


## Owner continuation requests — 2026-10-24

- Latest direction: pause voice/Meshlit builds and ship HyperL first. Preserve
  current fixes and documentation; final APK/lint/device acceptance stays pending.

- Natural voice input/output and audio conversation subtitles: Live / One turn,
  visible activity, mute, tap-to-interrupt and phrase captions are in source;
  physical acceptance and native realtime/full-duplex adapters remain separate.
- Claude-Red native skills usable by people or supported LLMs: eight independent
  defensive references now share Android/Studio content and Android read-only MCP
  tools. Full upstream attack-skill import and blanket firewall/security weakening
  were not implemented. Existing scoped lab execution grants stay in force.

- “Do all”: continue the ranked unfinished feature/qualification backlog; no blanket completion claim.
- “Also improve HyperL”: review execution, resource admission, cancellation and measured performance. The current source adds backend-correct admission and bounded repeated CPU measurements; mixed accelerator execution remains a separate workstream.
- “Note every progress and how do u fix in proper documents”: keep cause → implementation → test evidence → remaining gate in PROGRESS.md, with matching feature docs and offline user guide. Record failures as well as successes.
- Samsung is reserved for this Meshlit testing session; do not interfere with the concurrent Kandari phone work.
- The owner selected both offline and online vision, then deferred online testing: “ill test online later.” Continue offline qualification now; leave actual provider vision acceptance open for the owner. Do not request credentials in chat or count deferred online testing as passed.

## Major-impact-first continuation — 2026-10-24

The owner additionally requested natural live voice input/output similar to current voice assistants, where hardware supports it. Existing `HandsFreeVoice` performs bounded sequential recognition → chat → synthesis and has manual Stop; it does not yet implement simultaneous listening/speaking or acoustic interruption. Acceptance must include visible state/input activity, microphone ownership, immediate stop, interruption and echo handling, local-model memory/latency checks, lifecycle cleanup and a real spoken conversation. Preserve an offline turn-taking fallback; online live adapters require separate provider configuration and acceptance. The owner's online vision test remains deferred.

The owner requested remaining work ranked by impact/complexity and a simpler UI like Kandari. Implementation and remaining gates are recorded in the [high-impact backlog](docs/HIGH_IMPACT_BACKLOG_2026-10-24.md). Photo/model selection and Send/Stop are being unified before claiming general media reliability or Studio parity.

## Added owner requests — 2026-10-23

The owner also asked to reconcile the older Android Studio `mllm` plan/request/TODO files. [The request audit](docs/OLD_ANDROID_STUDIO_REQUEST_AUDIT.md) maps older R-01–R-23 plus open Auto Pilot, voice animation, model import, persona/weights, Ghostty and training requests to this checkout's source and remaining acceptance. An older checkout's “done” status is not inherited by this APK.

The owner asked for Android and Studio/desktop/server/container feature alignment, a dedicated multi-device chat, device radar and approval dashboard, customizable Auto/On/Off privacy controls, parallel agents, improved Models/MCP/Hooks, illustrated help, and cross-device takeover resistance. Source-backed Android and Studio changes plus open acceptance gates are listed in [the redesign plan](docs/REDESIGN_PLAN_2026-10-23.md). An experimental host-client CLI status report is not a server/container daemon; single-peer P2P is not multi-member chat. Public GitHub release and a fully tested app remain requested delivery gates.

Updated 2026-10-10. Historical request text/task IDs remain in docs/history/REQUESTS-before-studio-2026-10-10.md. This ledger maps the current combined desktop/server and Android direction to active plans and acceptance.

| Request group | Implementation and evidence | Remaining scope / tracker |
| --- | --- | --- |
| Strong, fast local core; Ollama-style lifecycle | Owned Intel CPU runtime, verified baseline/AVX2, memory/context identity, configurable CPU/batch/KV, lazy loading and idle unload; real native generation and four timing cases | Native Ollama lifecycle API, more backends and quality/lifecycle qualification; docs/desktop/ENGINE_AND_SHARDING.md |
| Better sharding across devices/memory tiers | Shared automatic/manual whole-layer proportions with per-worker headroom and fresh CPU offers; Android selected groups, live pinned-TLS approval and operational assessment | Built-in reverse relay, desktop RPC controller, actual heterogeneous/physical/Internet execution, memory/storage hierarchy and replicated recovery |
| Powerful desktop/server app with Android parity | 41-area tracker compares 43 old and 49 current Android menu destinations; seven categorized management groups and source reuse | Full desktop ports remain separately labelled; docs/ANDROID_DESKTOP_PARITY.md |
| Compact customized UI and search everywhere | Basic/Advanced differ; compact management cards and local global/settings/chat/model/node scopes; opt-in browser handoff | Durable article/RAG/remote-settings and agent browsing; docs/desktop/SEARCH_AND_MANAGEMENT.md |
| Models/HF/free/paid providers; compact built-in model | Desktop Qwen2.5 1.5B Q4_K_M, validated imports, HF metadata and bounded single-GGUF download source, compatible provider hosts | Resume, verified gated/paid entitlement, full model capabilities/lifecycle and Dolphin qualification |
| Devices, clusters, SSH, VPN/P2P/overseas | Desktop saved-node references, pinned outbound SSH, status-only inbound SSH and optional Ghostty; Android layer QR/manual approval with visual identity code and offline LAN/virtual-network addressing | Actual independent-device tests and automatic discovery; no full desktop inbound shell, automatic NAT reachability or native layer relay |
| Health, full task manager, power and cost | Real local CPU/RAM/process samples, charts/gauges/history and human scoped Stop source | Actual Stop acceptance, remote sensors, authoritative power/cost/billing and complete workload manager |
| Agents, permissions, hooks, MCP/A2A, full-auto PC control | Existing Android typed controls are reference; human desktop tools implemented | Common desktop authority/controller/audit bridge and real jobs; no privilege escalation from model output |
| Crypto/security/firewall/capture/VM/container/Kubernetes | Local crypto, SSH/TLS boundaries and human terminal; separate pending categories | OS-qualified native controllers, permissions, isolation, rollback and actual runtime tests |
| Memory/personality/voice/GibberLink | Android source/earlier native PCM evidence; desktop local response instructions | Desktop adapter ports, actual ASR/TTS/live conversation/audio delivery and user/agent grants |
| HyperL built in | Separately licensed native CPU recipes and precise reduction pass both recovered installers; Studio custom bounded graph editor compiles | Custom graph installed UI/device check and GPU/NPU/full-model/distributed execution remain separately unqualified |
| Rewards, fraud defense and monetary rental/exchange | Existing local self-signed hosting receipts remain nontransferable; [new plan](docs/REWARD_METERING_AND_SETTLEMENT.md) specifies service meters, reciprocal proof, offline reconciliation and fraud/settlement stages | Native metering, independent verification, durable balanced ledger, legal/payment provider review and real transaction acceptance remain pending |
| Production and Experimental separated | Restricted Android Core Candidate and Experimental connected paths remain separate | Candidate privacy/signing/device/fleet/OS qualification; no production certification |
| Intel DMG/PKG, GitHub, storage cleanup | Both installers built/extracted/payload-tested; source pushed, assets uploading; about 5 GiB duplicate scratch reclaimed | Remote hashes/publication and clean-machine acceptance; docs/RELEASE_EVIDENCE.md |
| Update every Markdown plan/progress/phase record | Active records reconciled and all tracked Markdown classified in documentation index | Maintain generator/check at each future change; docs/DOCUMENTATION_STATUS.md |

Plans and phase labels do not establish completion. See PLAN.md, BUILD_MILESTONES.md, TODO.md, PROGRESS.md and docs/DESKTOP_BUILD_LOG.md for current facts and next gates.

## Prerelease continuation — 2026-10-26

Owner selected Android + macOS + Windows + Linux for the experimental prerelease and authorized saving progress to GitHub. Publisher enrollment/signing is a separate owner identity step; do not label debug/ad-hoc/unsigned packages as verified publisher releases.

## Final prerelease validation — 2026-10-26

Android + Intel macOS + Windows x64 + Linux amd64 prerelease packages are built and scoped. The owner disconnected Samsung after passing tests and authorized continuing while away. GitHub checkpoints are pushed; draft release asset transfer is in progress.

## Four-platform prerelease delivered — 2026-10-26

The authorized [beta.5 prerelease](https://github.com/sabbirimon/meshlit/releases/tag/v2.0.0-beta.5) is public with thirteen verified final assets. [Relay reconstruction](https://github.com/sabbirimon/meshlit/actions/runs/40273491384) preserved the exact tested APK/DMG bytes and removed its temporary parts. Android and Intel Mac targeted evidence is recorded; Windows/Linux installers have CI evidence, not physical installation qualification. Publisher signing and broader platform parity remain open. No paid API calls, main merge or store submission were performed. This supersedes the draft-transfer status above.

## Natural voices — 2026-10-31

Kokoro/Pocket host adapters and ElevenLabs free-tier/paid speech are implemented
in source. Real voice catalogs and previews replace guessed voice lists. Local
host samples, 802 core/app tests, 37 Studio tests and Samsung playback of both
engines passed. Both debug APKs and app lints passed with zero errors. Native phone Kokoro/Pocket and live ElevenLabs account checks
remain separate gates. See [voice setup](docs/NATURAL_VOICES.md).

## Broader model formats — 2026-11-06

The owner requests more than the current GGUF bundle. Standalone HyperL is adding
a versioned format inspector and narrow SafeTensors conversion into its existing
JAX decoder. ONNX, LiteRT, Core ML and further adapters have separate execution
gates. Studio import/model-picker integration remains pending; do not label a file
runnable solely because its extension is recognized. Canonical plan:
[HyperL format support](https://github.com/sabbirimon/HyperL/blob/3de097c9ce2cdd9b118c23047dae4bfb317cf768/docs/MODEL_FORMATS_2026-11-06.md).
