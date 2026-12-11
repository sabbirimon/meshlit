#!/usr/bin/env python3
"""Remove the JVM/Kotlin layer from meshlit-unified.

This deletes only the JVM language layer and the build files that exist
solely to compile it:

  * every ``*.kt`` / ``*.java`` source under a Meshlit module
  * every ``build.gradle.kts`` for a Meshlit module
  * the Gradle wrapper, the ``gradle/`` directory and ``build-logic/``
  * the ``*.pro`` ProGuard rules and the JVM-only module manifests

The two repository-root build files — ``build.gradle.kts`` and
``settings.gradle.kts`` — are kept, but rewritten as stubs that declare
no projects and explain why.

Everything else survives: the C and C++ engines under each module's
``src/main/cpp``, the Rust crate under ``crates/``, the assets, licences
and documentation, the JavaScript companions, the OpenHarmony app and the
vendored third-party reference sources.

``vendored/`` is deliberately untouched. Those Kotlin files belong to
upstream projects kept for reference, not to Meshlit's own JVM layer.

Usage:
    python3 scripts/remove-jvm.py --dry-run
    python3 scripts/remove-jvm.py --apply
"""

from __future__ import annotations

import argparse
import shutil
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent

# The Meshlit modules whose JVM layer goes away. Each entry is a directory
# at the repository root.
MODULES = [
    "app",
    "build-logic",
    "core-advanced-engines",
    "core-agent-memory",
    "core-bootstrap",
    "core-cloud-mcp",
    "core-common",
    "core-config",
    "core-discovery",
    "core-federation",
    "core-files",
    "core-firewall",
    "core-flags",
    "core-gibberlink",
    "core-gpu",
    "core-guardrails",
    "core-hyperl",
    "core-inference",
    "core-lifecycle",
    "core-mcp",
    "core-net",
    "core-observability",
    "core-orchestration",
    "core-peer-security",
    "core-probe",
    "core-registry",
    "core-role",
    "core-sandbox",
    "core-ssh",
    "core-terminal",
    "core-training",
    "core-trust",
    "core-tunnel",
    "core-users",
    "desktopApp",
    "desktop-engine",
    "desktop-device",
    "desktop-hyperl",
    "desktop-ssh",
    "feature-advanced",
    "feature-ghosty",
    "shared-workspace",
]

# Source suffixes that are the JVM language layer.
SOURCE_SUFFIXES = (".kt", ".kts", ".java")

# Repository-root build files that exist only for the JVM build. These are
# deleted outright.
ROOT_BUILD_FILES = [
    "gradle.properties",
    "gradlew",
    "gradlew.bat",
]

# The two root build files that are kept as stubs after the removal, so
# that a stray `gradle` invocation fails with a clear message instead of
# "no settings file found". They are rewritten, not deleted.
STUB_BUILD_FILES = [
    "build.gradle.kts",
    "settings.gradle.kts",
]

SETTINGS_STUB = """// This file is a stub.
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
"""

BUILD_STUB = """// This file is a stub.
//
// The JVM layer was removed on 2026-12-11; see `settings.gradle.kts`
// and `docs/ARCHITECTURE_AFTER_THE_JVM.md`. There are no subprojects to
// configure, so this build script does nothing.
"""


def tracked_files() -> list[str]:
    """Every file git knows about, as repo-relative paths."""
    out = subprocess.run(
        ["git", "ls-files", "-z"],
        cwd=REPO,
        check=True,
        capture_output=True,
    )
    return [p for p in out.stdout.decode("utf-8").split("\0") if p]


def is_jvm_module(path: str) -> bool:
    """True when the path belongs to one of the JVM modules."""
    top = path.split("/", 1)[0]
    return top in MODULES


def select_removals(files: list[str]) -> list[str]:
    """Pick the files the JVM removal takes with it."""
    doomed: list[str] = []

    for path in files:
        name = path.rsplit("/", 1)[-1]

        if path in ROOT_BUILD_FILES:
            doomed.append(path)
            continue

        # The stub build files are rewritten, not removed.
        if path in STUB_BUILD_FILES:
            continue

        if not is_jvm_module(path):
            continue

        # Vendored third-party reference sources are not Meshlit's JVM layer.
        if path.startswith("vendored/"):
            continue

        # Kotlin and Java sources.
        if path.endswith(SOURCE_SUFFIXES):
            doomed.append(path)
            continue

        # A module's Gradle build file.
        if name == "build.gradle.kts":
            doomed.append(path)
            continue

        # ProGuard rules configure the JVM shrinker and nothing else.
        if name.endswith(".pro"):
            doomed.append(path)
            continue

        # The JVM source set and its manifest. The manifest names the
        # Android application class, so it only makes sense with the JVM.
        if "/src/main/AndroidManifest.xml" in path:
            doomed.append(path)
            continue

        # The product-flavour manifests only remove services and providers
        # that the JVM modules declared.
        if "/AndroidManifest.xml" in path:
            doomed.append(path)
            continue

    return doomed


def prune_empty_dirs() -> None:
    """Remove directories left empty by the deletion."""
    for module in MODULES:
        module_dir = REPO / module
        if not module_dir.is_dir():
            continue
        for path in sorted(module_dir.rglob("*"), reverse=True):
            if path.is_dir() and not any(path.iterdir()):
                shutil.rmtree(path, ignore_errors=True)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--dry-run", action="store_true", help="list what would go")
    group.add_argument("--apply", action="store_true", help="delete it")
    args = parser.parse_args()

    files = tracked_files()
    doomed = select_removals(files)

    if args.dry_run:
        print(f"{len(doomed)} file(s) would be removed:")
        for path in doomed:
            print(f"  {path}")
        return 0

    for path in doomed:
        target = REPO / path
        if target.is_file() or target.is_symlink():
            target.unlink()

    # The Gradle wrapper and the build-logic plugin live outside the module
    # directories.
    for name in ROOT_BUILD_FILES:
        target = REPO / name
        if target.is_file() or target.is_symlink():
            target.unlink()

    # The two root build files survive as stubs.
    (REPO / "settings.gradle.kts").write_text(SETTINGS_STUB)
    (REPO / "build.gradle.kts").write_text(BUILD_STUB)

    for directory in ("gradle", "build-logic"):
        target = REPO / directory
        if target.is_dir():
            shutil.rmtree(target)

    prune_empty_dirs()

    print(f"removed {len(doomed)} JVM file(s)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
