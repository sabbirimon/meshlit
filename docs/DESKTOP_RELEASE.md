
<!-- meshlit-document-tracking:start -->
Tracking reconciled 2026-11-14: [Plan](../PLAN.md) · [Progress](../PROGRESS.md) · [Document status](DOCUMENTATION_STATUS.md).
Scope: desktop/server; individual acceptance gates apply. Phase labels in older sections retain their original scope.
<!-- meshlit-document-tracking:end -->
## Optional Puku Live integration in source

Open **Puku Live** in the composer. Full builds include the Live workspace with voice, browser previews, Plan, Autopilot, recording, decisions and connected tools. **← MeshLit** hides that workspace. The native chat, ARTEX and local model fleet stay open. A blank **Settings → Puku Live · desktop integration** path selects the bundled runtime first. A configured standalone application takes priority. Standard builds need an installed Puku Live app. Opening a panel never sends chat history. **Copy draft and open chat** replaces the system clipboard. Review the destination before pasting.

### Built-in HyperL and Live · 17 December 2026

**Settings → Built-in HyperL** shows the compiled revision. Use **Check memory budget** for a fresh estimate. Before starting desktop inference, MeshLit checks space for the model and 512 MiB of working memory. Graph execution accounts for both the native work buffers and the caller's outputs. Other applications may change the available memory after admission.

**Local models → Decision engine** routes by local role and prompt terms. Short continuations can follow the previous request. Automatic selection skips stopped workers. Selected only stays with the chosen model. Private conversations always use their managed local model. The separate **Decide** panel in Live asks a local model to select a label.

To build the combined package, set `MESHLIT_LIVE_RUNTIME` to the absolute path of a trusted unpacked Puku Live 1.4.4 app when running `scripts/package-native-desktop.py`. The package contains a helper process with a separate window. Live uses Puku's existing local data and requires its usual CLI, accounts and device permissions. The camera, screen and microphone stay under user control. Closing or hiding Live can leave background tasks running. Quit Live from its menu to end them. Keep combined packages private. Standard builds omit this runtime.

The desktop source sync follows `sabbirimon/HyperL` branch `feature/native-mlir-engine`. It pins compatible C tensor sources and the Rust memory library by commit and SHA-256. Changes to licences, dependencies or the local graph ABI require review. MeshLit's multi-output graph adapter stays local. New source pins enter the next desktop build. Running applications do not replace executable files. Inspect the current pin with `python3 scripts/sync_hyperl.py`.

The **HyperL desktop sync** workflow on main checks at 00:17 and 12:17 UTC. It runs native and desktop tests before updating `feature/live-desktop`. Manual dispatch also runs tests on unchanged pins. A rejected check leaves the previous revision in place.

### Live desktop

In a combined build choose **Puku Live → Desktop**. In a standalone Live window use the **Desktop** composer mode. Choose **Text instructions** for the bundled Qwen model, **Guide me** for screen help or **Control with review** for a short supervised task. Screen modes require the optional driver and a vision-capable model. An online model receives screenshots. For offline work choose Local only and a trusted local endpoint that handles images on the device. The helper uses the text model in this same MeshLit package even when opened outside Applications.

Type a correction in **Change direction** or speak it in solo voice. Pause invalidates pending actions. Stop cancels remaining work. After resuming, check the new screen before approving input. The helper can perform up to seven input steps within three minutes. These controls use snapshots and the selected provider. Private MeshLit sessions remain separate.

### Local database files

In Live 1.4.4, open **Excerpt → SQLite / DuckDB**. Choose a trusted local file and preview a table. Attach only the excerpt you intend to share. Use **Change one record** for a simple table with one primary key. Back up the database, review the path and before/after values, then confirm or cancel. Each change requires its own confirmation. SQLite uniqueness conflicts abort the edit even on tables configured to replace rows. Close other writers first. Use SQLite for frequent small local updates and DuckDB for analytical reads. The helper leaves the original database format in place.

### History and private sessions in this build

**Normal conversations.** Completed exchanges and pins save in local plaintext by default. Use **Saved chats** to reopen or delete a section. **History** jumps within the current chat. Hover the marks on the left for a quick preview on wider windows. Change **Settings → Save normal chat history on this device** to start a fresh chat with a different saving choice.

**Private conversations.** Select Sable, Rook, Marina or Nila in **Companions**, then choose **Settings → I’m 18+ · Start private chat**. The selected local model handles text only. Voice, routines, saved history and the Puku Live handoff are unavailable during a private session. Use **Show earlier turns** to recall messages, or **End & clear** to discard them. Leaving the window or two idle minutes also ends the chat.

Long normal conversations continue in new 64-exchange sections, with four turns of overlapping context. Find these files in the **chat-history** directory beside **companions.json**. Deleting a section removes its local file. Overlapping turns may exist in adjacent sections.

Private history keeps up to 64 exchanges encrypted in memory with AES-256-GCM and a fresh key per session. Only a model managed by this app can answer. The private window uses the selected model and unloads it at the end. The session key is discarded on exit. Messages can be visible during input, display and inference. System snapshots, swap, compromised devices, older files and backups fall outside this protection.

Use **Previews** to open the Puku Live 1.4.4 browser and app rail. The **Puku Live** menu also opens its chat, Plan, Autopilot, agent teams, tools, local model decisions and activity views. The separate app controls its own permissions and saving choices. Its private mode requires its own opt-in.

## MeshLit Desktop · 16 December 2026

Download the ZIP for Windows x64, Linux x64 (Ubuntu 26.04, glibc 2.43+), Apple silicon (macOS 26+, ARM64) or Intel Mac. Extract the complete folder and launch **MeshLit.exe**, **./MeshLit** or **MeshLit.app**. These standalone packages contain Qwen, a local CPU inference server and twelve avatars. Check SHA256SUMS.txt before opening. The Windows and Linux builds are unsigned. The Mac app is ad hoc signed and unnotarized.

Choose an avatar under **Companions**. Use **Settings → Local models** to load a trusted GGUF alongside your active model. Switching models starts a new chat. The available RAM and logical CPUs limit the number of loaded models to at most four. In **ARTEX findings**, open a JSON export, inspect its severity counts, then draft a local review or explicitly send the counts to an HTTPS chat completions provider configured in Settings. The optional cloud action sends the totals and built-in reviewer instructions. Model replies are advisory.

The Android companion and Intel Mac Studio extension are separate earlier builds. The new model controls and assisted review are in the standalone desktop ZIPs.

### Route prompts between local models

1. Start Qwen and open **Settings → Local models**. Drop another trusted GGUF into the panel and choose **Load and select**.
2. Assign roles such as **Code** and **Analysis**. **Auto** uses keywords such as “debug Python” or “review ARTEX” and shows its decision in chat. When no specialist matches, it tries General, then another eligible local model. **Selected only** pins the selected model.
3. Automatic routing carries up to four recent turns between local models. Explicit model switches reset the conversation. Role overrides last for this session. The router picks one model per turn and never chooses a cloud endpoint.

### Optional 18+ text model

Adults can separately download MeshLit-Adult-Companion-Q4_K_M.zip and check its companion .sha256 file. It contains a renamed, unmodified [Null-Guard Qwen3 0.6B Q4_K_M](https://huggingface.co/Null-Guard/Qwen3-0.6B-Uncensored-GGUF/tree/d3f83a80b4ad4c1ba057d95d99234ba6df1e76bb) and its Apache 2.0 license. Extract the GGUF. Choose Sable, Rook, Marina or Nila, load the model, then choose **I’m 18+ · Start private chat** in Settings. Use **Scene** to choose a role and location. Ending private chat clears the session and blocks the Adult role. These labels use filenames and user choices. They cannot verify age or classify the contents of arbitrary GGUF files. Small third-party models can produce unwanted or inaccurate text.
