/*
 * Meshlit Gibberlink — stable C ABI.
 * SPDX-License-Identifier: Apache-2.0
 *
 * The JVM is going away. This header is the portable entry point that the
 * Rust host binds directly, replacing the JNI-only `Java_*` exports that
 * `bridge.cpp` used to provide.
 *
 * The semantics are unchanged from the JNI adapter:
 *   - Upstream ggwave instance/protocol state is global. All calls, including
 *     initialization, are serialized; arbitrary or stale handles cannot enter
 *     the library.
 *   - At most 4 codecs may be live at once.
 *   - Payloads are printable English only (32..126); corrupt or noisy frames
 *     are not transcripts and decode to nothing.
 */

#ifndef MESHLIT_GIBBERLINK_H
#define MESHLIT_GIBBERLINK_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#if defined(_WIN32) || defined(__CYGWIN__)
  #if defined(MESHLIT_GIBBERLINK_BUILDING_DLL)
    #define MLGL_API __declspec(dllexport)
  #else
    #define MLGL_API __declspec(dllimport)
  #endif
#else
  #define MLGL_API __attribute__((visibility("default")))
#endif

/* Status codes. 0 is success; every failure carries a reason so the host can
   report an honest "unavailable" rather than inventing a result. */
typedef enum {
    MLGL_OK = 0,
    MLGL_ERR_INVALID_HANDLE = 1,  /* the handle is not live */
    MLGL_ERR_CAPACITY = 2,       /* too many live codecs */
    MLGL_ERR_INIT = 3,           /* ggwave refused to initialize */
    MLGL_ERR_INVALID_PACKET = 4, /* payload length or characters rejected */
    MLGL_ERR_TOO_LARGE = 5,      /* encoded waveform exceeded the limit */
    MLGL_ERR_ENCODE_FAILED = 6,  /* ggwave produced an inconsistent result */
    MLGL_ERR_NO_PAYLOAD = 7      /* the frame decoded to no usable payload */
} mlgl_status_t;

/* The largest payload this codec accepts, in bytes. */
#define MLGL_MAX_PAYLOAD 96
/* The largest PCM frame this codec accepts, in int16 samples. */
#define MLGL_MAX_FRAME 4096
/* The largest number of codecs that may be live at once. */
#define MLGL_MAX_CODECS 4

/* Human-readable reason for a status. Never returns NULL. */
MLGL_API const char *mlgl_status_message(mlgl_status_t status);

/* Open a codec. Returns a handle >= 0 on success, or -1 with *status set.
   *status may be NULL. */
MLGL_API int mlgl_open(mlgl_status_t *status);

/* Close a codec. Closing an already-closed handle is a no-op, not an error. */
MLGL_API void mlgl_close(int handle);

/* Encode `length` printable-ASCII bytes into PCM samples.
   On success *pcm receives `*sample_count` int16 samples and *sample_count is
   set. The caller owns the returned buffer only through the out-parameters:
   pass a non-NULL `pcm` of at least `capacity` samples, and the function
   writes into it. Returns MLGL_OK or a failure status. */
MLGL_API mlgl_status_t mlgl_encode(int handle, const uint8_t *payload, size_t length,
                                   int16_t *pcm, size_t capacity, size_t *sample_count);

/* Decode a PCM frame into a payload.
   On success *payload receives `*length` bytes and *length is set.
   A frame that decodes to nothing usable is MLGL_ERR_NO_PAYLOAD, which the
   host should treat as "no transcript", not as a failure of the codec. */
MLGL_API mlgl_status_t mlgl_decode(int handle, const int16_t *pcm, size_t sample_count,
                                   uint8_t *payload, size_t capacity, size_t *length);

#ifdef __cplusplus
}
#endif

#endif /* MESHLIT_GIBBERLINK_H */
