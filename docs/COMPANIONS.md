# MeshLit Companions for Android and Intel Mac
<!-- meshlit-document-tracking:start -->
Tracking reconciled 2026-11-14: [Plan](../PLAN.md) · [Progress](../PROGRESS.md) · [Document status](DOCUMENTATION_STATUS.md).
Scope: Android/shared reference; desktop ports have separate acceptance. Phase labels in older sections retain their original scope.
<!-- meshlit-document-tracking:end -->

MeshLit Companions is a native chat workspace with twelve illustrated companions. The release includes a local Qwen2.5 0.5B Instruct model and llama.cpp server. Android targets ARM64 and x86_64, API 28 or newer, with OpenGL ES 3. The Mac archive targets Intel and carries an ad hoc signature. The Android APK uses a development signature. [Download the dated preview](https://github.com/sabbirimon/meshlit/releases/tag/companions-2026.12.14).

## Start a conversation

Open **Companions**, select a character, then return to **Chat**. The first model question starts bundled Qwen by default. The first Android launch copies and verifies the packaged model into private app storage. Allow roughly 500 MB of extra storage for that copy. To use an existing llama.cpp server on the same device, turn off automatic model startup and save its loopback port under **Settings**.

| Companion | Personality |
| --- | --- |
| Pip the fox | Curious trail scout who offers alternatives |
| Moss the frog | Patient gardener who breaks tasks into steps |
| Quill the raven | Archivist who distinguishes evidence from guesses |
| Cleo the cat | Concise editor with dry humor |
| Skip the otter | Hands-on collaborator who suggests experiments |
| Relay the robot | Systems engineer who looks for a testable diagnosis |
| Wisp the ghost | Quiet listener who suggests low-pressure next steps |
| Ember the daemon | Playful challenger who questions assumptions |
| Sable | Confident stylist with a warm, flirtatious voice |
| Rook | Disciplined martial arts coach who turns challenges into drills |
| Marina | Sociable beach athlete who celebrates progress |
| Nila | Observant Bangladeshi photographer who can be prompted in Bangla |

Choose one of six backgrounds in the companion room. The workshop, garden, observatory, Dhaka rooftop, jazz lounge and beach cabana are bundled artwork. Touch the scene to walk, or use **Feed**, **Play**, **Rest** and **Wake**. Portraits move and rotate in response to care actions and model activity. **Settings → Animate companions** turns off motion.

## Run a routine

Type `switch to robot and play with my pet`. The composer recognizes each step before applying the sequence. A disabled category blocks the entire routine. **Allow once** approves the current request. **Always allow** saves approval for its categories. Owner controls cover companion care and app appearance. Chat replies cannot change these grants. General model conversation remains available on the same screen.

## Romantic scenes

Adults can enable mature conversation under **Settings → Conversation tone**. Pick Sable, Rook, Marina or Nila and open **Romantic scene**. Choose **First date**, **Girlfriend**, **Boyfriend** or **Custom roleplay**, select a date setting and optionally enter a premise. The backdrop and local model prompt change together. The bundled graphics are illustrations. Model support and response quality vary.

**End scene** clears the current conversation and premise. The app stores character nicknames, care counters, room preferences and the opt-in in local preferences. It holds the transcript and scene premise in memory for the current session.

## Current scope

This preview restores a native companion workspace alongside earlier Studio editions. Browser agents, the legacy operation catalog and distributed model execution have separate implementation and qualification ledgers. The Mac package and Android app share the Rust UI. The optional Python crawler remains a separately configured host service.

## Desktop Studio, sound and wardrobe

Install the Intel Mac Studio VSIX from the companion release in the desktop editor. Type `/companions` in General Chat or choose **Explorer → MeshLit Companions → Open companion room**. The panel uses the native Rust companion engine. The standard Studio installation supplies the local 1.5B model and the native desktop app supplies the 0.5B fallback. The desktop app and Studio read the same Mac companion preferences.

In **Appearance and sound**, turn companion cues on or off. Spoken replies have an independent switch, four voice styles, sample playback, replay and stop. Choose Warm, Playful, Wise or Robot. Type `sound off`, `voice on`, or `voice wise` in the composer. Cues and spoken replies start muted. Android uses an installed offline system voice with different pitch and speed for each style. macOS uses named system voices.

Open **Wardrobe** with Sable, Rook, Marina or Nila. Try `wear jacket and add tattoo`, `remove necklace` or `restore portrait`. Each human has a separate illustrated dress form, top, bottom, jacket, necklace and tattoo. The adult switch controls base-clothing removal and adult scenes. Turning it off ends the scene and restores the clothed view. Clothing, accessories and voice controls are available independently of the language model.

Studio Settings and Permissions group related controls and include a search field. Type `/settings` or `/permissions` in General Chat. In the companion room, `/web` searches English Wikipedia, `/devices` opens pairing, `/control` opens local app control and `/agent` delegates a named request to an approved provider. Choose **Ask**, **Remember approval**, or **Off** for each group. Studio's Internet permission still applies. Device pairing, operating-system consent and named-model approval are managed by their existing tools.
