/*
 * Meshlit VT — stable C ABI.
 * SPDX-License-Identifier: Apache-2.0
 *
 * The parser itself lives in vt_parser.cpp behind the C++ `vt::` namespace,
 * which the C++ compiler mangles. This header is the unmangled entry point
 * that the Rust host binds, replacing the JNI-only `Java_*` exports that
 * vt_dispatch.cpp used to provide.
 *
 * The output is a packed int32_t action buffer. The layout is unchanged
 * from the Kotlin decoder's expectation:
 *
 *   word 0  : kind   (vt_native_action_kind)
 *   word 1  : aux0   (kind-specific)
 *   word 2  : aux1
 *   word 3  : aux2
 *   word 4  : n_params (number of valid ints in the params tail)
 *   ...     : the action body, then its own terminator
 *
 * The body length is not uniform. CSI, OSC and DCS push a group-count word
 * after n_params, so their body is 6 + n_params words and their terminator
 * sits at offset 6 + n_params. The PRINT marker (a CSI-kind action with
 * aux0 == 0xFF) carries no group count, so its body is 5 + n_params words
 * and its terminator sits at offset 5 + n_params. vt_native_count_actions
 * handles both shapes; a decoder walking the buffer by hand should look for
 * the terminator rather than assume a fixed stride.
 *
 * For CsiAction: aux0 = final byte, aux1 = intermediate[0]
 *   (aux2 reserved for extended modes), params = numeric CSI args.
 * For OscAction: aux0 = cmd, params = UTF-16LE code units of text.
 * For DcsAction: aux0 = final byte, aux1 = intermediate[0],
 *                params = numeric DCS args, then UTF-16 text.
 * For EscAction: aux0 = final byte, aux1 = intermediate[0].
 */

#ifndef VT_NATIVE_H
#define VT_NATIVE_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#if defined(_WIN32) || defined(__CYGWIN__)
  #if defined(VT_NATIVE_BUILDING_DLL)
    #define VT_API __declspec(dllexport)
  #else
    #define VT_API __declspec(dllimport)
  #endif
#else
  #define VT_API __attribute__((visibility("default")))
#endif

/* Action kinds. These values must match the Kotlin ActionKind values. */
typedef enum {
    VT_NATIVE_CSI = 1,
    VT_NATIVE_OSC = 2,
    VT_NATIVE_DCS = 3,
    VT_NATIVE_ESC = 4
} vt_native_action_kind;

/* The terminator word that ends the action buffer. */
#define VT_NATIVE_END_MARKER 0x7FFFFFFF

/* The version string reported by the parser. */
VT_API const char *vt_native_version(void);

/* Parse `length` bytes into the caller-owned action buffer.
 *
 * `actions` must point to at least `capacity` int32 words. The parser writes
 * whole actions and never writes past `capacity`; if an action would not fit
 * it is dropped and the parse stops early, which is reported by the return
 * value being smaller than the action count the parser produced.
 *
 * Returns the number of int32 words written, or -1 on invalid arguments.
 * The buffer is never null-terminated: read words until you meet
 * VT_NATIVE_END_MARKER.
 */
VT_API int32_t vt_native_parse(const uint8_t *bytes, int32_t length,
                                int32_t *actions, int32_t capacity);

/* Count the actions in a buffer produced by vt_native_parse.
 * Returns -1 if the buffer does not terminate with VT_NATIVE_END_MARKER. */
VT_API int32_t vt_native_count_actions(const int32_t *actions, int32_t capacity);

#ifdef __cplusplus
}
#endif

#endif /* VT_NATIVE_H */
