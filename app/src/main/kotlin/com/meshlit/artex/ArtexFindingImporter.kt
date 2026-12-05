package com.meshlit.artex

import com.meshlit.workspace.ArtexFindingParser
import com.meshlit.workspace.ArtexFindingSet
import java.io.File

/**
 * Imports ARTEX findings the operator already has on disk.
 *
 * ARTEX exports findings as a JSON document. An operator may also keep one
 * from an earlier run, or receive one from a colleague. Meshlit reads the
 * file and nothing else: it does not contact ARTEX, does not run anything, and
 * does not need an ARTEX session.
 *
 * The import is a read of a file the operator chose. It never writes to it.
 */
object ArtexFindingImporter {

    /** The largest file that will be read, so a wrong choice cannot exhaust memory. */
    private const val MAX_BYTES = 8L * 1024 * 1024

    /**
     * Reads findings from a JSON file.
     *
     * Returns a problem rather than throwing, so the caller can show the
     * operator what went wrong.
     */
    fun import(file: File): ArtexFindingSet {
        if (!file.exists()) return ArtexFindingSet(source = file.name, unreadable = 0)
        if (!file.isFile) return ArtexFindingSet(source = file.name, unreadable = 1)
        if (file.length() > MAX_BYTES) {
            return ArtexFindingSet(source = file.name, unreadable = 1)
        }
        val text = runCatching { file.readText(Charsets.UTF_8) }.getOrNull()
            ?: return ArtexFindingSet(source = file.name, unreadable = 1)
        return ArtexFindingParser.parse(text, source = file.name)
    }

    /** The outcome of an import, including why it failed if it did. */
    data class Result(
        val set: ArtexFindingSet,
        val problem: String? = null,
    ) {
        val ok: Boolean get() = problem == null
    }

    /**
     * Reads findings from a JSON file, reporting why a file could not be read.
     */
    fun importWithReason(file: File): Result {
        if (!file.exists()) return Result(ArtexFindingSet(source = file.name), "The file does not exist.")
        if (!file.isFile) return Result(ArtexFindingSet(source = file.name), "That is not a file.")
        if (file.length() > MAX_BYTES) {
            return Result(ArtexFindingSet(source = file.name), "The file is larger than 8 MiB.")
        }
        val text = runCatching { file.readText(Charsets.UTF_8) }.getOrNull()
            ?: return Result(ArtexFindingSet(source = file.name), "The file could not be read as UTF-8 text.")
        val set = ArtexFindingParser.parse(text, source = file.name)
        if (set.findings.isEmpty() && set.unreadable > 0) {
            return Result(set, "No findings could be read from that file.")
        }
        return Result(set)
    }
}
