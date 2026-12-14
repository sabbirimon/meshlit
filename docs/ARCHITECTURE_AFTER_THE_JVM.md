# Meshlit after the JVM
<!-- meshlit-document-tracking:start -->
Tracking reconciled 2026-11-14: [Plan](../PLAN.md) · [Progress](../PROGRESS.md) · [Document status](DOCUMENTATION_STATUS.md).
Scope: Android/shared reference; desktop ports have separate acceptance. Phase labels in older sections retain their original scope.
<!-- meshlit-document-tracking:end -->

Date: 2026-12-11
Branch: `feature/native-rust-c-goose-2026-12-11`

This document records what replaced the JVM layer, what it cost, and how
to build and verify the result.

## Why the JVM went

The native engines were reachable only through JNI `.so` files. That put
a JVM in the middle of a stack whose own hot paths are C: the HyperL
graph contract and tensor engine, the ggwave-backed gibberlink codec and
the VT terminal parser. The JVM bought nothing for those engines and
cost three things:

- a `.so` to ship per ABI, and an `android_jni.c` adapter per engine;
- the C ABI symbols were built with `-fvisibility=hidden`, so no
  non-JVM consumer could have linked them even if one had existed;
- the Kotlin/Gradle layer was the only place the engines were called
  from, so the engines had no host of their own.

The replacement is Rust, C and Goose. The C engines stay exactly where
they were; the host around them moves to Rust.

## What is here now

| Surface | Language | Where |
|---|---|---|
| HyperL graph contract and tensor engine | C | `core-hyperl/src/main/cpp/` |
| Gibberlink audio codec | C++ over ggwave | `core-gibberlink/src/main/cpp/` |
| VT terminal parser | C++ | `core-terminal/src/main/cpp/` |
| Native host (library + CLI) | Rust | `crates/meshlit-native/` |
| Studio extension | JavaScript | `companions/studio-runtime/extension/` |
| Studio runtime | Python | `companions/studio-runtime/` |
| OpenHarmony client | ArkTS | `ohosApp/` |

The Rust crate is the host the JVM used to be. It compiles the C engines
directly in through the `cc` crate, binds the same symbols over a plain
`extern "C"` ABI, and provides a CLI that stands where the Kotlin host
stood:

```bash
cargo run --manifest-path crates/meshlit-native/Cargo.toml -- status
cargo run --manifest-path crates/meshlit-native/Cargo.toml -- hyperl graph add 0 0 relu 0 0 -- 1 2 -3
cargo run --manifest-path crates/meshlit-native/Cargo.toml -- gibberlink roundtrip "hello mesh"
cargo run --manifest-path crates/meshlit-native/Cargo.toml -- terminal parse $'\x1b[31mhi'
```

## The C ABI is now the contract

Every engine exports its symbols with an explicit visibility attribute,
because the libraries are built with `-fvisibility=hidden`:

- `HL_ABI` in `core-hyperl/src/main/cpp/include/hyperl.h`
- `MLGL_API` in `core-gibberlink/src/main/cpp/include/meshlit_gibberlink.h`
- `VT_API` in `core-terminal/src/main/cpp/include/vt_native.h`

`hl_execute_all` was added so the host gets every step's value in one
engine pass instead of re-running the graph per step.

The gibberlink codec demodulates **one frame at a time**, the way a
microphone capture loop feeds it. Decoding a whole waveform in one call
was never a valid use of the ABI and always failed the frame limit; the
round trip is now covered by a contract check in both C and Rust.

## What was removed

- 1,351 Kotlin files and the whole 52-file Gradle build, including the
  Gradle wrapper and `build-logic/`.
- `core-stable-diffusion/`, which was already orphaned.
- `core-hyperl/src/main/cpp/android_jni.c`, the JNI adapter.
- `bridge.cpp` and `vt_dispatch.cpp` were reduced to marshalling over
  the C ABI; they are no longer on any build path.
- The scripts that only drove the JVM: `prove-ssh-host.py`,
  `launch-studio-macos.py`, `launch-studio-dev.sh`,
  `audit-ui-wiring.sh`, `update-desktop-parity.py`.
- `dev-release.yml`, which built APKs that no longer exist.

The two repository-root build files — `build.gradle.kts` and
`settings.gradle.kts` — survive as **stubs**. They declare no projects
and explain in a comment why, so that a stray `gradle` invocation fails
with a clear message instead of "no settings file found", and so that
the removal is visible to anyone who expects a Gradle build to exist.

`scripts/remove-jvm.py` records the removal. It is idempotent and
supports `--dry-run`.

### What this cost

54 of the 105 tracked features in `docs/feature-map.json` had their
implementation only in Kotlin and lost it with the removal. They are
listed under `removedWithTheJvm` in that file rather than being silently
dropped, and their agent operations are listed under
`operationsRemovedWithTheJvm`.

## Building and verifying

```bash
# The C engines
for m in core-hyperl core-gibberlink core-terminal; do
  cmake -S "$m/src/main/cpp" -B "build/$m" -DCMAKE_BUILD_TYPE=Release
  cmake --build "build/$m" --parallel 2
  ctest --test-dir "build/$m" --output-on-failure
done

# The Rust host
cargo test --manifest-path crates/meshlit-native/Cargo.toml

# The provenance and contract checks
python3 scripts/check-hyperl-port.py
python3 scripts/check-hyperl-alpha6.py
python3 scripts/validate-feature-map.py
```

The C engines and the Rust host are also what CI builds
(`.github/workflows/ci.yml`).

## Where the remaining work is

- The Studio extension, the OpenHarmony client and the C engines are the
  surviving surfaces. The Studio is the product; the Rust host is its
  native floor.
- HyperL's own CLI is still Kotlin in the `HyperL-sdk` repository. It
  is being ported to Rust before the Kotlin is removed, so the CLI's
  capabilities are not lost.
- Goose is the third language in the stack. Its role is a host-side
  shared library and CLI for the native components, not a replacement
  for the Rust host.
