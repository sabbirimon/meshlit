package com.meshlit.desktop

import com.meshlit.workspace.ArtexFinding
import com.meshlit.workspace.ArtexFindingSet
import com.meshlit.workspace.ArtexSeverity
import com.meshlit.workspace.artexReviewMaterial
import org.junit.Assert.*
import org.junit.Test
import java.nio.file.Files
import java.nio.file.Path

/**
 * The ARTEX companion's rules on the desktop.
 *
 * Three things matter here and are easy to get wrong:
 * - A remote ARTEX must never be reached over plain HTTP, because the session
 *   token would cross the network in clear text.
 * - The session token must never reach the disk. An ARTEX session is a
 *   credential; the operator's password stays with them.
 * - Only the findings the operator selected may reach a model.
 */
class ArtexDesktopTest {
    // --- base address validation -------------------------------------------------

    @Test fun aLoopbackArtexMayUsePlainHttp() {
        assertEquals("http://127.0.0.1:8787", ArtexDesktopClient.parseBase("http://127.0.0.1:8787"))
        assertEquals("http://localhost:8787", ArtexDesktopClient.parseBase("http://localhost:8787"))
    }

    @Test fun aRemoteArtexMustUseHttps() {
        val error = runCatching { ArtexDesktopClient.parseBase("http://arttex.example:8787") }.exceptionOrNull()
        assertTrue(error is IllegalArgumentException)
        assertTrue(error!!.message!!.contains("HTTPS"))
    }

    @Test fun aRemoteArtexOverHttpsIsAccepted() {
        assertEquals("https://artex.example", ArtexDesktopClient.parseBase("https://artex.example"))
    }

    @Test fun anAddressCarryingCredentialsOrAPathIsRejected() {
        assertThrows(IllegalArgumentException::class.java) { ArtexDesktopClient.parseBase("https://user:pw@artex.example") }
        assertThrows(IllegalArgumentException::class.java) { ArtexDesktopClient.parseBase("https://artex.example/somewhere") }
    }

    @Test fun anEmptyAddressIsRejected() {
        assertThrows(IllegalArgumentException::class.java) { ArtexDesktopClient.parseBase("   ") }
    }

    @Test fun anApiSuffixIsStrippedToTheBaseAddress() {
        assertEquals("http://127.0.0.1:8787", ArtexDesktopClient.parseBase("http://127.0.0.1:8787/api"))
    }

    // --- session handling --------------------------------------------------------

    @Test fun theSessionTokenIsNeverWrittenToDisk() {
        val directory = Files.createTempDirectory("meshlit-artex")
        try {
            val session = ArtexDesktopSession(directory)
            session.signIn("http://127.0.0.1:8787", "secret-token-value")
            val written = Files.readString(directory.resolve("artex-session.txt"))
            assertFalse(written.contains("secret-token-value"))
            assertEquals("http://127.0.0.1:8787", written)
        } finally {
            directory.toFile().deleteRecursively()
        }
    }

    @Test fun aRestartedSessionKeepsTheAddressButNotTheToken() {
        val directory = Files.createTempDirectory("meshlit-artex")
        try {
            ArtexDesktopSession(directory).signIn("http://127.0.0.1:9000", "secret-token-value")
            val restarted = ArtexDesktopSession(directory)
            assertEquals("http://127.0.0.1:9000", restarted.baseUrl)
            assertNull(restarted.token)
            assertFalse(restarted.connected)
        } finally {
            directory.toFile().deleteRecursively()
        }
    }

    @Test fun signingOutForgetsTheTokenAndTheTaskButKeepsTheAddress() {
        val directory = Files.createTempDirectory("meshlit-artex")
        try {
            val session = ArtexDesktopSession(directory)
            session.signIn("http://127.0.0.1:8787", "secret-token-value")
            session.selectTask("task-7")
            session.signOut()
            assertFalse(session.connected)
            assertEquals("", session.activeTaskId)
            assertEquals("http://127.0.0.1:8787", session.baseUrl)
        } finally {
            directory.toFile().deleteRecursively()
        }
    }

    @Test fun aRememberedAddressIsNotFollowedThroughASymlink() {
        val directory = Files.createTempDirectory("meshlit-artex")
        try {
            val target = Files.createTempDirectory("meshlit-artex-target")
            val secret = target.resolve("secret.txt")
            Files.writeString(secret, "https://artex.example")
            Files.createSymbolicLink(directory.resolve("artex-session.txt"), secret)
            val session = ArtexDesktopSession(directory)
            assertEquals(ArtexDesktopSession.DEFAULT_BASE_URL, session.baseUrl)
        } finally {
            directory.toFile().deleteRecursively()
        }
    }

    // --- selection to material ---------------------------------------------------

    @Test fun onlySelectedFindingsReachTheModel() {
        val selected = listOf(finding("a", "Critical", "SQL injection"))
        val material = artexReviewMaterial(selected)
        assertTrue(material.contains("SQL injection"))
        assertFalse(material.contains("XSS in stored form"))
    }

    @Test fun anEmptySelectionProducesNoMaterial() {
        assertEquals("", artexReviewMaterial(emptyList()))
    }

    @Test fun theMaterialTellsTheModelNotToRunAnything() {
        val material = artexReviewMaterial(listOf(finding("a", "High", "Open redirect")))
        assertTrue(material.contains("Do not run"))
    }

    // --- finding sets ------------------------------------------------------------

    @Test fun findingsAreOrderedMostSevereFirst() {
        val set = ArtexFindingSet(
            findings = listOf(
                finding("a", "Low", "Minor"),
                finding("b", "Critical", "Bad"),
                finding("c", "Medium", "Middle"),
            ),
        )
        assertEquals(listOf("b", "c", "a"), set.bySeverity().map { it.id })
    }

    @Test fun severityFilterKeepsOnlyTheRequestedSeverities() {
        val set = ArtexFindingSet(
            findings = listOf(
                finding("a", "Critical", "Bad"),
                finding("b", "Low", "Minor"),
            ),
        )
        val filtered = set.withSeverities(setOf(ArtexSeverity.LOW))
        assertEquals(listOf("b"), filtered.map { it.id })
    }

    private fun finding(id: String, severity: String, name: String) = ArtexFinding(
        id = id,
        name = name,
        severity = ArtexSeverity.parse(severity),
        summary = "summary of $name",
        evidence = "evidence of $name",
    )
}
