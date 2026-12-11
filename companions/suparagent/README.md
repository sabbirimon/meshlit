# Suparagent companion for Meshlit Studio
<!-- meshlit-document-tracking:start -->
Tracking reconciled 2026-11-14: [Plan](../../PLAN.md) · [Progress](../../PROGRESS.md) · [Document status](../../docs/DOCUMENTATION_STATUS.md).
Scope: optional host/schema/reference; not a bundled qualified service. Phase labels in older sections retain their original scope.
<!-- meshlit-document-tracking:end -->

Suparagent belongs to **Meshlit's bot and coworker experience**. HyperL remains
responsible for execution, sharding and placement; Suparagent is a separate
owner-installed application, not an inference backend or bundled agent runtime.

## Available in Studio source

- **Bots → Companion services → Suparagent** saves local API/workspace addresses,
  checks its public health endpoint on request, and opens its workspace in the
  system browser. Nothing starts when an address is saved.
- **Export for Suparagent**, on each saved bot and its details page, writes a
  local `suparagent.agent` version 1 JSON file. This carries only the bot's name
  and instructions. Use Suparagent's agent import to create a copy, then choose
  its engine and workspace there. No connection credentials, model IDs, access
  grants, workspace paths, conversations, memories or schedules are copied.
  Instructions themselves are plain text: review them before sharing the file.
- Source preparation supports the pinned `suparagent` companion, without running
  upstream hooks, dependency installers or services.

```sh
python3 companions/agents/prepare.py \
  --cache /absolute/external-source-cache --source suparagent
```

Follow the pinned upstream [self-hosting guide](https://github.com/Anil-matcha/suparagent/blob/8ededd4b0f6b0021ac507d0ca05ae83bce48a2df/docs/SELF-HOSTING.md)
for installation. The reviewed backend requires Python 3.14 or later; its
desktop development guide requires Node.js 22+, uv and an available engine.
Docker is for optional isolated agent computers. Dependencies, provider access
and platform compatibility are not installed or qualified by Meshlit.

For a running self-hosted web service on this computer, default API and workspace
origins are `http://127.0.0.1:8000`. Choose **Save addresses**, **Check endpoint**,
then **Open workspace**. Use the actual configured port if different. The desktop
app has its own launch authentication and dynamic port; do not copy its private
launch token into Meshlit or assume browser handoff works for that instance.

Checks read `/api/v1/health` with no cookies or authorization header, a five-second
deadline and a 64 KiB response limit. Redirects and non-loopback destinations are
rejected. `{"status":"ok"}` means only that an endpoint responds, **not** verified
service identity, authenticated access, model readiness or a working agent.

## Feature placement and next steps

| Feature | Owner | State |
| --- | --- | --- |
| Coworker teams, memory, routines, task boards, computers | Suparagent workspace through Meshlit | External workspace handoff |
| Portable bot instructions | Meshlit → Suparagent native agent import | Export implemented; live import qualification pending |
| Models and provider accounts inside Suparagent | Suparagent | Configured separately; never inferred from a Meshlit profile |
| Local/cluster inference supplied to a compatible API engine | HyperL service, Meshlit configuration | Separate integration/qualification gate |
| Native Meshlit routine/delegation/approval synchronization | Meshlit | Planned; no automatic permission inheritance |
| Reinforcement learning or autonomous weight updates | Separate training/evaluation subsystem | Not supplied by this connector |

An upstream MCP implementation used internally by agents is not a reviewed
external Meshlit MCP endpoint. The Suparagent card deliberately offers no inherited
OpenMausBot pairing action. Its own permissions, sign-in, storage and billing apply.
No runtime code or dependency packages are vendored here.

## Provenance and validation

Reviewed repository: <https://github.com/Anil-matcha/suparagent>

Pinned commit: `8ededd4b0f6b0021ac507d0ca05ae83bce48a2df`.
Root license: Apache-2.0. See `upstream-review.json` for SHA-256s of the reviewed
license, health router and portable agent format implementation. The integration
code is original Meshlit code using that public file and endpoint contract.
Preserve upstream licenses/notices in any later redistributed runtime package.

```sh
node --test companions/studio-runtime/extension/companion-client.test.cjs \
  companions/studio-runtime/extension/companions.test.cjs \
  companions/studio-runtime/extension/bots.test.cjs \
  companions/studio-runtime/extension/suparagent-profile.test.cjs
```

29 focused tests and the full 235-test Studio extension suite passed on
2026-11-14. The pinned source preparation command also fetched and verified the
exact revision and root license in an external cache; no dependencies ran. These cover local-only configuration,
read-only bounded health, cancellation, export shape, no inherited credentials or
grants, native save cancellation, stale/deleted profiles, local file-only output,
write errors and webview injection resistance. Those health responses and filesystem
interfaces are test doubles. The later live qualification below is separate;
agent generation, Docker computers and packaged Meshlit UI remain separate gates.

## Live Intel Mac workspace qualification — 2026-11-14

The pinned web workspace now builds and serves on this Intel Mac at
`http://127.0.0.1:8000`. A separate isolated database passed authenticated native
import of an actual Meshlit-exported agent and native export; its imported action
policy remained **ask**. This test ran no model, provider task or computer tool.
The persistent workspace is clean and retains normal upstream owner setup:
no passphrase has been assigned for the user, and **loopback trust remains off**.
Suparagent's own first-run setup is separate from passwordless Meshlit chat.

The pinned full install cannot provide local Whisper here: ONNX Runtime 1.31.1
has no Intel macOS wheel/sdist. The tested core install keeps all selected lockfile
versions and omits only the lazy local-speech packages:

```sh
uv sync --frozen --no-dev --python /usr/local/bin/python3.14   --no-install-package faster-whisper --no-install-package onnxruntime   --no-install-package ctranslate2
```

Cryptography 50.0.1 built locally; no upstream source or dependency version was
changed. Local Whisper reports unavailable. Frontend dependencies installed with
lifecycle scripts disabled, then the reviewed static build succeeded with Next
telemetry disabled.

For this workstation, state/logs and a retained launch helper live under
`/Users/code/Documents/Codex/output/suparagent-local-20261114`. After stopping an
existing process, `python3 /Users/code/Documents/Codex/output/suparagent-local-20261114/launch.py workspace`
starts the same loopback workspace. No login/startup service was registered.
The API metadata gate is enabled because upstream requires it even for agent
imports; **HOST_EXECUTION_DISABLED=true** blocks native engine/tool processes,
and local tools/browser remain disabled. No existing provider credentials were
inherited or accounts connected. Enable actual execution only through a separate
reviewed setup and qualification.

[Exact local evidence and limits](live-checkpoint-20261114.json).
