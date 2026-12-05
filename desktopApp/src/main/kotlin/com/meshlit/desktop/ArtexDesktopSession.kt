package com.meshlit.desktop

import java.nio.file.Files
import java.nio.file.LinkOption
import java.nio.file.Path
import java.nio.file.attribute.PosixFileAttributeView
import java.nio.file.attribute.PosixFilePermissions

/**
 * The ARTEX connection state for this desktop session.
 *
 * The session token is held in memory only. It is not written to disk: an
 * ARTEX session is a credential, and the operator's ARTEX password stays with
 * them. The base address is remembered so the operator does not retype it, but
 * nothing that grants access is persisted.
 */
class ArtexDesktopSession(
    private val directory: Path = Path.of(
        System.getProperty("meshlit.desktop.dataDir",
            Path.of(System.getProperty("user.home"), ".meshlit", "desktop").toString()),
    ),
) {
    private val file get() = directory.resolve("artex-session.txt")

    /** The base address of the ARTEX instance, if one was recorded. */
    var baseUrl: String = DEFAULT_BASE_URL
        private set

    /** The session token, held in memory for this session only. */
    var token: String? = null
        private set

    /** The ARTEX task the operator selected, if any. */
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
            Files.createDirectories(directory)
            Files.write(file, base.toByteArray(Charsets.UTF_8))
            // The address is not a secret, but it is still owner-only.
            runCatching {
                val view = Files.getFileAttributeView(file, PosixFileAttributeView::class.java)
                view?.setPermissions(PosixFilePermissions.fromString("rw-------"))
            }
        }
    }

    private fun readRememberedAddress() {
        runCatching {
            if (Files.isRegularFile(file, LinkOption.NOFOLLOW_LINKS) &&
                Files.size(file) <= 4096 &&
                !Files.isSymbolicLink(file)
            ) {
                val value = Files.readString(file).trim()
                if (value.isNotEmpty()) baseUrl = value
            }
        }
    }

    companion object {
        /** ARTEX's own default listen address. */
        const val DEFAULT_BASE_URL = "http://127.0.0.1:8787"
    }
}
