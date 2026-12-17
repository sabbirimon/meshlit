
<!-- meshlit-document-tracking:start -->
Tracking reconciled 2026-11-14: [Plan](../PLAN.md) · [Progress](../PROGRESS.md) · [Document status](DOCUMENTATION_STATUS.md).
Scope: desktop/server; individual acceptance gates apply. Phase labels in older sections retain their original scope.
<!-- meshlit-document-tracking:end -->
## Optional Puku Live integration in source

The desktop chat now supports message actions, pinned exchanges and navigation within a chat. Use Settings → Puku Live to choose a trusted companion application. On macOS point to Puku Live.app and on Windows to Puku Live.exe. The composer menu opens companion panels without sending chat history. The explicit copy command replaces the system clipboard. Private companion files are excluded from MeshLit source and builds.

## MeshLit Desktop · 16 December 2026

Download the ZIP for Windows x64, Linux x64 (Ubuntu 26.04, glibc 2.43+), Apple silicon (macOS 26+, ARM64) or Intel Mac. Extract the complete folder and launch **MeshLit.exe**, **./MeshLit** or **MeshLit.app**. These standalone packages contain Qwen, a local CPU inference server and twelve avatars. Check SHA256SUMS.txt before opening. The Windows and Linux builds are unsigned. The Mac app is ad hoc signed and unnotarized.

Choose an avatar under **Companions**. Use **Settings → Local models** to load a trusted GGUF alongside your active model. Switching models starts a new chat. The available RAM and logical CPUs limit the number of loaded models to at most four. In **ARTEX findings**, open a JSON export, inspect its severity counts, then draft a local review or explicitly send the counts to an HTTPS chat completions provider configured in Settings. The optional cloud action sends the totals and built-in reviewer instructions. Model replies are advisory.

The Android companion and Intel Mac Studio extension are separate earlier builds. The new model controls and assisted review are in the standalone desktop ZIPs.

### Route prompts between local models

1. Start Qwen and open **Settings → Local models**. Drop another trusted GGUF into the panel and choose **Load and select**.
2. Assign roles such as **Code** and **Analysis**. **Auto** uses keywords such as “debug Python” or “review ARTEX” and shows its decision in chat. When no specialist matches, it tries General, then another eligible local model. **Selected only** pins the selected model.
3. Automatic routing carries up to four recent turns between local models. Explicit model switches reset the conversation. Role overrides last for this session. The router picks one model per turn and never chooses a cloud endpoint.

### Optional 18+ text model

Adults can separately download MeshLit-Adult-Companion-Q4_K_M.zip and check its companion .sha256 file. It contains a renamed, unmodified [Null-Guard Qwen3 0.6B Q4_K_M](https://huggingface.co/Null-Guard/Qwen3-0.6B-Uncensored-GGUF/tree/d3f83a80b4ad4c1ba057d95d99234ba6df1e76bb) and its Apache 2.0 license. Extract the GGUF. Choose Sable, Rook, Marina or Nila, enable **I am 18+ and want mature chat** in Settings, and load the model. Start a scene or ask for romantic roleplay. Turning off mature chat clears the conversation and blocks the Adult role. These labels use filenames and user choices. They cannot verify age or classify the contents of arbitrary GGUF files. Small third-party models can produce unwanted or inaccurate text.
