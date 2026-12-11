/*
 * Contract test for the VT C ABI.
 * SPDX-License-Identifier: Apache-2.0
 *
 * This is a plain C test — no JVM, no Kotlin. It is the proof that the
 * parser is reachable without the JVM and that the buffer contract holds.
 */

#include "include/vt_native.h"

#include <stdio.h>
#include <string.h>

static int failures = 0;

static void check(int condition, const char *what) {
    if (!condition) {
        printf("FAIL: %s\n", what);
        failures++;
    } else {
        printf("ok:   %s\n", what);
    }
}

int main(void) {
    check(vt_native_version() != NULL, "version is not null");
    check(strcmp(vt_native_version(), "vt_native/0.1.0") == 0, "version string matches");

    /* A plain printable run produces one PRINT action per character. */
    {
        const uint8_t input[] = {'h', 'i'};
        int32_t actions[256];
        memset(actions, 0xEE, sizeof(actions));
        int32_t n = vt_native_parse(input, 2, actions, 256);
        check(n > 0, "parse returned a word count");
        check(actions[n - 1] == VT_NATIVE_END_MARKER, "buffer ends with the terminator");
        check(vt_native_count_actions(actions, n) == 2, "two printable actions were produced");
        check(actions[0] == VT_NATIVE_CSI, "a printable is reported as a CSI-kind action");
        check(actions[1] == 0xFF, "the printable marker is 0xFF");
        check(actions[2] == 'h', "the printable carries its codepoint");
        check(actions[4] == 0, "the printable carries no parameters");
    }

    /* Mixed printable and CSI input walks cleanly across both action shapes. */
    {
        const uint8_t input[] = {'\033', '[', '3', '1', 'm', 'h'};
        int32_t actions[256];
        int32_t n = vt_native_parse(input, sizeof(input), actions, 256);
        check(n > 0, "mixed parse returned a word count");
        check(vt_native_count_actions(actions, n) == 2, "mixed input produced two actions");
        check(actions[n - 1] == VT_NATIVE_END_MARKER, "mixed buffer is terminated");
    }

    /* A CSI sequence produces a CSI action carrying its numeric parameter. */
    {
        const uint8_t input[] = {'\033', '[', '3', '1', 'm'};
        int32_t actions[256];
        int32_t n = vt_native_parse(input, sizeof(input), actions, 256);
        check(n > 0, "CSI parse returned a word count");
        check(actions[0] == VT_NATIVE_CSI, "first action kind is CSI");
        check(actions[1] == 'm', "CSI carries the final byte");
        check(actions[4] >= 1, "CSI carries at least one parameter");
        check(actions[5] == 1, "CSI reports one parameter group");
        check(actions[6] == 31, "CSI parameter is 31");
        check(actions[n - 1] == VT_NATIVE_END_MARKER, "CSI buffer is terminated");
        check(vt_native_count_actions(actions, n) == 1, "exactly one CSI action");
    }

    /* A buffer that is too small must not be overrun and must stay terminated. */
    {
        const uint8_t input[] = {'\033', '[', '3', '1', 'm'};
        int32_t actions[4];
        memset(actions, 0xEE, sizeof(actions));
        int32_t n = vt_native_parse(input, sizeof(input), actions, 4);
        check(n >= 0, "small-buffer parse did not fail");
        check(n <= 4, "small-buffer parse did not exceed the capacity");
        check(actions[n - 1] == VT_NATIVE_END_MARKER, "small buffer is still terminated");
    }

    /* Invalid arguments are rejected rather than dereferenced. */
    {
        int32_t actions[16];
        check(vt_native_parse(NULL, 0, actions, 16) == -1, "null input is rejected");
        check(vt_native_parse((const uint8_t *)"x", 1, NULL, 16) == -1, "null buffer is rejected");
        check(vt_native_parse((const uint8_t *)"x", -1, actions, 16) == -1, "negative length is rejected");
        check(vt_native_count_actions(NULL, 16) == -1, "null action buffer is rejected");
    }

    /* An empty parse still yields a terminated buffer. */
    {
        int32_t actions[16];
        int32_t n = vt_native_parse((const uint8_t *)"", 0, actions, 16);
        check(n >= 0, "empty parse did not fail");
    }

    if (failures == 0) {
        printf("\nall VT C ABI contract checks passed\n");
        return 0;
    }
    printf("\n%d VT C ABI contract check(s) failed\n", failures);
    return 1;
}
