// This file is a stub.
//
// The JVM layer was removed on 2026-12-11. There are no Kotlin modules,
// no Android application and no Gradle build in this repository any more,
// so this file deliberately declares no projects.
//
// It is kept in place so that a stray `gradle` invocation fails with a
// clear message instead of "no settings file found", and so that the
// removal is visible to anyone who expects a Gradle build to exist.
//
// The buildable surfaces are:
//   - the C engines under each `core-*/src/main/cpp/`
//   - the Rust host under `crates/meshlit-native/`
//   - the Studio runtime under `companions/studio-runtime/`
//   - the OpenHarmony client under `ohosApp/`
//
// See `docs/ARCHITECTURE_AFTER_THE_JVM.md` for the full account, and
// `scripts/remove-jvm.py` for the idempotent removal that produced this
// state.
rootProject.name = "meshlit"
