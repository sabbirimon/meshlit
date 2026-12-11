package com.meshlit.desktop

import java.nio.file.FileSystems
import java.nio.file.Files
import java.nio.file.Path
import java.nio.file.attribute.*

/** Native names and secret-file protection follow the executing OS, never a model-supplied path. */
internal data class LocalPlatform(val target: String, val executableSuffix: String, val arm64: Boolean) {
    fun executable(name: String) = name + executableSuffix
    companion object {
        fun detect(os: String = System.getProperty("os.name"), arch: String = System.getProperty("os.arch")): LocalPlatform {
            val arm = arch.lowercase() in setOf("aarch64", "arm64")
            val x64 = arch.lowercase() in setOf("amd64", "x86_64")
            return when {
                os.startsWith("Mac", true) && arm -> LocalPlatform("macos-arm64", "", true)
                os.startsWith("Mac", true) && x64 -> LocalPlatform("macos-intel", "", false)
                os.startsWith("Windows", true) && x64 -> LocalPlatform("windows-x64", ".exe", false)
                else -> LocalPlatform("unsupported", "", false)
            }
        }
    }
}

/** Set the restrictive permissions at creation time; unsupported protection fails closed. */
internal fun privateLocalDirectory(): Path {
    val views = FileSystems.getDefault().supportedFileAttributeViews()
    if ("posix" in views) return Files.createTempDirectory("meshlit-local-",
        PosixFilePermissions.asFileAttribute(PosixFilePermissions.fromString("rwx------")))
    check("acl" in views) { "Private local engine storage is unavailable" }
    val owner = FileSystems.getDefault().userPrincipalLookupService
        .lookupPrincipalByName(System.getProperty("user.name"))
    val acl = listOf(AclEntry.newBuilder().setType(AclEntryType.ALLOW).setPrincipal(owner)
        .setPermissions(*AclEntryPermission.entries.toTypedArray())
        .setFlags(AclEntryFlag.DIRECTORY_INHERIT, AclEntryFlag.FILE_INHERIT).build())
    return Files.createTempDirectory("meshlit-local-", object : FileAttribute<List<AclEntry>> {
        override fun name() = "acl:acl"
        override fun value() = acl
    })
}

internal fun privateLocalKey(directory: Path, token: String): Path {
    val path = directory.resolve("access-key")
    val attributes = if (Files.getFileAttributeView(directory, PosixFileAttributeView::class.java) != null)
        arrayOf(PosixFilePermissions.asFileAttribute(PosixFilePermissions.fromString("rw-------"))) else emptyArray()
    // Windows inherits the owner-only directory ACL before any token is written.
    Files.createFile(path, *attributes)
    Files.writeString(path, token + "\n")
    return path
}
