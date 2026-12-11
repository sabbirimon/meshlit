cmake_minimum_required(VERSION 3.22.1)
project(meshlit_gibberlink LANGUAGES C CXX)

# codec.cpp is the portable C ABI the Rust host binds (mlgl_open, mlgl_close,
# mlgl_encode, mlgl_decode). bridge.cpp is the legacy JNI marshalling layer
# and is only built when a JVM is actually present.
add_library(meshlit_gibberlink SHARED codec.cpp third_party/ggwave/src/ggwave.cpp)
target_include_directories(meshlit_gibberlink
    PUBLIC include
    PRIVATE third_party/ggwave/include third_party/ggwave/src)
set_target_properties(meshlit_gibberlink PROPERTIES CXX_STANDARD 17 CXX_STANDARD_REQUIRED ON)
target_compile_options(meshlit_gibberlink PRIVATE -Wall -Wextra -fvisibility=hidden)

if(ANDROID)
    target_link_options(meshlit_gibberlink PRIVATE -Wl,-z,max-page-size=16384)
else()
    find_package(JNI)
    if(JNI_FOUND)
        # Keep the JNI adapter available for the Kotlin path until it is removed.
        target_sources(meshlit_gibberlink PRIVATE bridge.cpp)
        target_include_directories(meshlit_gibberlink PRIVATE ${JNI_INCLUDE_DIRS})
    endif()
endif()

# The contract test proves the codec works with no JVM present.
enable_testing()
add_executable(meshlit_gibberlink_test codec_test.c)
target_link_libraries(meshlit_gibberlink_test PRIVATE meshlit_gibberlink)
target_include_directories(meshlit_gibberlink_test PRIVATE include)
add_test(NAME meshlit_gibberlink_contract COMMAND meshlit_gibberlink_test)
