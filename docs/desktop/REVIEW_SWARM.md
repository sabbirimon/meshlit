# Review swarm in General Chat

Type `/swarm` followed by the material you want reviewed, or open **+ → Review swarm…**. Use up to 5,000 characters and 80 nonempty lines. Line references count the nonempty lines in the submitted text. The review uses this text independently of earlier chat messages.

Choose one model for the run. The requirements reviewer extracts a requirement, the ambiguity reviewer looks for a missing detail, and the acceptance reviewer proposes an observable check. Expand **Activity** to watch their progress or stop a worker. Use the composer’s **Stop** button to cancel the run.

The coordinator receives the findings with valid line references. In the final reply, each linked finding includes the excerpt that Studio copied from the submitted text. A link verifies the location of the excerpt. The reader can use it to judge whether the observation follows from that excerpt. Invalid references and abstentions appear as **Unlinked**. If the coordinator fails, the individual results remain in the reply.

## Choosing where to run

- **Bundled or imported GGUF** offers a sequential review or **parallel local workers**. The parallel option starts a temporary loopback server with three inference slots and needs more memory. Studio stops that server when the run ends.
- **Paired device or local asset runtime** processes the three reviews in sequence. Choose the model in the chat model picker before opening the swarm.
- **Configured model endpoint** receives up to three concurrent review requests, followed by one synthesis request. The endpoint controls actual scheduling. Sharing permission applies to remote routes.

All four roles use the route you choose. Each reviewer gets its own instructions and a fresh message history. The workers have access to the submitted text. Worker controls and progress are available during the run, and the completed reply stays in chat history.

## Design sources

| Upstream | Idea applied in Meshlit |
| --- | --- |
| [OpenAI Swarm](https://github.com/openai/swarm) | Give each role its own instructions and pass a small, explicit result to the coordinator. OpenAI describes its implementation as educational. |
| [The Swarm Corporation · AdvancedResearch](https://github.com/The-Swarm-Corporation/AdvancedResearch) | Run specialist reviews independently, then have a director synthesize the results. |
| [joelhooks/swarm-tools](https://github.com/joelhooks/swarm-tools) | Show worker-level progress and keep a failed or stopped task distinct from completed findings. |
| [Armur · Pentest-Swarm-AI](https://github.com/Armur-Ai/Pentest-Swarm-AI) | Separate the evidence check from report writing. Studio checks source references against the submitted text. |

Meshlit implements these patterns in its own extension. The review engine has separate interfaces for inference, worker events and cancellation. Additional reviewer roles or inference adapters can use those interfaces.
