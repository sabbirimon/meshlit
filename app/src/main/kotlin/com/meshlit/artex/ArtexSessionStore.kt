package com.meshlit.artex

import android.content.Context
import java.io.File

/**
 * The ARTEX connection state for this device.
 *
 * The session token is held in memory only. It is not written to disk: an
 * ARTEX session is a credential, and the operator's ARTEX password stays with
 * them. The base address is remembered so the operator does not retype it,
 * but nothing that grants access is persisted.
 */
class ArtexSessionStore(private val context: Context) {
    private val file: File get() = File(context.filesDir, "artex-session.json")

    /** The base address of the ARTEX instance, if one was recorded. */
    var baseUrl: String = DEFAULT_BASE_URL
        private set

    /** The session token, held in memory for this session only. */
    var token: String? = null
        private set

    /** The active ARTEX task id, if the operator selected one. */
    var activeTaskId: String = ""
        private set

    /** Whether ARTEX is connected right now. */
    val connected: Boolean get() = !token.isNullOrBlank()

    init {
        readRememberedAddress()
    }

    /**
     * Records a signed-in session.
     *
     * The token is kept in memory. Only the address is written to disk, so a
     * restarted app does not silently hold a credential.
     */
    fun signIn(base: String, sessionToken: String) {
        baseUrl = base
        token = sessionToken
        writeRememberedAddress(base)
    }

    /** Records the task the operator selected. */
    fun selectTask(taskId: String) {
        activeTaskId = taskId
    }

    /** Drops the session. The token is forgotten and the address stays. */
    fun signOut() {
        token = null
        activeTaskId = ""
    }

    private fun writeRememberedAddress(base: String) {
        runCatching {
            file.writeText(base)
        }
    }

    private fun readRememberedAddress() {
        runCatching {
            if (file.isFile) {
                val value = file.readText().trim()
                if (value.isNotEmpty()) baseUrl = value
            }
        }
    }

    companion object {
        /** ARTEX's own default listen address. */
        const val DEFAULT_BASE_URL = "http://127.0.0.1:8787"
    }
}
