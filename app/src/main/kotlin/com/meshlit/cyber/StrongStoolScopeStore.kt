package com.meshlit.cyber

import android.content.Context
import com.meshlit.workspace.StrongStoolScope
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import java.io.File

/**
 * The operator's recorded StrongStools scopes on this device.
 *
 * A scope is the operator's own statement that they are authorised to work on
 * a target. Meshlit records it so the same approval applies to a run started
 * from the chat composer, but Meshlit never verifies the claim and never
 * infers authorisation from a target's address.
 */
class StrongStoolScopeStore(private val file: File) {
    constructor(context: Context) : this(File(context.filesDir, "strongstools-scopes.json"))

    private val json = Json { ignoreUnknownKeys = true; encodeDefaults = true }

    /** The recorded scopes, oldest first. */
    fun read(): List<StrongStoolScope> = runCatching {
        if (!file.isFile) return emptyList()
        val body = json.decodeFromString<List<StoredScope>>(file.readText())
        body.mapNotNull { stored ->
            runCatching {
                StrongStoolScope(stored.id, stored.target, stored.authorization, stored.approvedOn)
            }.getOrNull()
        }
    }.getOrDefault(emptyList())

    /**
     * The scope for a target, if the operator recorded one.
     *
     * The comparison is exact. A target that was not recorded is not
     * approved, however similar it looks to one that was.
     */
    fun find(target: String): StrongStoolScope? = read().lastOrNull { it.target == target }

    /** The most recently recorded scope, if any. */
    fun latest(): StrongStoolScope? = read().lastOrNull()

    /** Records a scope, replacing any earlier record for the same target. */
    fun record(scope: StrongStoolScope) {
        val kept = read().filterNot { it.target == scope.target } + scope
        write(kept)
    }

    /** Forgets the record for a target. */
    fun forget(target: String) {
        write(read().filterNot { it.target == target })
    }

    private fun write(scopes: List<StrongStoolScope>) {
        runCatching {
            val stored = scopes.map { StoredScope(it.id, it.target, it.authorization, it.approvedOn) }
            val temporary = File(file.parentFile, "${file.name}.tmp")
            temporary.writeText(json.encodeToString(stored))
            check(temporary.renameTo(file)) { "Cannot save the StrongStools scope record" }
        }
    }

    @Serializable
    private data class StoredScope(
        val id: String,
        val target: String,
        val authorization: String,
        val approvedOn: String,
    )
}
