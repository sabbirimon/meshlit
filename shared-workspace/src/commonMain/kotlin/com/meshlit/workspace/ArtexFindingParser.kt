package com.meshlit.workspace

import kotlinx.serialization.json.*

/**
 * Reads ARTEX findings from JSON.
 *
 * Three shapes are accepted, because ARTEX serves more than one:
 * - a bare array of findings — `GET /api/exploration/findings?task=...`
 * - a paginated envelope — `{"items":[...],"total":n,"page":1,"page_size":20}`
 * - a single finding object
 *
 * The same parser reads an exported findings file, so a finding the operator
 * exported from ARTEX and a finding read live are the same thing in Meshlit.
 */
object ArtexFindingParser {

    /**
     * Parses findings from a JSON document.
     *
     * Entries that are not usable findings are counted in [ArtexFindingSet.unreadable]
     * rather than dropped silently, so the operator can see that something was
     * skipped.
     */
    fun parse(json: String, source: String = ""): ArtexFindingSet {
        val root = runCatching { Json.parseToJsonElement(json) }.getOrNull()
            ?: return ArtexFindingSet(unreadable = 1, source = source)
        val array = when {
            root is JsonArray -> root
            root is JsonObject -> {
                root["items"] as? JsonArray
                    ?: root["findings"] as? JsonArray
                    ?: listOf(root)
            }
            else -> return ArtexFindingSet(unreadable = 1, source = source)
        }
        var unreadable = 0
        val findings = array.mapNotNull { entry ->
            val finding = entry as? JsonObject
            if (finding == null) {
                unreadable++
                null
            } else {
                readFinding(finding) ?: run { unreadable++; null }
            }
        }
        return ArtexFindingSet(findings = findings, unreadable = unreadable, source = source)
    }

    /**
     * Reads one finding object.
     *
     * Returns null when the object carries nothing a reviewer could read. An
     * entry with only an id is not a finding: an id names something but does
     * not describe it. An entry with a name but no id still is, because
     * ARTEX's node ids are not always present.
     */
    private fun readFinding(obj: JsonObject): ArtexFinding? {
        val id = obj.string("id").ifBlank { obj.string("finding_id") }
        val name = obj.string("name").ifBlank { obj.string("title") }
        val vulnClass = obj.string("vulnclass").ifBlank { obj.string("vuln_class") }
        val summary = obj.string("summary")
        val evidence = obj.string("evidence")
        val report = obj.string("report")
        if (name.isBlank() && vulnClass.isBlank() && summary.isBlank() && evidence.isBlank() && report.isBlank()) return null
        return ArtexFinding(
            id = id,
            name = name,
            severity = ArtexSeverity.parse(obj.string("severity")),
            status = obj.string("status"),
            summary = summary,
            evidence = evidence,
            report = report,
            verificationStatus = obj.string("verification_status"),
            verificationNote = obj.string("verification_note"),
            proofOfExploitationLevel = obj.int("poe_level"),
            vulnClass = vulnClass,
            reportState = obj.string("report_state"),
            taskId = obj.string("task_id"),
            assets = readAssets(obj),
        )
    }

    private fun readAssets(obj: JsonObject): List<ArtexAsset> {
        val array = obj["assets"] as? JsonArray ?: return emptyList()
        return array.mapNotNull { entry ->
            val asset = entry as? JsonObject ?: return@mapNotNull null
            ArtexAsset(
                id = asset.string("id"),
                type = asset.string("type"),
                label = asset.string("label"),
            )
        }
    }

    private fun JsonObject.string(key: String): String {
        val element = this[key] ?: return ""
        val primitive = element as? JsonPrimitive ?: return ""
        if (primitive is JsonNull) return ""
        return primitive.contentOrNull.orEmpty()
    }

    private fun JsonObject.int(key: String): Int {
        val element = this[key] ?: return 0
        val primitive = element as? JsonPrimitive ?: return 0
        return primitive.contentOrNull?.trim()?.toIntOrNull() ?: 0
    }
}
