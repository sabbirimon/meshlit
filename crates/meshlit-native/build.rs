// SPDX-License-Identifier: Apache-2.0
// Build script for the Meshlit native host.
//
// The C engines are compiled straight into the crate, exactly as
// HyperL-plan/crates/hyperl does. There is no JNI, no .so to ship and no
// JVM to find: the Rust code calls the C ABI symbols directly.

use std::path::PathBuf;

fn main() {
    let repo_root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..");

    // --- HyperL: the hyperl/1 graph contract and the tensor engine. ---
    let hyperl_cpp = repo_root.join("core-hyperl/src/main/cpp");
    let mut hyperl = cc::Build::new();
    hyperl
        .file(hyperl_cpp.join("cpu.c"))
        .file(hyperl_cpp.join("engine.c"))
        .file(hyperl_cpp.join("kernels.c"))
        .include(&hyperl_cpp)
        .include(hyperl_cpp.join("include"))
        .define("HYPERL_BUILDING_DLL", None)
        .flag_if_supported("-O3")
        .flag_if_supported("-Wall")
        .flag_if_supported("-Wextra");
    hyperl.compile("meshlit_hyperl_c");

    // --- VT: the terminal byte-pump state machine. ---
    let vt_cpp = repo_root.join("core-terminal/src/main/cpp");
    let mut vt = cc::Build::new();
    vt.file(vt_cpp.join("vt_parser.cpp"))
        .file(vt_cpp.join("vt_native.cpp"))
        .include(&vt_cpp)
        .include(vt_cpp.join("include"))
        .flag_if_supported("-O3")
        .flag_if_supported("-Wall")
        .flag_if_supported("-Wextra")
        .flag_if_supported("-fno-exceptions")
        .flag_if_supported("-fno-rtti");
    vt.cpp(true);
    vt.compile("meshlit_vt_c");

    // --- Gibberlink: the ggwave-backed audio codec. ---
    // codec.cpp carries the C ABI; the ggwave sources are the upstream
    // codec implementation and are vendored under third_party.
    let gl_cpp = repo_root.join("core-gibberlink/src/main/cpp");
    let mut gibberlink = cc::Build::new();
    gibberlink
        .file(gl_cpp.join("codec.cpp"))
        .file(gl_cpp.join("third_party/ggwave/src/ggwave.cpp"))
        .include(gl_cpp.join("include"))
        .include(gl_cpp.join("third_party/ggwave/include"))
        .include(gl_cpp.join("third_party/ggwave/src"))
        .flag_if_supported("-O3")
        .flag_if_supported("-Wall")
        .flag_if_supported("-Wextra")
        .flag_if_supported("-fno-exceptions")
        .flag_if_supported("-fno-rtti");
    gibberlink.cpp(true);
    gibberlink.compile("meshlit_gibberlink_c");

    for file in [
        "core-hyperl/src/main/cpp/cpu.c",
        "core-hyperl/src/main/cpp/engine.c",
        "core-hyperl/src/main/cpp/kernels.c",
        "core-hyperl/src/main/cpp/include/hyperl.h",
        "core-hyperl/src/main/cpp/include/hyperl_contract.h",
        "core-hyperl/src/main/cpp/include/hyperl_engine.h",
        "core-terminal/src/main/cpp/vt_parser.cpp",
        "core-terminal/src/main/cpp/vt_native.cpp",
        "core-terminal/src/main/cpp/include/vt_native.h",
        "core-gibberlink/src/main/cpp/codec.cpp",
        "core-gibberlink/src/main/cpp/third_party/ggwave/src/ggwave.cpp",
        "core-gibberlink/src/main/cpp/include/meshlit_gibberlink.h",
    ] {
        println!("cargo:rerun-if-changed={}", repo_root.join(file).display());
    }
}
