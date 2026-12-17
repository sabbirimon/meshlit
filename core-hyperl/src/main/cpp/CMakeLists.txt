cmake_minimum_required(VERSION 3.22.1)
project(meshlit_hyperl LANGUAGES C)

# The JVM is gone. This library is now a plain C ABI with no JNI adapter:
#   cpu.c      - the hyperl/1 graph contract (hl_execute, hl_execute_all,
#                hl_version, hl_sum_precise)
#   engine.c   - the tensor engine (hl_context_*, hl_tensor_*, hl_kernel_*)
#   kernels.c  - the compute kernels behind the engine
#
# The Rust host binds these symbols directly; see ../../../crates/meshlit-native.
add_library(meshlit_hyperl SHARED cpu.c engine.c kernels.c)
target_include_directories(meshlit_hyperl PUBLIC include .)
# The ABI symbols are marked with HL_ABI, which exports them on Windows and
# keeps them visible on ELF/Mach-O despite -fvisibility=hidden.
target_compile_definitions(meshlit_hyperl PRIVATE HYPERL_BUILDING_DLL)
set_target_properties(meshlit_hyperl PROPERTIES C_STANDARD 11 C_STANDARD_REQUIRED ON)
target_compile_options(meshlit_hyperl PRIVATE -Wall -Wextra -O3 -fvisibility=hidden)
# Android and Linux loaders need the 16 KiB page alignment; the Apple linker
# rejects -z outright, so the flag is scoped to the platforms that accept it.
if(ANDROID OR CMAKE_SYSTEM_NAME STREQUAL "Linux")
    target_link_options(meshlit_hyperl PRIVATE -Wl,-z,max-page-size=16384)
endif()

# The JNI adapter used to live here as android_jni.c and was linked into this
# library. It is deliberately not rebuilt: the Kotlin that called it is gone.

# The contract tests prove the ABI works with no JVM present.
enable_testing()

add_executable(hyperl_cpu_test cpu_test.c)
target_link_libraries(hyperl_cpu_test PRIVATE meshlit_hyperl)
set_target_properties(hyperl_cpu_test PROPERTIES C_STANDARD 11 UNDEBUG ON)
add_test(NAME hyperl_cpu_contract COMMAND hyperl_cpu_test)

add_executable(hyperl_cpu_stress cpu_contract_stress.c)
target_link_libraries(hyperl_cpu_stress PRIVATE meshlit_hyperl)
set_target_properties(hyperl_cpu_stress PROPERTIES C_STANDARD 11 UNDEBUG ON)
add_test(NAME hyperl_cpu_contract_stress COMMAND hyperl_cpu_stress)

add_executable(hyperl_execute_all_test cpu_execute_all_test.c)
target_link_libraries(hyperl_execute_all_test PRIVATE meshlit_hyperl)
set_target_properties(hyperl_execute_all_test PROPERTIES C_STANDARD 11 UNDEBUG ON)
add_test(NAME hyperl_execute_all_contract COMMAND hyperl_execute_all_test)

if(UNIX)
    target_link_libraries(meshlit_hyperl PRIVATE m)
endif()
add_executable(hyperl_engine_test engine_test.c)
target_link_libraries(hyperl_engine_test PRIVATE meshlit_hyperl)
if(UNIX)
    target_link_libraries(hyperl_engine_test PRIVATE m)
endif()
add_test(NAME hyperl_tensor_contract COMMAND hyperl_engine_test)
