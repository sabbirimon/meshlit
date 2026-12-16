# MeshLit Studio · Local AI chat for Android and desktop

MeshLit Studio runs offline AI chat with a bundled Qwen model on Android, Windows, Linux and macOS. The desktop coding workspace can also send a request to a connected model provider or a paired device. From the chat composer, you choose the model, the tools it can use and the devices it can reach.

## Download MeshLit Desktop · 16 December 2026

**[Windows x64](https://github.com/sabbirimon/meshlit/releases/download/desktop-2026.12.16.1/MeshLit-Desktop-Windows-X64.zip) · [Linux x64 (glibc 2.43+)](https://github.com/sabbirimon/meshlit/releases/download/desktop-2026.12.16.1/MeshLit-Desktop-Linux-X64.zip) · [Mac · Apple silicon (macOS 26+)](https://github.com/sabbirimon/meshlit/releases/download/desktop-2026.12.16.1/MeshLit-Desktop-macOS-ARM64.zip) · [Mac · Intel](https://github.com/sabbirimon/meshlit/releases/download/desktop-2026.12.16.1/MeshLit-Desktop-macOS-Intel.zip)**

Extract the entire ZIP. Open **MeshLit.exe**, **./MeshLit** (Ubuntu 26.04, glibc 2.43+) or **MeshLit.app**. Chat offline with Qwen and choose an avatar. **Settings → Local models** lets you keep up to four GGUF models in memory when RAM and CPU capacity permit. Switching models starts a fresh chat. In **ARTEX findings**, draft a local review or explicitly send severity totals to a configured HTTPS model provider. The imported report stays local.

Use **Settings → Local models → Auto** to route prompts by keyword to a resident coding, analysis or companion model. **Selected only** pins the model for chat. See the release notes for the optional adult text model.

[Release notes and other platforms](https://github.com/sabbirimon/meshlit/releases/tag/desktop-2026.12.16.1) · [SHA-256 checksums](https://github.com/sabbirimon/meshlit/releases/download/desktop-2026.12.16.1/SHA256SUMS.txt)
These portable desktop builds have no publisher signature or Apple notarization. Earlier preview and extension instructions below apply to their listed versions.

## MeshLit wireless pairing and local model routing

[Download the paired preview for Android ARM64 and Intel Mac](https://github.com/sabbirimon/meshlit/releases/tag/peers-2026.12.16) · [Pairing guide](https://imon.com.bd/meshlit/#mac-r7) · [Measurements and raw logs](https://github.com/sabbirimon/meshlit/blob/2e954b7d6b1a5920f846321ef9ae95c46010eec2/docs/MAC_R7_LINK.md)

Use **Settings → Pair devices** to save one encrypted peer, then run a general local model in Chat on each device. Choose **Two-model answer** to compare independent replies to the same question. The host sees both answers when they differ. Connection checks can retry three times. Questions never retry automatically.

The AQUOS R7 completed five checks with a remote Linux host through imon.com.bd at a median round trip of 405 ms. On Intel Mac, Qwen 0.5B and 1.5B stayed loaded together and switched successfully across three tests. The highest combined worker memory sample was 1.85 GiB.

The separate USB test split one Qwen model across the phone and Mac. It ran slower than the Mac alone, so it remains a developer experiment. The preview uses a development-signed APK and an ad hoc Mac app without notarization.

## Android companions and desktop ARTEX report viewer · 14 December 2026

| What you can try | Where it works |
| --- | --- |
| **Review ARTEX findings offline** | Open an exported report, search findings and filter by severity in the standalone Intel Mac app or Studio 2.0.53 extension. [Download the desktop preview](https://github.com/sabbirimon/meshlit/releases/tag/desktop-review-2026.12.14) · [Report walkthrough](https://github.com/sabbirimon/meshlit/blob/feature/native-rust-c-goose-2026-12-11/docs/ARTEX_REPORT_REVIEW.md) |
| **Chat with a local companion** | Run the bundled Qwen model on Android or Intel Mac. Choose from twelve companions and six rooms, and manage offline routines from chat. [Companion downloads](https://github.com/sabbirimon/meshlit/releases/tag/companions-2026.12.14) · [User guide](https://github.com/sabbirimon/meshlit/blob/feature/native-rust-c-goose-2026-12-11/docs/COMPANIONS.md) |

**What we verified.** The Intel Mac native host passed 30 Rust tests. Six Studio-runtime tests covered Suparagent profiles and the Mesh-LLM preset. Live provider calls and physical phone reconnects still need end-to-end checks. [Audit results](https://github.com/sabbirimon/meshlit/blob/feature/native-rust-c-goose-2026-12-11/PROGRESS.md)

**What comes next.** Install each Studio edition in a clean editor profile and test the actions it promises. Then pair a physical ARM64 phone with a desktop and verify cancellation, reconnect and access revocation. [Acceptance checklist](https://github.com/sabbirimon/meshlit/blob/feature/native-rust-c-goose-2026-12-11/TODO.md#next-agent-acceptance-queue) · [Project roadmap](https://github.com/sabbirimon/meshlit/blob/feature/native-rust-c-goose-2026-12-11/docs/architecture/UPGRADE_PLAN.md)

[Download Studio](#download-studio) · [First local chat](#first-local-chat) · [GUI guide](docs/GUI_WORKFLOWS.md) · [Build from source](#build-and-run) · [Feature map](FEATURE_MAP.md)

![Meshlit Studio chat routes. A request from the composer can use a local model, a connected provider, or a tool on an approved device.](docs/assets/studio-chat-routes.svg)

## Automaton in chat

Open **+ → Automaton** to inspect Conway plans and skills, run a Meshlit task or combine Conway plan validation with Meshlit compute. Desktop Hybrid runs can explain measured results using a selected local, cloud, paired or cluster-backed model. Open **Settings → Automaton** to choose the default mode and model destination. [Modes, original source and setup](companions/automaton/README.md)

## Download Studio

For the December Intel Mac app and Studio 2.0.53 extension, use the [desktop preview](https://github.com/sabbirimon/meshlit/releases/tag/desktop-review-2026.12.14). For the December Android companion, use the [companion preview](https://github.com/sabbirimon/meshlit/releases/tag/companions-2026.12.14).

**Automaton preview 2.0.51** includes the Studio extension and experimental ARM64 Android build. [Preview downloads and checksums](https://github.com/sabbirimon/meshlit/releases/tag/v2.0.51-studio.1)

**Studio 2.0.50** adds offline sandbox tasks in Android chat and the desktop composer. Download the ARM64 Android debug preview or install the desktop VSIX over an existing Studio desktop installation. [Latest public release and checksums](https://github.com/sabbirimon/meshlit/releases/tag/v2.0.50-studio.1) · [User guide and examples](docs/USER_GUIDE.md#run-a-local-sandbox-task-in-studio-2050)

The earlier full desktop installers below provide the base application. The 2.0.50 APK above is available for testing that release.

Choose a package from the **v2.0.49-studio.2 preview**. The release includes a SHA-256 checksum for each download. [Release notes and checksums](https://github.com/sabbirimon/meshlit/releases/tag/v2.0.49-studio.2)

| Platform | Download | Package |
| --- | --- | --- |
| Windows x64 | [Windows installer](https://github.com/sabbirimon/meshlit/releases/download/v2.0.49-studio.2/Meshlit-Studio-Windows-X64-Setup.exe) | Single setup executable |
| macOS | [Apple Silicon](https://github.com/sabbirimon/meshlit/releases/download/v2.0.49-studio.2/Meshlit-Studio-macOS-ARM64.tar.gz) · [Intel](https://github.com/sabbirimon/meshlit/releases/download/v2.0.49-studio.2/Meshlit-Studio-macOS-X64.tar.gz) | Extract the archive and open Meshlit.app |
| Linux x64 | [Linux archive](https://github.com/sabbirimon/meshlit/releases/download/v2.0.49-studio.2/Meshlit-Studio-Linux-X64.tar.gz) | Extract the directory and run Meshlit |
| Android ARM64 | [Android APK](https://github.com/sabbirimon/meshlit/releases/download/v2.0.49-studio.2/Meshlit-Android-arm64-debug.apk) | Debug-signed preview for physical phones |

## First local chat

1. Open **Models** on Android or **Models & providers** in Studio. Select the bundled Qwen model and load it.
2. Open **Chat** and send a short prompt. The reply can show elapsed time, token count and decode speed when the engine reports them.
3. To try another model, open the Hugging Face catalog, select a repository and inspect the available files. Public, ungated downloads work as a guest. For a gated model, sign in and check access on the publisher’s model page.

## Choose a model format and runtime

GGUF is the quickest first chat because Meshlit bundles a compatible local runner. Desktop Studio 2.0.50 also ships five optional Python adapters. Use the format your model publisher supplies when its architecture, tokenizer and runtime match a supported route.

| Desktop model package | Local generation route | What to provide |
| --- | --- | --- |
| GGUF | Bundled llama.cpp runner | A supported GGUF model and enough local memory. |
| Transformers SafeTensors | Transformers + PyTorch | A trusted local causal LM folder with config, tokenizer, and all weights referenced by its shard index. |
| Flax MessagePack | Flax Transformers + JAX | A supported folder containing `flax_model.msgpack`, config and tokenizer. The Python environment must expose the Flax Transformers API. |
| ONNX GenAI | ONNX Runtime GenAI | A model directory with `genai_config.json`, its ONNX graph and the accompanying tokenizer and model files. |
| OpenVINO IR | OpenVINO GenAI on CPU | A compatible export with its model, tokenizer and detokenizer IR files. |
| MLX checkpoint | MLX-LM on Apple Silicon | A supported MLX model folder and a native ARM64 Python environment on macOS. |

**To use an optional adapter**, open **Models & providers → Import model folder…**, register the trusted directory, then select its saved entry. Choose **Choose runtime** and point Studio to the Python executable in an environment with the matching libraries installed. Send a short prompt to check actual generation. The worker loads the model per request, so load time contributes to reply latency. [Adapter selection](companions/native-studio/extension/model-adapters.cjs) · [Generation workers](companions/native-studio/extension/model_worker.py)

**Other formats and devices.** The catalog can identify additional formats, including LiteRT, MLC and TensorRT artifacts. For a package without a local generation adapter, connect a compatible model-serving endpoint under **Models & providers**. That endpoint receives the prompts. On Android, GGUF is the documented first-chat path. ONNX availability depends on the Android runtime and the model’s input schema. The desktop Python adapters require their own host environment. [Desktop model guide](docs/desktop/FULL_STUDIO.md) · [Android inference implementation](core-inference/src/main/kotlin/com/meshlit/core/inference/OnnxOrtInferenceEngine.kt)

**Future applications.** An evaluation team could compare the same held-out labels across a Transformers export and an ONNX deployment, then use Meshlit’s paired-score sandbox to count improvements and regressions. A field team could summarize instrument readings offline after exporting them as numeric arrays. Routing larger jobs across a mixed fleet would also need workload-specific placement, recovery and end-to-end tests. [Use cases and measured sandbox timings](https://imon.com.bd/meshlit/)

## What you can do

| From the workspace | Try it |
| --- | --- |
| **Chat and create** | Ask a local model a question, delegate a named task to a connected provider, or preview a returned attachment before saving it. [Composer guide](docs/GUI_WORKFLOWS.md) |
| **Choose a model** | Inspect architecture, quantization, file size and context when available. Import a local file or connect an existing LM Studio or Ollama server. [Desktop model management](docs/desktop/FULL_STUDIO.md#managing-models-in-native-studio) |
| **Pair a device** | Pair nearby devices or enter a Studio device ID through a configured internet relay. Compare identities and approve the request on the receiving desktop. [Android pairing and reconnect](docs/GUI_WORKFLOWS.md#pair-an-android-phone-with-studio-over-the-internet) |
| **Code on desktop** | Choose **Open coding IDE**, open a folder and use the integrated terminal. The bundled Zig toolchain includes C and C++ compiler drivers. [Native Studio guide](docs/desktop/FULL_STUDIO.md) |
| **Give an agent a tool** | Configure a tool or provider, grant access and inspect its result in chat. Permissions depend on the tool, actor and device. [Operating rules](docs/RULEBOOK.md) · [Client hub](docs/CLIENT_HUB.md) |

## Hardware support and potential targets

| Hardware | Status | What you can rely on |
| --- | --- | --- |
| Android ARM64 phones | Public preview | Install the ARM64 APK for compatible Android devices. A Sharp AQUOS R7 recorded 20.0 decode tokens/s for one Qwen2.5 0.5B Q4_K_M reply at 2,048 context. This is a chat measurement on that phone. |
| Samsung Galaxy A20s and a Mac | Measured pairing | The phone reconnected to its paired desktop over LTE. This result verifies device identity after restart. It does not measure model sharding. |
| Windows x64, Linux x64, macOS Intel and Apple Silicon | Packaged desktop client | Install the matching desktop base, then the Studio extension. The sandbox timing chart below was measured on the Intel Mac. |
| Apple Silicon / Intel CPU | Optional desktop workers | MLX-LM requires native Apple Silicon Python and a compatible model. The OpenVINO GenAI worker explicitly selects CPU. Other runtimes have their own dependencies. |
| NVIDIA GPUs, other GPUs, NPUs, TPUs and FPGAs | Provider-dependent or prospective | An approved, compatible model server can serve requests from Meshlit. The server owns its hardware and model support. Built-in placement across these accelerators would need device-specific integration and qualification. |

### Productivity compared with mainstream runtimes

**Where Meshlit saves work.** From the same composer, select a registered model or a configured server and repeat a prompt. For labelled comparisons, feed baseline and candidate strings to the local paired-score task. This can reduce the scripts and interfaces a reviewer has to maintain.

**When to work directly with a runtime.** Use CUDA libraries for NVIDIA kernel and matrix tuning, MLX for Apple Silicon array programming, or OpenVINO device tools to profile a supported inference target. Meshlit provides the chat and evaluation interface. Its OpenVINO worker currently selects CPU even when the host has other devices.

**How to compare fairly.** To assess productivity, time a new user importing a package, obtaining a verified reply and switching runtimes. To assess generation speed, hold the model, quantization, prompt, context and output length fixed. Record load time, first token and warmed decode separately. Sandbox latency measures a different task.

[AQUOS R7 measurements](https://github.com/sabbirimon/meshlit/blob/v2.0.50-studio.1/docs/evidence/2026-11-24-aquos-r7/README.md) · [Desktop worker implementation](https://github.com/sabbirimon/meshlit/blob/v2.0.50-studio.1/companions/native-studio/extension/model_worker.py) · [NVIDIA cuBLAS](https://docs.nvidia.com/cuda/cublas/) · [OpenVINO device guide](https://docs.openvino.ai/2025/openvino-workflow/running-inference/inference-devices-and-modes.html) · [Apple MLX](https://ml-explore.github.io/mlx/build/html/index.html)

## On real devices

![One measured AQUOS R7 reply with Qwen2.5 0.5B Instruct Q4_K_M at 2,048 active context. It generated 73 output tokens at 20.0 decode tokens per second, taking 5.7 seconds overall.](docs/assets/aquos-chat-measurement.svg)

The AQUOS R7 had 12 GB of RAM and a Snapdragon 8 Gen 1. Decode speed measures output generation. Total elapsed time also includes work before the first token. Both numbers above describe the same reply. [Chat screenshot, model card and native runner measurements](docs/evidence/2026-11-24-aquos-r7/README.md)

On a Samsung Galaxy A20s, the phone paired with Studio on a Mac over LTE using the public relay and free WARP. After the app restarted, it verified the saved desktop identity. A separate desktop provider check returned a generated FLUX image to the chat preview. [Samsung reconnect capture](docs/evidence/2026-11-24-live-providers/samsung-relay-reconnected.png) · [Generated image](docs/evidence/2026-11-24-live-providers/flux-sailboat.webp)

## How the pieces connect

| Component | Implementation | Scope |
| --- | --- | --- |
| Android app | Kotlin, Jetpack Compose and native inference code | Phone UI, model management, permissions and device services. [Android and desktop parity](docs/ANDROID_DESKTOP_PARITY.md) |
| Native Studio | Rust launcher, VSCodium workbench, JavaScript extension and native llama.cpp server | Desktop chat, coding and local model serving. The desktop package runs without a JVM. [Migration details](docs/desktop/NATIVE_MIGRATION.md) |
| Layer placement | C admission kernel and optional Goose host experiment | Estimates how to distribute model layers across workers with different budgets. [Goose planner source](companions/pipeline/layer-placement.goose) · [Pipeline execution and recovery](docs/layer-pipeline-and-recovery.md) |
| HyperL™ | Separately licensed compute workbench and standalone engine | CPU recipes, native kernels and hardware experiments. [Meshlit integration](HYPERL.md) · [Standalone HyperL project](https://github.com/sabbirimon/HyperL) |

GitHub’s language chart counts source bytes on the default branch. The Android app and shared modules still account for much of Meshlit’s Kotlin. The Goose experiment is a single host-side planner. For clustering, device pairing establishes identity first. Running layers of an oversized model across multiple physical phones still requires a reproducible hardware demonstration. [Architecture](docs/architecture/current-state.md) · [Release evidence](docs/RELEASE_EVIDENCE.md)

## Build and run

Use **JDK 21**, Android SDK **37**, Python 3, Git and the checked-in Gradle wrapper.
The application requires Android 7/API 24 or later. Current APK targets are
ARM64 phones and x86_64 emulators; runtime support still depends on ABI, memory,
OS and available backends. Tool versions are pinned in
[libs.versions.toml](gradle/libs.versions.toml); do not downgrade them to match old guides.

```sh
git clone https://github.com/sabbirimon/meshlit.git
cd meshlit
# Configure JAVA_HOME and ANDROID_HOME for your installed JDK/SDK.
sdkmanager 'platforms;android-37.0' 'build-tools;37.0.0'
python3 scripts/prepare-bundled-model.py
./gradlew :app:assembleMeshlitV1Debug :app:assembleMeshlitV2Debug \
  --max-workers=2 -Pkotlin.compiler.execution.strategy=in-process
```

The preparation script downloads the **real revision-pinned 491,400,032-byte GGUF**
and verifies size/hash. Model weights, APKs, credentials and build outputs are
excluded from Git. Review [model provenance](app/src/main/assets/models/README.md).
Fresh builds need network access for declared dependencies and the pinned asset.
Both flavors share the current main UI; some legacy tools remain.

```sh
adb install -r app/build/outputs/apk/meshlitV1/debug/app-meshlitV1-arm64-v8a-debug.apk
# Use the x86_64 APK instead for a matching emulator.
```

Open Models, confirm Bundled/Installed, load the starter and send a short prompt.
Grant optional permissions only for features you enable. Startup loading uses the
remembered installed model after SDK initialization and resource checks.

### Build experimental native layer workers

For native CPU checkpoints and pipeline execution, install CMake plus Android
NDK 28.2.13676358, then build the pinned optional source for each required ABI:

```sh
python3 scripts/sync-optional-sources.py runanywhere-llama
python3 scripts/build-pipeline-native.py --android --abi arm64-v8a \
  --ndk "$ANDROID_HOME/ndk/28.2.13676358" --jobs 2
# Repeat with --abi x86_64 for an emulator, then rebuild the APK.
```

CPU Android is the tested native path. Compiler switches for CUDA, ROCm, Metal,
Vulkan, OpenCL, SYCL, MUSA or CANN do not establish usable device acceleration.
Read [build instructions](AGENT_BUILD.md) and [host proof procedure](docs/layer-pipeline-and-recovery.md)
before treating an adapter or placement plan as execution evidence.

### Tests

```sh
./gradlew :core-observability:testDebugUnitTest :core-inference:testDebugUnitTest \
  :core-mcp:testDebugUnitTest :core-cloud-mcp:testDebugUnitTest \
  :app:testMeshlitV1DebugUnitTest :app:testMeshlitV2DebugUnitTest \
  :app:lintMeshlitV1Debug :app:lintMeshlitV2Debug
python3 scripts/validate-feature-map.py
python3 -m unittest discover -s companions/crawler/tests -v
```

## Auditing and privacy

Under **Settings → Audit and telemetry**, you can enable encrypted local history, set retention and export metadata to JSONL or CSV. Optional OpenTelemetry export sends metadata to a collector you configure. Meshlit audit collection and export default off. A development build of the RunAnywhere SDK separately attempted to reach its telemetry endpoint. Online providers and remote tools contact the destinations you select. [Audit setup](docs/AUDIT_TELEMETRY.md) · [Privacy policy](docs/PRIVACY_POLICY.md) · [Terms of use](docs/TERMS_OF_USE.md)

## Guides and contributions

- **Using Meshlit** — [Desktop and Android GUI walkthrough](docs/GUI_WORKFLOWS.md) · [User manual](docs/USER_MANUAL.md) · [Operating rules](docs/RULEBOOK.md)
- **Working on the source** — [Build guide](AGENT_BUILD.md) · [Contributor guide](CONTRIBUTING.md) · [Documentation index](docs/DOCUMENTATION_STATUS.md)
- **For AI coding agents and evaluators** — [Repository instructions](AGENTS.md) · [Machine-readable feature inventory](docs/feature-map.json) · [Discovery index](llms.txt)

To contribute a hardware result, include the device, build, model and quantization, active context, steps and observed outcome. Pairing records, chat timings and layer-execution results answer different questions. [Physical device test guide](docs/physical-device-test-guide.md)

## License and upstream credit

Meshlit's application source retains its existing [Apache-2.0 license](LICENSE).
The separate [core-hyperl](core-hyperl/LICENSE) alpha.6 module contains newly covered
HyperL Community and Enterprise licensed code, with earlier Apache grants preserved.
See [its scope and modifications](core-hyperl/MODIFICATIONS.md). Third-party
components keep their own licenses and notices. RunAnywhere, llama.cpp, Compose,
OpenTelemetry, JSch, CodeMirror and the optional Crawl4AI/Soup/OpenClaw integrations
are credited in their module/source documentation. Optional source revisions and
licenses are recorded in [sources.lock.json](vendored/sources.lock.json).
Stryker supplied product inspiration; GPL source/assets were not copied into this
Apache-2.0 implementation. No upstream project endorsement is implied.

Meshlit is a project by IMON. [Authors](AUTHORS.md) · [Notices and artwork credits](NOTICE)
