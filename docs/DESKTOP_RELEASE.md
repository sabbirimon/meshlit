
<!-- meshlit-document-tracking:start -->
Tracking reconciled 2026-11-14: [Plan](../PLAN.md) · [Progress](../PROGRESS.md) · [Document status](DOCUMENTATION_STATUS.md).
Scope: desktop/server; individual acceptance gates apply. Phase labels in older sections retain their original scope.
<!-- meshlit-document-tracking:end -->
## Wireless pairing preview

[Get peers-2026.12.16](https://github.com/sabbirimon/meshlit/releases/tag/peers-2026.12.16) for Android ARM64 or Intel Mac. Check the release’s SHA256SUMS.txt. The APK uses development signing and the Mac app uses an ad hoc signature without Apple notarization. Keep your existing Android data if the signatures do not match. The Windows, Linux and Apple silicon packages listed below predate pairing.

Open **Settings → Pair devices** on each device. Select **Same Wi-Fi** and enter the host’s private IPv4 address with a port above 1023 on both devices. Or use **WAN gateway** for an encrypted room at imon.com.bd. Both parties must choose the same mode.

For one test, choose **Host → Create invite** and share the two lines privately as a single 32-character code. On the other device choose **Join**, enter that code and press **Join and test** within 75 seconds. The connection closes after five verified sums.

To retain a pairing, select **Remember this peer** on both devices before starting. Each user sets a separate local passphrase with at least 12 characters. The app stores one encrypted pairing per profile. Never share the passphrases. Reopen the same route, unlock each side and select **Reconnect**. Optional retry applies to connection checks only. To change peers or recover from a lost passphrase, use **Forget peer** on each device and pair again.

For **Two-model answer**, start a general local model in Chat on both devices. Open the saved pairing on both and select this mode. Enter a short question on the original host only, then unlock and press **Run together** on both sides. Both models answer independently. The host compares the replies. Never treat agreement as proof of accuracy. A failed question is not automatically replayed.

[Mac and R7 tests](https://github.com/sabbirimon/meshlit/blob/feature/native-rust-c-goose-2026-12-11/docs/MAC_R7_LINK.md) include the separate experimental USB layer split.

Under Local models, choose Auto and optionally enable local intent classification. Only ambiguous ordinary prompts are classified. The selected model stays available. Idle background models can be unloaded after 5, 15 or 30 minutes. Never is the default. Multiple models require enough available memory and CPU slots.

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
