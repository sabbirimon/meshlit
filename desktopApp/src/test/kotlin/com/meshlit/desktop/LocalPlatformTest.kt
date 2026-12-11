package com.meshlit.desktop

import java.nio.file.Files
import java.nio.file.attribute.*
import kotlin.test.*

class LocalPlatformTest {
    @Test fun nativeNamesAndArmDispatchAreExplicit() {
        assertEquals("llama-server.exe", LocalPlatform.detect("Windows 11", "amd64").executable("llama-server"))
        assertEquals("macos-arm64", LocalPlatform.detect("Mac OS X", "aarch64").target)
        assertEquals("macos-intel", LocalPlatform.detect("Mac OS X", "x86_64").target)
        assertEquals("unsupported", LocalPlatform.detect("Windows 11", "aarch64").target)
        assertEquals("llama-server", selectCpuVariant(CpuMode.AUTO, "arm64", false))
        assertFailsWith<IllegalArgumentException> { selectCpuVariant(CpuMode.AVX2, "arm64", true) }
    }
    @Test fun secretIsProtectedOnTheActualHostFilesystem() {
        val directory = privateLocalDirectory()
        try {
            val file = privateLocalKey(directory, "test-only-not-a-credential")
            assertEquals("test-only-not-a-credential\n", Files.readString(file))
            val posix = Files.getFileAttributeView(file, PosixFileAttributeView::class.java)
            if (posix != null) {
                assertEquals(PosixFilePermissions.fromString("rw-------"), posix.readAttributes().permissions())
                assertEquals(PosixFilePermissions.fromString("rwx------"), Files.getPosixFilePermissions(directory))
            } else {
                for (path in listOf(directory, file)) {
                    val view = assertNotNull(Files.getFileAttributeView(path, AclFileAttributeView::class.java))
                    val allowed = view.acl.filter { it.type() == AclEntryType.ALLOW }
                    assertTrue(allowed.isNotEmpty())
                    assertTrue(allowed.all { it.principal() == view.owner }, "Private files must not grant access to another principal")
                }
            }
        } finally {
            Files.deleteIfExists(directory.resolve("access-key")); Files.deleteIfExists(directory)
        }
    }
}
