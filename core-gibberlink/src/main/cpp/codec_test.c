/*
 * Contract test for the Gibberlink C ABI.
 * SPDX-License-Identifier: Apache-2.0
 *
 * This is a plain C test — no JVM, no Kotlin. It is the proof that the
 * codec is reachable without the JVM and that the handle and payload
 * contracts hold.
 */

#include "meshlit_gibberlink.h"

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
    check(mlgl_status_message(MLGL_OK) != NULL, "status message is never null");
    check(strcmp(mlgl_status_message(MLGL_ERR_INVALID_HANDLE), "") != 0,
          "an error status has a message");
    check(strlen(mlgl_status_message(MLGL_OK)) > 0, "the ok status has a message");

    /* Opening a codec yields a usable handle. */
    mlgl_status_t status = MLGL_OK;
    int handle = mlgl_open(&status);
    check(handle >= 0, "open returned a handle");
    check(status == MLGL_OK, "open reported success");

    /* Encoding a printable payload produces PCM samples. */
    {
        const uint8_t payload[] = {'h', 'e', 'l', 'l', 'o'};
        int16_t pcm[48000 * 25];
        size_t sample_count = 0;
        mlgl_status_t s = mlgl_encode(handle, payload, sizeof(payload),
                                      pcm, sizeof(pcm) / sizeof(pcm[0]), &sample_count);
        check(s == MLGL_OK, "encode succeeded");
        check(sample_count > 0, "encode produced samples");
    }

    /* A payload survives a round trip when the waveform is walked one frame
     * at a time, which is how a microphone capture loop feeds the codec. The
     * whole waveform is far longer than a single frame, so decoding it in one
     * call is not a valid use of the ABI. */
    {
        const uint8_t payload[] = {'h', 'e', 'l', 'l', 'o'};
        int16_t pcm[48000 * 25];
        size_t sample_count = 0;
        mlgl_status_t s = mlgl_encode(handle, payload, sizeof(payload),
                                      pcm, sizeof(pcm) / sizeof(pcm[0]), &sample_count);
        check(s == MLGL_OK, "the round trip encoded");

        uint8_t decoded[MLGL_MAX_PAYLOAD];
        size_t length = 0;
        int recovered = 0;
        for (size_t offset = 0; offset + 1024 <= sample_count; offset += 1024) {
            length = 0;
            mlgl_status_t d = mlgl_decode(handle, pcm + offset, 1024,
                                          decoded, sizeof(decoded), &length);
            if (d == MLGL_OK) { recovered = 1; break; }
            check(d == MLGL_ERR_NO_PAYLOAD, "a frame without a payload is silence");
        }
        check(recovered, "the round trip found the payload");
        check(length == sizeof(payload), "the round trip recovered the whole payload");
        check(memcmp(decoded, payload, sizeof(payload)) == 0,
              "the round trip recovered the exact bytes");
    }

    /* A non-printable payload is rejected rather than encoded. */
    {
        const uint8_t payload[] = {'h', 0x01, 'i'};
        int16_t pcm[48000 * 25];
        size_t sample_count = 0;
        mlgl_status_t s = mlgl_encode(handle, payload, sizeof(payload),
                                      pcm, sizeof(pcm) / sizeof(pcm[0]), &sample_count);
        check(s == MLGL_ERR_INVALID_PACKET, "a control character is rejected");
    }

    /* An over-long payload is rejected. */
    {
        uint8_t payload[MLGL_MAX_PAYLOAD + 1];
        memset(payload, 'a', sizeof(payload));
        int16_t pcm[48000 * 25];
        size_t sample_count = 0;
        mlgl_status_t s = mlgl_encode(handle, payload, sizeof(payload),
                                      pcm, sizeof(pcm) / sizeof(pcm[0]), &sample_count);
        check(s == MLGL_ERR_INVALID_PACKET, "an over-long payload is rejected");
    }

    /* An invalid handle is rejected, not trusted. */
    {
        const uint8_t payload[] = {'h', 'i'};
        int16_t pcm[1024];
        size_t sample_count = 0;
        mlgl_status_t s = mlgl_encode(4242, payload, sizeof(payload),
                                      pcm, sizeof(pcm) / sizeof(pcm[0]), &sample_count);
        check(s != MLGL_OK, "an unknown handle is rejected");
    }

    /* Decoding silence yields no payload, which is not a codec failure. */
    {
        int16_t pcm[512];
        memset(pcm, 0, sizeof(pcm));
        uint8_t payload[MLGL_MAX_PAYLOAD];
        size_t length = 0;
        mlgl_status_t s = mlgl_decode(handle, pcm, 512, payload, sizeof(payload), &length);
        check(s == MLGL_ERR_NO_PAYLOAD, "silence decodes to no payload");
    }

    /* Closing twice is a no-op, not a crash. */
    mlgl_close(handle);
    mlgl_close(handle);
    check(1, "closing twice did not crash");

    /* Capacity is enforced: the fourth codec opens, the fifth does not. */
    {
        mlgl_status_t s = MLGL_OK;
        int h1 = mlgl_open(&s);
        int h2 = mlgl_open(&s);
        int h3 = mlgl_open(&s);
        int h4 = mlgl_open(&s);
        int h5 = mlgl_open(&s);
        check(h1 >= 0 && h2 >= 0 && h3 >= 0 && h4 >= 0, "four codecs open");
        check(h5 < 0, "the fifth codec is refused");
        check(s == MLGL_ERR_CAPACITY, "the refusal reports capacity");
        mlgl_close(h1);
        mlgl_close(h2);
        mlgl_close(h3);
        mlgl_close(h4);
    }

    if (failures == 0) {
        printf("\nall Gibberlink C ABI contract checks passed\n");
        return 0;
    }
    printf("\n%d Gibberlink C ABI contract check(s) failed\n", failures);
    return 1;
}
