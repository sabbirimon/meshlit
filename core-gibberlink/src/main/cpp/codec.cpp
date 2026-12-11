/*
 * Meshlit Gibberlink — portable codec implementation.
 * SPDX-License-Identifier: Apache-2.0
 *
 * All of the codec logic lives here, behind the stable C ABI declared in
 * include/meshlit_gibberlink.h. The JNI adapter (bridge.cpp) is now only a
 * marshalling layer over this file; the Rust host binds these symbols
 * directly and never sees a JVM.
 */

#include "meshlit_gibberlink.h"

#include <ggwave/ggwave.h>

#include <cstring>
#include <mutex>
#include <set>
#include <vector>

namespace {

// Upstream instance/protocol state is global. All calls, including
// initialization, are serialized; arbitrary or stale handles cannot enter
// the library.
std::mutex lock;
std::set<int> live;

constexpr int kSampleRate = 48000;
constexpr int kSamplesPerFrame = 1024;
// The encoded waveform is capped at 25 seconds of 48 kHz int16 audio.
constexpr int kMaxEncodedBytes = 48000 * 2 * 25;

bool printable(const uint8_t *bytes, size_t length) {
    for (size_t i = 0; i < length; ++i) {
        if (bytes[i] < 32 || bytes[i] > 126) return false;
    }
    return true;
}

}  // namespace

extern "C" {

const char *mlgl_status_message(mlgl_status_t status) {
    switch (status) {
        case MLGL_OK: return "ok";
        case MLGL_ERR_INVALID_HANDLE: return "invalid audio codec handle";
        case MLGL_ERR_CAPACITY: return "audio codec capacity reached";
        case MLGL_ERR_INIT: return "cannot initialize audio codec";
        case MLGL_ERR_INVALID_PACKET: return "invalid audio packet";
        case MLGL_ERR_TOO_LARGE: return "audio waveform limit exceeded";
        case MLGL_ERR_ENCODE_FAILED: return "audio encoding failed";
        case MLGL_ERR_NO_PAYLOAD: return "no payload in frame";
        default: return "unknown audio codec error";
    }
}

int mlgl_open(mlgl_status_t *status) {
    std::lock_guard<std::mutex> guard(lock);
    if (live.size() >= static_cast<size_t>(MLGL_MAX_CODECS)) {
        if (status) *status = MLGL_ERR_CAPACITY;
        return -1;
    }
    ggwave_setLogFile(nullptr);
    auto p = ggwave_getDefaultParameters();
    p.sampleRateInp = p.sampleRateOut = p.sampleRate = kSampleRate;
    p.sampleFormatInp = p.sampleFormatOut = GGWAVE_SAMPLE_FORMAT_I16;
    p.samplesPerFrame = kSamplesPerFrame;
    int instance = ggwave_init(p);
    if (instance < 0) {
        if (status) *status = MLGL_ERR_INIT;
        return -1;
    }
    live.insert(instance);
    if (status) *status = MLGL_OK;
    return instance;
}

void mlgl_close(int handle) {
    std::lock_guard<std::mutex> guard(lock);
    if (live.erase(handle)) ggwave_free(handle);
}

mlgl_status_t mlgl_encode(int handle, const uint8_t *payload, size_t length,
                           int16_t *pcm, size_t capacity, size_t *sample_count) {
    std::lock_guard<std::mutex> guard(lock);
    if (!live.count(handle) || !payload || length < 1 || length > MLGL_MAX_PAYLOAD ||
        !pcm || !sample_count) {
        return MLGL_ERR_INVALID_PACKET;
    }
    if (!printable(payload, length)) return MLGL_ERR_INVALID_PACKET;

    // Ask for the encoded size first, exactly as the JNI path did.
    int bytes = ggwave_encode(handle, const_cast<uint8_t *>(payload), static_cast<int>(length),
                              GGWAVE_PROTOCOL_AUDIBLE_FAST, 20, nullptr, 1);
    if (bytes < 2 || bytes > kMaxEncodedBytes || bytes % 2) return MLGL_ERR_TOO_LARGE;

    size_t samples = static_cast<size_t>(bytes) / 2;
    if (samples > capacity) return MLGL_ERR_TOO_LARGE;

    int written = ggwave_encode(handle, const_cast<uint8_t *>(payload), static_cast<int>(length),
                                GGWAVE_PROTOCOL_AUDIBLE_FAST, 20, pcm, 0);
    if (written != bytes) return MLGL_ERR_ENCODE_FAILED;
    *sample_count = samples;
    return MLGL_OK;
}

mlgl_status_t mlgl_decode(int handle, const int16_t *pcm, size_t sample_count,
                           uint8_t *payload, size_t capacity, size_t *length) {
    std::lock_guard<std::mutex> guard(lock);
    if (!live.count(handle) || !pcm || !payload || !length) return MLGL_ERR_INVALID_HANDLE;
    if (sample_count < 1 || sample_count > MLGL_MAX_FRAME) return MLGL_ERR_INVALID_PACKET;
    if (capacity < MLGL_MAX_PAYLOAD) return MLGL_ERR_INVALID_PACKET;

    uint8_t decoded[256];
    int n = ggwave_ndecode(handle, const_cast<int16_t *>(pcm), static_cast<int>(sample_count * 2),
                           decoded, sizeof(decoded));
    // Corrupt/noisy/incomplete frames are not transcripts. Accept English packets only.
    if (n < 1 || n > MLGL_MAX_PAYLOAD) return MLGL_ERR_NO_PAYLOAD;
    if (!printable(decoded, static_cast<size_t>(n))) return MLGL_ERR_NO_PAYLOAD;

    std::memcpy(payload, decoded, static_cast<size_t>(n));
    *length = static_cast<size_t>(n);
    return MLGL_OK;
}

}  // extern "C"
