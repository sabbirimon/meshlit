# MeshLit wireless pairing on the AQUOS R7 and Intel Mac
<!-- meshlit-document-tracking:start -->
Tracking reconciled 2026-11-14: [Plan](../PLAN.md) · [Progress](../PROGRESS.md) · [Document status](DOCUMENTATION_STATUS.md).
Scope: Android/shared reference; desktop ports have separate acceptance. Phase labels in older sections retain their original scope.
<!-- meshlit-document-tracking:end -->

16 December 2026 · Native preview after desktop-2026.12.16.1 · Android 14 A202SH and Intel macOS 15.8.3. The released desktop ZIPs predate this check.

## Pair devices

Open **Settings → Pair devices** in the new standalone app. Choose the same route on both devices. **Same Wi-Fi** connects directly to the host's private IPv4 address and port, for example `192.168.1.10:45080`. **WAN gateway** uses outbound secure WebSockets to `imon.com.bd/api/meshlit/link/v1`. It does not require opening an inbound internet port. Both modes are opt-in.

1. On the first device choose Host → Create invite. Share the two lines privately as one 32-character lowercase string. Keep Settings open.
2. Within 75 seconds, choose Join on the second device, enter the invitation and press Join and test. For Wi-Fi use the host address on both sides.
3. Wait for 5/5 on both devices. The host displays the median round trip. A failed connection needs a new invitation. If direct mode fails, check device isolation and local firewall permissions. The app never changes firewall rules or silently uses the relay.

The host generates the invitation locally. The gateway receives a separately derived room identifier, endpoint network metadata and ciphertext. The invitation authenticates a Noise NNpsk0 handshake. This proves possession, not a person's identity. Share it only with the intended peer. The relay admits two native clients, limits upgrades by IP and rejects frames at the 90-second deadline and schedules room closure. Each direction is limited to eight binary frames up to 512 bytes each. The Worker has no message database. Ordinary infrastructure logs can still contain connection metadata.

Pairing here means a short connection test with five randomly generated vectors. It grants no account access, shell, file transfer, trusted device entry or ongoing control. Public gateway deployment [cc62a8d](https://github.com/sabbirimon/sabbirimon/commit/cc62a8d) passed 1,210 Node tests including invalid upgrades and payload bounds. The Worker uses [Durable Object WebSockets](https://developers.cloudflare.com/durable-objects/best-practices/websockets/) and a [rate limit binding](https://developers.cloudflare.com/workers/runtime-apis/bindings/rate-limit/).

## Measured results

| Mac host → phone worker | Verified | Median round trip | Range |
|---|---:|---:|---:|
| Private IPv4 over Wi-Fi | 5/5 | 182.692 ms | 56.587–454.642 ms |
| imon.com.bd gateway | 5/5 | 379.813 ms | 269.939–581.363 ms |
| Gateway joined from the installed Android Settings UI | 5/5 | 345.324 ms | 321.614–400.310 ms |

[Raw CLI measurements and executable hashes](desktop/evidence/r7-wireless-20261216.json) · [R7 UI run in microseconds](desktop/evidence/r7-gateway-ui-20261216.json) · [Separate GPU and USB projection checks](https://github.com/sabbirimon/HyperL/blob/a79acab/docs/R7_MAC_QUALIFICATION.md)

The Mac sent 64 random bytes per request. The phone converted them to F32 and computed a precise sum with MeshLit's embedded HyperL API. The Mac checked each reply against an independent integer sum. The timer excludes pairing, USB setup and UI entry. USB ADB provisioned the native test program and invitation, with no port tunnel. Wrong invitations failed on both peers in the direct test. Temporary files were removed. Earlier ICMP probes had losses and much higher latency. Five short samples are insufficient for a service guarantee.

Both devices used the same Wi-Fi, including the round trips to the real public gateway. Separate carriers, mobile handoff, sustained throughput, NAT traversal, reconnection and persistent identity remain unqualified. The standalone pairing UI is distinct from the earlier Android WebRTC, Studio and layer-worker systems. Android Wireless Debugging is not required for app-to-app use.

## Live gateway limits

A separate Mac-only check against the public endpoint returned HTTP 409 for a join without a host and a third peer. Leaving one side propagated the disconnect. The idle socket closed after 94.12 seconds including alarm scheduling and network time. Clients should use the stated deadline, not depend on socket closure. The installed R7 APK SHA-256 matched the packaged file. Android Wireless Debugging appeared intermittently and was not used to carry the compute requests.

## Chat and decision engine

The R7 app's Qwen model answered an arithmetic question from the chat screen. Android reported 203 ms for the final cold activity launch, excluding model preparation. The composer now stays above the keyboard. The Intel Mac archive passed extraction, ad hoc signature verification and a real offline reply.

The integrated Mac test loaded Qwen 2.5 0.5B and 1.5B, routed a programming question and follow-up, simulated idle time, verified background unload and reload and switched models. A low-memory rejection during retesting exposed an overly conservative compressed-page estimate. On macOS the loader now checks pressure and accounts for used memory once under normal pressure. It retains the 1.5 GiB reserve and 512 MiB per-load allowance. Worker count remains limited to four and scales down with CPU and RAM. All 13 library tests including real-model integration passed after the fix. The prior two-server stress run sampled peak RSS after replies of 580.0 and 946.6 MiB for the 0.5B and 0.6B models respectively, ten nonempty replies each. Those samples are neither OS peak allocations nor the memory footprint of the 1.5B routing test.

[llama-swap](https://github.com/mostlygeek/llama-swap) informed the model life cycle and [vLLM Semantic Router](https://github.com/vllm-project/semantic-router) informed the separation of intent from selection. Selected only bypasses classification. Auto handles obvious roles and short follow-ups locally. For ambiguous general requests, opt in to a bounded local classifier using a resident General model. No tool or permission decisions come from this classifier. Idle unload applies only to background models. File size and modification time are rechecked on wake, not a cryptographic attestation.

## Reproduce and extend

Build with current stable Rust (tested 1.100), Android NDK 28.2.13676358, cargo-ndk and the bundled arm64 C++ runtime staged as in the Android packaging guide. Use a connected test phone and substitute the selected USB transport. Omit `--gateway` to keep the exchange on Wi-Fi.

```sh
cargo test --locked --manifest-path crates/meshlit-native/Cargo.toml
cargo test --locked --manifest-path crates/meshlit-desktop/Cargo.toml
cargo build --locked --release --manifest-path crates/meshlit-native/Cargo.toml --bin meshlit-native
(cd crates/meshlit-native && cargo ndk -t arm64-v8a -P 28 build --locked --release --bin meshlit-native)
python3 scripts/qualify-mac-android-link.py --transport 4 --model A202SH --wifi "$(ipconfig getifaddr en0)" --gateway
```

Qualification builds use Android development signing and Mac ad hoc signing. SHA-256 values follow.

```
0480c5cccc9f4cf55149eb30061039ed1978515c42a93b1415903efc3db6270d  MeshLit-Desktop-macOS-Intel.zip
8dc7b1696befe5f1c134f3e389d0b9d1749e7fcf864dc3e8a3d6e80ccff48843  MeshLit-Pair-arm64.apk
```
