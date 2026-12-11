cmake_minimum_required(VERSION 3.22.1)
project(vt_native LANGUAGES C CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

# vt_native.cpp is the portable C ABI the Rust host binds (vt_native_parse,
# vt_native_count_actions, vt_native_version). vt_parser.cpp holds the
# state machine. vt_dispatch.cpp is the legacy JNI marshalling layer and is
# only built when a JVM is actually present.
add_library(vt_native SHARED
    vt_parser.cpp
    vt_native.cpp
)

target_include_directories(vt_native PUBLIC include)

# Expose only the C ABI entry points; everything else is hidden.
target_compile_options(vt_native PRIVATE
    -fvisibility=hidden
    -fno-rtti
    -fno-exceptions
    -O3
    -DNDEBUG
)

# The Android log library only exists on Android. The parser itself has no
# platform dependency, so the host build links nothing extra.
if(ANDROID)
    find_library(log-lib log)
    target_link_libraries(vt_native ${log-lib})
endif()

# The contract test proves the ABI works with no JVM present.
enable_testing()
add_executable(vt_native_test vt_native_test.c)
target_link_libraries(vt_native_test PRIVATE vt_native)
target_include_directories(vt_native_test PRIVATE include)
add_test(NAME vt_native_contract COMMAND vt_native_test)

# Keep the JNI adapter available for the Kotlin path until it is removed.
find_package(JNI)
if(JNI_FOUND)
    target_sources(vt_native PRIVATE vt_dispatch.cpp)
    target_include_directories(vt_native PRIVATE ${JNI_INCLUDE_DIRS})
endif()
