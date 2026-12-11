/*
 * Meshlit Gibberlink — JNI adapter.
 * SPDX-License-Identifier: Apache-2.0
 *
 * This file is only a marshalling layer. The codec itself lives in
 * codec.cpp behind the stable C ABI in include/meshlit_gibberlink.h, which
 * is what the Rust host binds. Keeping this adapter means the Kotlin still
 * compiles until the JVM is removed outright; nothing here is load-bearing.
 */

#include <jni.h>

#include "meshlit_gibberlink.h"

#include <cstdint>
#include <vector>

static void fail(JNIEnv *e, const char *message) {
    e->ThrowNew(e->FindClass("java/lang/IllegalArgumentException"), message);
}

extern "C" JNIEXPORT jint JNICALL
Java_com_meshlit_core_gibberlink_GibberLinkCodec_open(JNIEnv *e, jobject) {
    mlgl_status_t status = MLGL_OK;
    int handle = mlgl_open(&status);
    if (handle < 0) { fail(e, mlgl_status_message(status)); return -1; }
    return handle;
}

extern "C" JNIEXPORT void JNICALL
Java_com_meshlit_core_gibberlink_GibberLinkCodec_close(JNIEnv *, jobject, jint handle) {
    mlgl_close(handle);
}

extern "C" JNIEXPORT jshortArray JNICALL
Java_com_meshlit_core_gibberlink_GibberLinkCodec_encode(JNIEnv *e, jobject, jint handle, jbyteArray input) {
    const int n = input ? e->GetArrayLength(input) : 0;
    if (n < 1 || n > MLGL_MAX_PAYLOAD) { fail(e, "Invalid audio packet"); return nullptr; }
    std::vector<uint8_t> payload(static_cast<size_t>(n));
    e->GetByteArrayRegion(input, 0, n, reinterpret_cast<jbyte *>(payload.data()));

    std::vector<int16_t> pcm(48000 * 25);
    size_t sample_count = 0;
    mlgl_status_t status = mlgl_encode(handle, payload.data(), static_cast<size_t>(n),
                                        pcm.data(), pcm.size(), &sample_count);
    if (status != MLGL_OK) { fail(e, mlgl_status_message(status)); return nullptr; }

    auto out = e->NewShortArray(static_cast<jsize>(sample_count));
    if (out) e->SetShortArrayRegion(out, 0, static_cast<jsize>(sample_count),
                                    reinterpret_cast<jshort *>(pcm.data()));
    return out;
}

extern "C" JNIEXPORT jbyteArray JNICALL
Java_com_meshlit_core_gibberlink_GibberLinkCodec_decode(JNIEnv *e, jobject, jint handle, jshortArray input, jint count) {
    if (!input || count < 1 || count > MLGL_MAX_FRAME || count > e->GetArrayLength(input)) {
        fail(e, "Invalid audio frame"); return nullptr;
    }
    std::vector<int16_t> pcm(static_cast<size_t>(count));
    e->GetShortArrayRegion(input, 0, count, reinterpret_cast<jshort *>(pcm.data()));

    uint8_t payload[MLGL_MAX_PAYLOAD];
    size_t length = 0;
    mlgl_status_t status = mlgl_decode(handle, pcm.data(), static_cast<size_t>(count),
                                        payload, sizeof(payload), &length);
    // A frame that decodes to no usable payload is not an error: it is silence.
    if (status == MLGL_ERR_NO_PAYLOAD) return nullptr;
    if (status != MLGL_OK) { fail(e, mlgl_status_message(status)); return nullptr; }

    auto out = e->NewByteArray(static_cast<jsize>(length));
    if (out) e->SetByteArrayRegion(out, 0, static_cast<jsize>(length),
                                   reinterpret_cast<jbyte *>(payload));
    return out;
}
