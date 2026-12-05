# Strong Stools — how to use it

Updated 2026-12-05. This is the operator guide for the Strong Stools defensive
toolbox: what it is, how to use it, and where its boundary sits. The catalogue
is analysis-only by design — it reads material you supply and reports only what
that evidence supports.

---

## 1. What Strong Stools is

Strong Stools is a **local-first defensive toolbox** inside Meshlit. It has no
account, no login, no setup token and no separate client. You supply material,
it analyses that material, and it tells you what the evidence supports.

It exists to make defensive review available *inside the tool you already have*,
rather than requiring a separate security product, a separate account, or
sending your evidence to a service you don't control.

Three entry points, all the same toolbox:

| Where | How to open it | Best for |
| --- | --- | --- |
| **Android** | Settings → Strong Stools | Review on the phone, from the field |
| **Desktop** | Studio → Security & access → Strong Stools | Long sessions, big files, side-by-side with other panels |
| **Chat composer** | Ask in chat with the Strong Stools grant enabled | The on-device model drives the tools itself |

---

## 2. The one thing to understand first

> **Strong Stools analyses material. It never touches a target.**

It does not scan, probe, connect to, or attack anything. There is no exploit
chain, no credential attack, no weaponised payload, no evasion step in the
catalogue — and that is enforced by a test, not just by intent.

What this means in practice:

- The **only** input is material you paste in or load from a file.
- The **only** output is an analysis of that material.
- If you want active testing, that is a separate authorised environment
  (see §8, the ARTEX companion).

This boundary is the point. It is what lets you run the toolbox over production
logs, live configurations and real findings without any risk of the tool
touching anything.

---

## 3. The model source — where the reasoning happens

Strong Stools does not talk to a model API directly. It uses Meshlit's existing
inference routes, so you already have the credentials and the connections
managed.

| Source | Where the analysis runs | Where your material goes | Cost |
| --- | --- | --- | --- |
| **Local offline model** | Meshlit's own CPU process on this machine | **Nowhere — it never leaves the machine** | Free |
| **LAN cluster** | Your inference server | Your own network | Your server |
| **Self-hosted gateway** | Your OpenAI-compatible gateway (e.g. `http://127.0.0.1:3001/v1`) | Your infrastructure | Yours |
| **Cloud paid provider** | A hosted provider | A third party, under their policy | Billed to you |

**Choosing the local tier is the default and the recommended one.** It is the
only tier that works with the device in airplane mode, and the only one where
your evidence never crosses a network boundary.

### On the Android app

The Android screen runs against the GGUF you have loaded in Meshlit. Load one
first:

1. Open **Models**
2. Load a local model (the bundled Qwen starter is verified in full before load)
3. Go back to **Settings → Strong Stools**

The screen tells you which model is loaded and confirms it is running on-device.
If no model is loaded, the Run button stays disabled and says so — it does not
fall back to anything else.

### On the desktop app

**Studio → Models → Local offline → Load**, then open Strong Stools. The panel
shows the model name it will use. The self-hosted gateway must be addressed by
its literal loopback address (`http://127.0.0.1:3001/v1`); Meshlit allows
cleartext HTTP only on literal loopback for a deliberate reason, and a gateway
reached over the network must use HTTPS.

---

## 4. The scope record — the one piece of setup

Some tools reason about a **named system**: its exposure, its attack surface, the
threats against it. Those tools need a **recorded scope** first.

A scope record is *your own statement* that you are authorised to work on that
target:

- **Target** — what you are authorised to test
- **Basis** — why (signed engagement letter, ticket reference, written approval)

Meshlit records it so the same approval applies to runs started from the chat
composer. It does **not** verify the claim, and it never infers authorisation
from a target looking local, private or reachable.

**Which tools need one:** `surface-mapper`, `threat-model`, `network-review`.

**Which don't:** everything else. Those read only the material you supply, so
they run immediately with no setup. The screen labels each tool as requiring a
scope or not.

The scope record is stored on your device with owner-only file permissions. It
is not a credential and grants no permission anywhere.

---

## 5. Procedures — how to actually use it

### Procedure A — Review material you have (no scope needed)

The most common case. Ten tools work this way.

1. Open Strong Stools.
2. Pick the tool that matches your question (see §6).
3. Paste the material, or use **Load material from file** (desktop) / paste
   into the Material field (Android).
4. Press **Run**.
5. Read the result. It comes back as Summary → Observations → Gaps →
   Recommended review actions.

*Example:* you have an nginx config export. Pick **Configuration audit**. It
will tell you which listeners are declared, which peers are trusted, whether
TLS verification is on, what's missing around expiry and redaction, and hand
back a proposed change plus a rollback plan for the owner to review.

### Procedure B — Review a named system (scope needed)

1. Open Strong Stools.
2. Fill in **Target** and **Basis**, press **Record approved scope**.
3. Pick a scope-required tool (Surface mapper / Threat model / Network exposure review).
4. Supply the material that describes that system — the host list, the
   architecture description, the firewall and listener configuration.
5. Press **Run**.

The tool works from your supplied description only. It does not resolve, connect
to, or probe anything you named. The result is a review for the owner of that
system.

### Procedure C — Let the on-device model drive the toolbox from chat

1. Open the chat options and enable **StrongStools defensive analysis tools**
   under *Permissions and tools*.
2. Ask in plain language — "review this config", "triage these findings",
   "audit these dependencies" — and paste or attach the material.
3. The local model calls the tools itself: `strong_stools_list` to read the
   catalogue, `strong_stool_prepare` to build the brief, and
   `strong_stool_scope_record` when you tell it you have authorisation.

The model may also ask you to record a scope before a target-reasoning tool
runs. That request is genuine — the tool is genuinely blocked without one.

The chat path hands the model a **brief**, not a canned answer: the tool
returns the system instruction and the user turn, and the model does the
analysis itself. That is why a model that cannot follow the tool protocol will
fail here but still work on the dedicated screen.

### Procedure D — Run an active test in your own ARTEX instance

Only if you operate ARTEX. See §8.

---

## 6. Which tool to pick

### Evidence and review
| Tool | Input | Use it when |
| --- | --- | --- |
| **Evidence review** | notes | You have assessment evidence and need to know what it actually shows |
| **Log analysis** | notes | You have logs and want the notable sequence, without guessing at intent |
| **Incident triage** | notes | You have incident observations and need a defensible timeline |
| **Report builder** | notes | You need to hand an owner a remediation report |

### Surface and architecture
| Tool | Input | Use it when |
| --- | --- | --- |
| **Surface mapper** 🔒 | value | You have a host/service/endpoint list and want an inventory with gaps named |
| **Threat model** 🔒 | value | You want assets, trust boundaries and ranked risks for a system |
| **Network exposure review** 🔒 | file | You have firewall/listener config and want unintended exposure found |
| **Secure code review** | file | You have source and want untrusted-input handling checked |
| **Container & image review** | file | You have a Dockerfile or compose file and want unsafe defaults found |

### Cryptography and secrets
| Tool | Input | Use it when |
| --- | --- | --- |
| **Cryptography review** | file | You have crypto config and want nonce/algorithm/key-handling checked |
| **TLS & certificate review** | file | You have certificate or TLS config and want expiry/chain/verification checked |
| **Secret exposure review** | file | You want to know which credentials are in a file — **without them being repeated back to you** |

### Configuration and supply chain
| Tool | Input | Use it when |
| --- | --- | --- |
| **Configuration audit** | file | You have a config and want missing controls enumerated |
| **Dependency triage** | file | You have a package inventory and supplied advisories |
| **Supply chain review** | file | You have build/signing/registry config |

### Access, identity and data
| Tool | Input | Use it when |
| --- | --- | --- |
| **API authorisation review** | notes | You have access-control design and test results |
| **Identity & access review** | notes | You have roles, permissions and account lifecycle evidence |
| **Data protection review** | notes | You have a data flow and need it checked against stated purpose |
| **Privacy impact review** | notes | You want a privacy check before release |

### Operations
| Tool | Input | Use it when |
| --- | --- | --- |
| **Patch & update review** | notes | You have advisory items and want a prioritised patch order |
| **Backup & recovery review** | file | You have backup config and want to know if restoration was ever proven |

🔒 = requires a recorded approved scope.

### Notes on two of them

**Dependency triage** matches **only against advisories you supply**. It does
not fetch advisory data and it does not invent version matches. Supply the
advisory list alongside the inventory and it will separate "this version appears
in an advisory" from "this code path is actually reachable".

**Secret exposure review** describes the *kind* of each secret and where it
appeared — it does not reproduce the value. That is deliberate: the report is
safe to share with a wider team.

---

## 7. What to do, and what not to do

### Do

- **Start from evidence you actually have.** The tools are explicit about what
  the material does not establish. The *Gaps* section is often the most useful
  output.
- **Record a scope before you work on a named system.** It takes ten seconds
  and it is the mechanism that keeps the boundary honest.
- **Use the local model tier for sensitive material.** Evidence about a real
  incident may contain customer data, credentials or personal information.
  The local tier keeps it on the device.
- **Read the Gaps section before you act.** It tells you what you still need to
  collect.
- **Feed the recommendation to the owner of the system.** Strong Stools produces
  review actions for a human to perform; it does not make changes for you.
- **Redact before sharing.** Results are yours to distribute, and the tools
  already strip secrets they find — but review the output before sending it.
- **Use ARTEX for active testing** rather than expecting Strong Stools to do it.

### Don't

- **Don't paste a target and expect it to be assessed.** A hostname alone is not
  material. Supply the configuration, the export, the logs, the source.
- **Don't treat a scope record as authorisation to act.** It is your statement
  about authorisation to *review*. It grants nothing on the target system and
  Meshlit enforces no permission because of it.
- **Don't expect the tools to probe, scan or connect.** They will not, and
  asking them to is asking for something that isn't in the product.
- **Don't ask for an exploit, a payload, or a credential attack.** The
  instruction explicitly forbids it, the catalogue does not contain it, and
  attempting it wastes a run.
- **Don't send sensitive material to the cloud tier without deciding to.**
  That tier sends your evidence to a third party under their policy and bills
  you. The local tier exists precisely so you don't have to.
- **Don't treat a severity ranking as authoritative.** The tools rank by the
  exposure *you described*. If your description is incomplete, so is the
  ranking.
- **Don't rely on the tools to remember what was true last week.** Load and
  inference state are session-scoped; only your scope record persists.
- **Don't run a target-reasoning tool without scope just because it seems
  harmless.** The block is deliberate.

---

## 8. The ARTEX companion (optional, separate)

ARTEX is an autonomous penetration-testing platform **that you run yourself**.
Meshlit talks to your own ARTEX server over its documented HTTP API. Meshlit
does not install ARTEX, copy its code, or replace its dashboard — ARTEX keeps
its own sandbox, approval gates and tool execution.

To connect:

1. Open **Settings → Strong Stools** → *ARTEX companion*.
2. Enter your ARTEX base address. ARTEX serves plain HTTP on loopback by
   default, so `http://127.0.0.1:8787` is correct for a local instance. A
   remote ARTEX must use HTTPS.
3. Enter the ARTEX admin password. It is used to sign in and is **not stored**.
4. Press **Sign in to ARTEX**.

Then you can list tasks, send an action to a task, or send a message to the
ARTEX agent from the Strong Stools screen. ARTEX's admin username is the literal
string `ARTEX`.

**No online account is needed.** Meshlit never creates an ARTEX account, never
asks you to register with one, and stores no ARTEX password. You run your own
ARTEX instance; Meshlit reaches it over its documented HTTP API. The sign-in
password is exchanged for a session token that is held **in memory only** — only
the base address is written to disk.

**Licence:** ARTEX is AGPL-3.0 and runs as a separate service. Meshlit
implements ARTEX's API independently and vendors none of its source, dashboard
or assets.

---

## 9. Reading ARTEX findings into a model review

A task summary only gives severity **counts**. To review the actual findings —
the ones with their evidence — you need the findings themselves. Meshlit reads
them over the same API and never re-runs the test.

### Procedure E — Review ARTEX findings with the model you choose

**On Android** — *Settings → Strong Stools → ARTEX findings*:

1. Sign in to ARTEX (above), then press **Refresh tasks**.
2. Press **Read findings**. Meshlit asks ARTEX for the individual findings of
   the selected task and shows each one with its severity, class, status,
   verification state and assets.
3. Tick the findings you want reviewed. **Select all** and **Clear selection**
   are there when the list is long.
4. Press **Review N finding(s) with the local model**. The findings and the
   evidence ARTEX captured go to the model loaded on this device.

**On desktop** — *Studio → Security & access → ARTEX findings*:

1. Enter the ARTEX base address and admin password, press **Sign in**.
2. Press **Load tasks** and pick the task.
3. Press **Read findings**, then tick the findings you want.
4. Choose a tier under **Review with**, then press **Review N finding(s)**.

The panel tells you, for the tier you picked, exactly where the findings are
going before you send them.

### What you can also do with a findings file

If you exported findings from ARTEX (or received a JSON export), you can import
the file instead of connecting to ARTEX. The importer accepts the shapes ARTEX
itself writes: a bare array of findings, a paginated envelope, or a single
finding object. Anything it cannot read is **reported as unreadable** rather
than dropped silently — a count you can see, not a silent loss.

### What to do and what not to do

| Do | Don't |
| --- | --- |
| Review findings with the local tier when the evidence is sensitive | Don't paste findings into a paid provider without deciding that first — the tier panel says where they go |
| Judge a finding by its evidence, not its severity label | Don't let a review become a request for exploit code; Meshlit asks the model not to produce any |
| Treat "unreadable: N" as a reason to fix the export | Don't assume a finding you cannot see is a finding that does not exist |
| Re-run the test in ARTEX when you want a fresh result | Don't expect Meshlit to re-test anything — it only reads what ARTEX recorded |

### The review prompt

The material handed to the model is the finding's own summary, evidence,
verification note and report. The fixed system instruction asks the model to
report what the evidence supports, what it does not establish, and what the
owner should do next — and explicitly not to produce exploit code or to claim
it tested anything. The model reviews a record; it does not become a tester.

---

## 10. If something doesn't work

| Symptom | Cause | What to do |
| --- | --- | --- |
| Run button disabled, "no model is loaded" | No local model is loaded | Models → load a local model, then come back |
| "This tool reasons about a named target…" | Scope-required tool with no scope | Record the target and your basis, then re-run |
| "The scope record could not be saved" | Storage problem | Existing records are retained; retry or check permissions |
| "The material exceeds the 131072-character limit" | Too much material | Split the material, or trim to the relevant part |
| "The file could not be read as UTF-8 text within 4 MiB" | Wrong file type or too large | Convert to UTF-8 text under 4 MiB |
| "The analysis timed out" | Model still loading, or material too large | Wait for the model to finish loading, or trim the material |
| "ARTEX is not connected" | No signed-in ARTEX session | Sign in from the Strong Stools screen |
| "ARTEX reports no findings for this task" | The task has no findings yet, or the wrong task is selected | Pick another task, or wait for ARTEX to finish |
| "N entry(s) could not be read" | The export contains entries Meshlit could not parse | Export again from ARTEX, or check the file by hand |
| "Read findings" is disabled | Not signed in to ARTEX | Sign in first; an import from a file works without a connection |
| "This local model did not return a valid tool plan" | Model not trained for tool use | Use the dedicated Strong Stools screen instead of chat |

The last one matters: **not every small local model can drive the chat tool
loop.** If your model can't produce the tool protocol, use the Strong Stools
screen directly — the analysis itself works with any model that can follow
instructions.

---

## 11. Where it lives

| Piece | Location |
| --- | --- |
| Catalogue and shared logic | `shared-workspace/src/commonMain/kotlin/com/meshlit/workspace/StrongStools.kt` |
| Android screen | `app/src/main/kotlin/com/meshlit/ui/modern/StrongStoolsScreen.kt` |
| Android scope store | `app/src/main/kotlin/com/meshlit/cyber/StrongStoolScopeStore.kt` |
| MCP tools for the local model | `app/src/main/kotlin/com/meshlit/cyber/StrongStoolsMcpTools.kt` |
| ARTEX HTTP client | `app/src/main/kotlin/com/meshlit/artex/ArtexCompanion.kt` |
| ARTEX session store | `app/src/main/kotlin/com/meshlit/artex/ArtexSessionStore.kt` |
| ARTEX findings model | `shared-workspace/src/commonMain/kotlin/com/meshlit/workspace/ArtexFindings.kt` |
| ARTEX findings parser | `shared-workspace/src/commonMain/kotlin/com/meshlit/workspace/ArtexFindingParser.kt` |
| ARTEX findings importer (Android) | `app/src/main/kotlin/com/meshlit/artex/ArtexFindingImporter.kt` |
| Desktop panel | `desktopApp/src/main/kotlin/com/meshlit/desktop/StrongStoolsPanel.kt` |
| Desktop ARTEX client | `desktopApp/src/main/kotlin/com/meshlit/desktop/ArtexDesktopClient.kt` |
| Desktop ARTEX session | `desktopApp/src/main/kotlin/com/meshlit/desktop/ArtexDesktopSession.kt` |
| Desktop ARTEX findings view | `desktopApp/src/main/kotlin/com/meshlit/desktop/ArtexFindingsPanel.kt` |
| Capability descriptions reviewed from | `https://github.com/SnailSploit/Claude-Red/tree/a8de813edc9f66f60d44cfe42d47750e89d9930b` |

---

## Summary

Strong Stools reads material you supply and reports what it supports. It never
touches a target. It needs no account and no login. You choose where the
reasoning runs, and the local tier keeps your evidence on your machine. Tools
that reason about a named system need a scope you record yourself. Anything that
would require active testing belongs in ARTEX, which you run.
