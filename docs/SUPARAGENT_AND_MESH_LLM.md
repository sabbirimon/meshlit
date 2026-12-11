# Suparagent and Mesh-LLM integration
<!-- meshlit-document-tracking:start -->
Tracking reconciled 2026-11-14: [Plan](../PLAN.md) · [Progress](../PROGRESS.md) · [Document status](DOCUMENTATION_STATUS.md).
Scope: Android/shared reference; desktop ports have separate acceptance. Phase labels in older sections retain their original scope.
<!-- meshlit-document-tracking:end -->

Source and scoped native QA checkpoint: 14 November 2026. These are optional connections, not bundled
runtimes or a replacement for Meshlit's default local chat.

## Ownership and usable entry points

| Component | Owner | Added here | Still separate |
| --- | --- | --- | --- |
| Suparagent coworkers | Meshlit | Bots → Companion services → Suparagent: configure, check and open its workspace; export a bot as a native Suparagent agent JSON | Installation, models, accounts, computer environments, routines and upstream approvals |
| Mesh-LLM inference | HyperL | Optional Python/CLI backend for its model catalog and text completion API | Native host installation, peer admission, actual stage placement, recovery and hardware qualification |
| Mesh-LLM chat and bot selection | Meshlit | Models → Connect Mesh-LLM, or the chat model picker → Mesh-LLM coordinator; saved connections can be assigned to bots | Uses the existing direct OpenAI-compatible route, not the new HyperL Python adapter or HyperL native fleet |

```mermaid
flowchart LR
  Chat[Meshlit chat and bots] --> Picker[Saved model connections]
  Picker --> Mesh[Mesh-LLM API]
  HyperL[HyperL CLI / Python] --> Mesh
  Bots[Meshlit bot profile] --> Export[Portable agent JSON]
  Export --> Supar[Suparagent workspace]
  Supar --> Tools[Upstream routines / computers / approvals]
  Mesh --> Host[Owner-configured inference hosts]
  classDef app fill:#dbeafe,stroke:#2563eb,color:#172554
  classDef engine fill:#d1fae5,stroke:#059669,color:#064e3b
  classDef companion fill:#ede9fe,stroke:#7c3aed,color:#3b0764
  class Chat,Picker,Bots,Export app
  class HyperL,Mesh,Host engine
  class Supar,Tools companion
```

## Use from Studio

1. Install and configure the external service separately using the pinned source
   guide. Meshlit neither runs a downloaded installer nor joins a public mesh.
2. For Suparagent, open **Bots → Companion services**, save its loopback API and
   workspace origins, then **Check endpoint** and **Open workspace**. A responding
   generic health endpoint is not verified service identity or agent readiness.
   **Export for Suparagent** exports only a bot's name and instructions; review
   these before sharing. Import the file in Suparagent and select its engine there.
3. For Mesh-LLM, choose **Models → Connect Mesh-LLM**. The default API base is
   `http://127.0.0.1:9337/v1`. Read the catalog and select an exact reported model.
   Remote endpoints require authenticated HTTPS or an authenticated loopback tunnel.
   Catalog entries and prices remain provider reports. A selected model connection
   does not grant workspace or device tools.
4. Choose the saved Mesh-LLM profile in chat or a custom bot. Existing conversation
   destination review, budgets, protected keys and Stop behavior still apply.

The Suparagent [companion guide](../companions/suparagent/README.md) describes
source preparation and export. HyperL's separate guide lives at
`HyperL-plan/docs/MESH_LLM.md` in the sibling checkout; it is not copied into the
Apache application. The two clients can use the same endpoint independently.

## Reviewed upstream provenance

- [Suparagent source](https://github.com/Anil-matcha/suparagent/tree/8ededd4b0f6b0021ac507d0ca05ae83bce48a2df),
  Apache-2.0 root LICENSE. Relevant contracts: backend agent import/export,
  health router, `docs/MEMORY.md`, `docs/ROUTINES.md`, `docs/COMPUTERS.md` and
  `docs/ENGINES.md`. No upstream application source or desktop assets are bundled.
- [Mesh-LLM source](https://github.com/Mesh-LLM/mesh-llm/tree/5f54a094e2c6ec52a1ad71813bad691e312d0deb),
  Apache-2.0 root LICENSE. Relevant contracts: OpenAI API, `mesh/docs/MESHES.md`,
  `skippy/docs/SKIPPY_SPLITS.md`, `mesh/docs/SDK.md` and Flash-MoE plugin docs.
  No native executable, model or upstream source is copied into Meshlit.

## Execution and platform limits

A loopback Mesh API may forward inference to peers. Unpublished/private meshes
and invite tokens are not admission authorization; configure the upstream owner's
allowlists/trust policy. `serve --auto` can join public peers and download models;
none of the new Meshlit or HyperL entry points invoke it.

Mesh's reviewed native macOS runtime table targets Apple Silicon. The user's
Intel/AMD Mac may act as an API client, but native hosting is not qualified here.
Android hosting requires a compatible native runtime and independent Samsung
proof. Suparagent has no bundled LLM; its browser/computer and provider setup remain
external. No physical multi-device generation, live upstream task, speedup,
background bot service or self-training is claimed by these changes.

## Follow-up features assigned to each project

- **Meshlit:** optional Suparagent routine status, memory provenance, rooms and
  approval inbox through reviewed authenticated contracts; capability-aware
  browser/computer handoff. Do not silently forward existing conversations.
- **HyperL:** evaluate Skippy's contiguous stage plans, immutable per-stage GGUF
  packages, readiness and runtime/ABI contracts against native execution adapters.
  Add placement telemetry and cancellation/failure qualification before reporting
  actual sharding through the new API backend.
- **HyperL research:** Flash-MoE is an external single-node SSD expert-streaming
  backend. Evaluate numerical equivalence, memory/IO accounting and latency before
  considering multi-device expert placement. It does not make Intel AMD offload
  or distributed MoE paging available merely by adding a connection.

Engine work stays ahead of agreement onboarding. Existing pending platform,
voice/media, credential, accessibility and recovery gates remain open.

## Integration validation — 2026-11-14

The full Studio extension suite passed **236 tests**, zero failures/skips. Checks
cover real loopback catalog HTTP, source selection, rejected remote HTTP/missing
credentials, cancellation, dashboard errors, companion health and bot export.
A native QA pass found shared shell events reaching the companion action handler;
the handler now ignores unrelated operations while still rejecting invalid IDs
for all nine actual companion actions. HyperL passed **121 Python tests** with JAX
and four logical CPUs; Gradle test/installDist/distZip succeeded.

The separately built Intel Mac QA application opens General Chat with Qwen2.5
marked Ready. Native Models → Connect Mesh-LLM opens the correct coordinator
address and cancels cleanly. A synthetic bot was exported through the native save
dialog and its name/instructions-only JSON was checked on disk. This is scoped
navigation/export evidence, not qualification of every setting or new inference.
The QA package is ad-hoc signed, not notarized; it retains session-only secret
storage. After the final fixes it was launched normally, without isolated-profile
or disabled-workspace-trust launch flags. General Chat reached local Qwen2.5 Ready
without a passphrase; all eight changed extension files matched source and the
re-signed candidate passed strict/deep signature verification. The earlier package's 110 added Python cache files were removed only from
a fresh copy, and its original sealed files verified before updating that copy.

Suparagent's actual backend and static frontend run on this Intel Mac at
`http://127.0.0.1:8000`. A separate authenticated synthetic QA workspace passed
import of Meshlit's agent JSON and upstream export. The clean workspace still
requires its normal first-owner setup; no password has been assigned. Host
execution, browser and tools are disabled. Its optional local Whisper/ONNX speech
packages were omitted because the pinned ONNX dependency lacks an Intel macOS
package; no model/provider task or speech execution was qualified.
[Live Suparagent evidence](../companions/suparagent/live-checkpoint-20261114.json).
Native Companion services saved the loopback origins and reported endpoint health.
Its Open workspace action was acknowledged, but the user's Safari screenshot shows
Malwarebytes Browser Guard blocking the local destination. This block is unresolved;
no browser protection was changed and no false-positive conclusion is claimed.
An independent in-app-browser inspection reached the normal first-owner setup.
The final native recheck showed companion prose, license and inputs fitting at
the checked 3508-pixel width; the initial page no longer showed Unknown companion.
Normal-profile Save and Check returned endpoint response at 22:09:10, with identity
still explicitly unverified. Narrow-window layout testing remains pending.
Companion services is accessible through the command palette and already-open
pages; Connected tools in the sidebar retains its existing project requirement.
[Native UI evidence](desktop/evidence/studio-upstream-ui-20261114.json).

Mesh-LLM has no reviewed official Intel macOS runtime asset. A real catalog probe
against the absent local daemon returned unavailable, with no fallback or fabricated
model. Use a separately qualified supported host, or complete an Intel runtime
source build before live Mesh inference. No Samsung was connected in the current
ADB inventory, so the new integration has no physical-phone test. Mesh inference,
private peer admission, actual placement, recovery and distributed model execution
remain separate acceptance gates.
[Source and native checkpoint](desktop/evidence/upstream-integrations-20261114.json).
