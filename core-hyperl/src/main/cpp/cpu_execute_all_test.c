/*
 * Contract test for hl_execute_all.
 * SPDX-License-Identifier: Apache-2.0
 *
 * hl_execute computes the whole graph but publishes one value. hl_execute_all
 * publishes every step's value in a single run, which is what the Rust host
 * needs. This test proves the two agree and that the new entry point keeps
 * the same refusal rules.
 */

#include "hyperl.h"

#include <math.h>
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

static int cancelled(void *context) {
    return *(int *)context;
}

int main(void) {
    struct hl_vector inputs[2];
    struct hl_step steps[2];

    float a[3] = {1.0f, 2.0f, 3.0f};
    float b[3] = {10.0f, 20.0f, 30.0f};
    inputs[0].data = a;
    inputs[0].length = 3;
    inputs[1].data = b;
    inputs[1].length = 3;

    /* step 0: add, step 1: sum of step 0 */
    steps[0].operation = HL_ADD;
    steps[0].a = 0;
    steps[0].b = 1;
    steps[1].operation = HL_SUM;
    steps[1].a = 2; /* inputs are 0 and 1; step 0's result is index 2 */
    steps[1].b = 0;

    float out0[3] = {0};
    float out1[1] = {0};
    float *outputs[2] = {out0, out1};
    size_t capacities[2] = {3, 1};
    size_t lengths[2] = {0, 0};

    enum hl_status status = hl_execute_all(inputs, 2, steps, 2, outputs, capacities, lengths,
                                           NULL, NULL);
    check(status == HL_OK, "execute_all succeeded");
    check(lengths[0] == 3, "the first step produced three elements");
    check(lengths[1] == 1, "the second step produced one element");
    check(fabsf(out0[0] - 11.0f) < 1e-6f, "the first step added correctly");
    check(fabsf(out0[1] - 22.0f) < 1e-6f, "the first step added correctly at index 1");
    check(fabsf(out0[2] - 33.0f) < 1e-6f, "the first step added correctly at index 2");
    check(fabsf(out1[0] - 66.0f) < 1e-4f, "the sum step summed the added vector");

    /* hl_execute and hl_execute_all must agree on the same graph. */
    {
        float single[3] = {0};
        size_t single_length = 0;
        enum hl_status s = hl_execute(inputs, 2, steps, 2, 2, single, 3, &single_length,
                                      NULL, NULL);
        check(s == HL_OK, "execute succeeded");
        check(single_length == 3, "execute produced three elements");
        check(fabsf(single[0] - out0[0]) < 1e-6f, "execute and execute_all agree");
        check(fabsf(single[2] - out0[2]) < 1e-6f, "execute and execute_all agree at index 2");
    }

    /* A buffer that is too small is refused and nothing is published. */
    {
        float small[2] = {0};
        float *too_small[2] = {small, out1};
        size_t small_caps[2] = {2, 1};
        size_t small_lengths[2] = {99, 99};
        enum hl_status s = hl_execute_all(inputs, 2, steps, 2, too_small, small_caps,
                                          small_lengths, NULL, NULL);
        check(s == HL_INVALID, "an undersized buffer is refused");
        check(small_lengths[0] == 0, "no length was published on refusal");
        check(small_lengths[1] == 0, "no length was published on refusal");
    }

    /* Cancellation is honoured. */
    {
        int stop = 1;
        float bufs[2][3] = {{0}};
        float *bufs_ptr[2] = {bufs[0], bufs[1]};
        size_t caps[2] = {3, 3};
        size_t lens[2] = {0, 0};
        enum hl_status s = hl_execute_all(inputs, 2, steps, 2, bufs_ptr, caps, lens,
                                          cancelled, &stop);
        check(s == HL_CANCELLED, "cancellation stops the run");
    }

    /* Invalid arguments are refused. */
    {
        size_t lens[2] = {0, 0};
        check(hl_execute_all(NULL, 2, steps, 2, outputs, capacities, lens, NULL, NULL) == HL_INVALID,
              "null inputs are refused");
        check(hl_execute_all(inputs, 0, steps, 2, outputs, capacities, lens, NULL, NULL) == HL_INVALID,
              "zero inputs are refused");
        check(hl_execute_all(inputs, 2, steps, 0, outputs, capacities, lens, NULL, NULL) == HL_INVALID,
              "zero steps are refused");
        check(hl_execute_all(inputs, 2, steps, 2, outputs, capacities, NULL, NULL, NULL) == HL_INVALID,
              "a null length array is refused");
    }

    if (failures == 0) {
        printf("\nall hl_execute_all contract checks passed\n");
        return 0;
    }
    printf("\n%d hl_execute_all contract check(s) failed\n", failures);
    return 1;
}
