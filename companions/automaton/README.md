# Automaton in Meshlit

Open **General Chat → + → Automaton** or enter `/automaton`. Pick a mode for this run. **Settings → Automaton** controls the preferred mode, model destination, planner token limit, original state database and local plan review. The composer action keeps your draft while you choose.

| Mode | Operations in Studio |
| --- | --- |
| Original Conway | Validate a Conway plan, inspect skill metadata and instructions, read an existing runtime's state and activity counts, or save the complete original source archive. |
| Meshlit | Count text, summarize numbers, compare predictions in the offline WebAssembly sandbox, or send a task to the chosen model. |
| Hybrid | Validate a local calculation plan with Conway code and execute its steps with Meshlit. Choose **Measure numbers locally and explain the result** to send just the computed statistics to a model. **Draft a plan** runs the upstream Conway planner against a Meshlit model route and returns its validated plan for review. |

To try Hybrid offline, choose **Summarize numbers**, enter `[2,4,6]`, and select **Run now**. Chat shows count 3 and mean 4 with the execution steps. **Save and pause** stores the reviewed input in desktop secret storage. The reply contains the resume command. Paste it into chat after reopening Studio. Successful resumption consumes the checkpoint. Pause and original database inspection require a Studio host with Node's SQLite module.

## Model destinations

**Local only** is the default. Studio uses the chosen local model or its packaged model when the current chat points to a remote service. To send a model step elsewhere, configure the model in **Models & providers**, select it, then choose **Selected** in Automaton's model route setting. The operation picker displays the model and destination. External model requests require Studio's sharing permission. The sandbox calculations execute on the device.

A configured provider can be a cloud endpoint, a paired model host or a compatible model-serving cluster coordinator. Studio uses the coordinator's chat endpoint and its existing credential binding. The coordinator owns its worker placement. A paired single host also appears as a valid model destination. Cluster membership and layer placement require evidence from the coordinator. There is no automatic failover to another destination.

## Original Conway distribution

The repository pins the entire [Conway Automaton source](https://github.com/Conway-Research/automaton/tree/d8f816881fd24b6f5e3d616e59edec387a447667) as a Git submodule. This includes the original runtime, creator CLI, constitution, memory, heartbeat, wallet, lineage, skills and self-modification modules under their upstream MIT license. The desktop extension contains an exportable source ZIP from that exact Git object. Use the upstream documentation for a standalone installation. Studio's Original commands operate on plans, skills and a read-only database snapshot. The standalone daemon owns its setup, wallet and lifecycle. Its last recorded state can outlive its process.

To populate the complete development source, run `git submodule update --init -- companions/automaton/upstream`. Rebuild the checked-in browser-compatible adapter using `python3 scripts/build-automaton-adapter.py --esbuild /path/to/esbuild` with esbuild 0.27.3. Add `--check` to verify the generated bundle. The adapter includes the upstream MIT notice. The upstream planner's financial fields are estimates. Meshlit's planning session has no assigned Conway funds.

## Android

On experimental builds, open **Chat → + → Tools and workspaces → Automaton** or **Settings → Agents & memory → Automaton**. Choose a mode and run its offline operations. Android remembers the selected mode. Choose **Review result in chat** to add a completed result to your draft, then send it through an available Android chat route. Model-backed steps, original database inspection, source ZIP export and saved run checkpoints are desktop features.

## Extending an adapter

Declare each operation's stable ID, supported modes and required host capability in `automaton.cjs`. The same registry drives desktop and Android availability. Keep platform access in the injected host adapters. A new operation needs input validation, an observable result, cancellation behavior and a regression test. Receipts carry their schema version, run ID, execution steps and the Conway revision when applicable. Update the submodule, revision references and reproducibility checks together when adopting a new upstream version.
