cmake_minimum_required(VERSION 3.22.1)
project(meshlit_hyperl LANGUAGES C)

# The JVM is gone. This library is now a plain C ABI with no JNI adapter:
#   cpu.c      - the hyperl/1 graph contract (hl_execute, hl_version, hl_sum_precise)
#   engine.c   - the tensor engine (hl_context_*, hl_tensor_*, hl_kernel_*)
#   kernels.c  - the compute kernels behind the engine
#
# The Rust host binds these symbols directly; see ../../../../crates/hyperl.
add_library(meshlit_hyperl SHARED cpu.c engine.c kernels.c)
target_include_directories(meshlit_hyperl PUBLIC include .)
set_target_properties(meshlit_hyperl PROPERTIES C_STANDARD 11 C_STANDARD_REQUIRED ON)
target_compile_options(meshlit_hyperl PRIVATE -Wall -Wextra -O3 -fvisibility=hidden)
target_link_options(meshlit_hyperl PRIVATE -Wl,-z,max-page-size=16384)

# The JNI adapter used to live here as android_jni.c and was linked into this
# library. It is deliberately not rebuilt: the Kotlin that called it is gone.
