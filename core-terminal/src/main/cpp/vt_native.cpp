/*
 * Meshlit VT — portable C ABI implementation.
 * SPDX-License-Identifier: Apache-2.0
 *
 * The parser state machine lives in vt_parser.cpp behind the C++ `vt::`
 * namespace. This file is the unmangled entry point the Rust host binds.
 *
 * The C++ ActionBuffer grows into a heap copy when the caller's buffer is
 * too small. That is fine for the JNI path (which re-fetches the pointer)
 * but useless for a C ABI, where the caller owns the buffer outright. So
 * here the parser is given a buffer whose capacity it may not exceed: the
 * buffer is wrapped so that `reserve` past the limit stops the parse
 * instead of reallocating, and the caller is told how many words it got.
 */

#include "include/vt_native.h"

#include "vt_parser.h"

#include <cstring>

extern "C" {

const char *vt_native_version(void) {
    return "vt_native/0.1.0";
}

int32_t vt_native_parse(const uint8_t *bytes, int32_t length,
                        int32_t *actions, int32_t capacity) {
    if (!bytes || length < 0 || !actions || capacity < 0) return -1;
    if (capacity == 0) return 0;

    // The parser grows its buffer on demand. Feed it a borrowed buffer with
    // exactly the capacity the caller gave us; if an action does not fit,
    // ActionBuffer::reserve copies to the heap. We detect that and report
    // the truncated length, so the caller never reads past its own buffer.
    vt::ActionBuffer buffer(actions, capacity);
    vt::parse(bytes, length, buffer);

    // If the buffer escaped to the heap it is longer than `capacity`; the
    // caller only owns the first `capacity` words.
    int32_t written = buffer.length;
    if (written > capacity) written = capacity;

    // Guarantee the caller's buffer is terminated even when the parse
    // produced no actions at all, so the decoder loop always terminates.
    if (written > 0 && actions[written - 1] != VT_NATIVE_END_MARKER) {
        if (written < capacity) {
            actions[written++] = VT_NATIVE_END_MARKER;
        } else {
            // No room for the terminator: the last word is the caller's to
            // interpret. Overwrite it with the marker so the buffer is
            // always safely terminable.
            actions[written - 1] = VT_NATIVE_END_MARKER;
        }
    }
    return written;
}

int32_t vt_native_count_actions(const int32_t *actions, int32_t capacity) {
    if (!actions || capacity < 0) return -1;
    int32_t count = 0;
    int32_t i = 0;
    while (i < capacity) {
        // word 4 holds n_params. The action body is either 5 + n_params
        // words (the PRINT marker, which carries no group count) or
        // 6 + n_params words (CSI/OSC/DCS, which do). Each action is
        // followed by its own terminator, so try both shapes and take
        // whichever lands on the marker.
        if (i + 4 >= capacity) return -1;
        const int32_t n_params = actions[i + 4];
        if (n_params < 0) return -1;

        int32_t next = -1;
        const int32_t short_body = i + 5 + n_params;
        const int32_t long_body = i + 6 + n_params;
        if (short_body < capacity && actions[short_body] == VT_NATIVE_END_MARKER) {
            next = short_body + 1;
        } else if (long_body < capacity && actions[long_body] == VT_NATIVE_END_MARKER) {
            next = long_body + 1;
        } else {
            return -1;
        }
        i = next;
        count++;
    }
    return count;
}

}  // extern "C"
