/* SPDX-License-Identifier: Apache-2.0 */
#ifdef _MSC_VER
#include <intrin.h>
static int query(unsigned leaf, unsigned sub, unsigned *a, unsigned *b, unsigned *c, unsigned *d) {
    int data[4]; __cpuid(data, 0);
    if ((unsigned)data[0] < leaf) return 0;
    __cpuidex(data, (int)leaf, (int)sub);
    *a = (unsigned)data[0]; *b = (unsigned)data[1]; *c = (unsigned)data[2]; *d = (unsigned)data[3];
    return 1;
}
#define __get_cpuid(leaf,a,b,c,d) query(leaf,0,a,b,c,d)
#define __get_cpuid_count(leaf,sub,a,b,c,d) query(leaf,sub,a,b,c,d)
#else
#include <cpuid.h>
#endif
#include <stdint.h>
#include <stdio.h>

int main(void) {
    unsigned a, b, c, d;
    if (!__get_cpuid(1, &a, &b, &c, &d) || !(c & (1u << 20))) {
        puts("unsupported");
        return 1;
    }
    const unsigned needed = (1u << 12) | (1u << 26) | (1u << 27) | (1u << 28) | (1u << 29);
    if ((c & needed) == needed) {
        /* XGETBV is safe only after CPU/OS XSAVE support is confirmed. */
#ifdef _MSC_VER
        const uint64_t state = _xgetbv(0);
#else
        unsigned low, high;
        __asm__ volatile ("xgetbv" : "=a"(low), "=d"(high) : "c"(0));
        const uint64_t state = ((uint64_t)high << 32) | low;
#endif
        if ((state & 6u) == 6u && __get_cpuid_count(7, 0, &a, &b, &c, &d) && (b & (1u << 5))) {
            puts("avx2-fma-f16c");
            return 0;
        }
    }
    puts("baseline");
    return 0;
}
