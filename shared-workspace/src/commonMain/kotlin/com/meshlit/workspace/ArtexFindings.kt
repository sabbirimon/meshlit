package com.meshlit.workspace

/**
 * ARTEX findings: the operator-run platform's own results, imported so a model
 * can review them.
 *
 * ARTEX (https://github.com/BaaRai/ARTEX) is an AGPL-3.0 autonomous
 * penetration-testing platform that the operator runs. Meshlit talks to it over
 * its documented HTTP API and vendors none of its source, so this model mirrors
 * ARTEX's public JSON shape rather than importing its types.
 *
 * The JSON field names below are ARTEX's own (`server/dto.go` in the ARTEX
 * tree, `FindingDTO`). They are reproduced here so a finding imported from
 * ARTEX and a finding imported from an exported file mean the same thing.
 *
 * Design rules:
 * - A finding is evidence, not a verdict. Nothing here authorises an action.
 * - Importing a finding never runs anything. The operator's ARTEX instance
 *   already did the work; Meshlit only reads the result.
 * - A finding that cannot be parsed is reported as unreadable rather than
 *   dropped silently.
 */

/** How severe ARTEX rated a finding. Ordered most severe first. */
enum class ArtexSeverity(val rank: Int) {
    CRITICAL(0),
    HIGH(1),
    MEDIUM(2),
    LOW(3),
    INFO(4),
    UNKNOWN(5);

    companion object {
        /** Parses ARTEX's severity string. Unrecognised values stay [UNKNOWN]. */
        fun parse(raw: String): ArtexSeverity = when (raw.trim().lowercase()) {
            "critical", "crit" -> CRITICAL
            "high" -> HIGH
            "medium", "med" -> MEDIUM
            "low" -> LOW
            "info", "informational", "note" -> INFO
            else -> UNKNOWN
        }
    }
}

/** An asset a finding was observed against. */
data class ArtexAsset(
    val id: String = "",
    val type: String = "",
    val label: String = "",
)

/**
 * One ARTEX finding.
 *
 * [evidence] and [report] are ARTEX's own text. Meshlit passes them to the
 * model as material; it does not reinterpret or upgrade them.
 */
data class ArtexFinding(
    val id: String = "",
    val name: String = "",
    val severity: ArtexSeverity = ArtexSeverity.UNKNOWN,
    val status: String = "",
    val summary: String = "",
    val evidence: String = "",
    val report: String = "",
    val verificationStatus: String = "",
    val verificationNote: String = "",
    val proofOfExploitationLevel: Int = 0,
    val vulnClass: String = "",
    val reportState: String = "",
    val taskId: String = "",
    val assets: List<ArtexAsset> = emptyList(),
) {
    /** A short label for a list row. Falls back to the class, then the id. */
    val label: String
        get() = name.ifBlank { vulnClass.ifBlank { id } }

    /** The assets this finding names, as readable labels. */
    val assetLabels: List<String>
        get() = assets.map { it.label.ifBlank { it.id } }.filter { it.isNotBlank() }

    /**
     * The text handed to a model for review.
     *
     * It is the finding's own summary, evidence and report, plus the context
     * needed to read them. Meshlit does not add its own conclusions.
     */
    fun reviewMaterial(): String = buildString {
        appendLine("Finding: ${label}")
        appendLine("Severity: ${severity.name.lowercase()}")
        if (vulnClass.isNotBlank()) appendLine("Class: $vulnClass")
        if (status.isNotBlank()) appendLine("Status: $status")
        if (verificationStatus.isNotBlank()) appendLine("Verification: $verificationStatus")
        if (assetLabels.isNotEmpty()) appendLine("Assets: ${assetLabels.joinToString(", ")}")
        if (summary.isNotBlank()) {
            appendLine()
            appendLine("Summary:")
            appendLine(summary.trim())
        }
        if (evidence.isNotBlank()) {
            appendLine()
            appendLine("Evidence:")
            appendLine(evidence.trim())
        }
        if (verificationNote.isNotBlank()) {
            appendLine()
            appendLine("Verification note:")
            appendLine(verificationNote.trim())
        }
        if (report.isNotBlank()) {
            appendLine()
            appendLine("Report:")
            appendLine(report.trim())
        }
    }.trim()
}

/** The findings read from one source, plus anything that could not be read. */
data class ArtexFindingSet(
    val findings: List<ArtexFinding> = emptyList(),
    /** Entries that looked like findings but could not be parsed. */
    val unreadable: Int = 0,
    /** Where the set came from, for the operator's own reference. */
    val source: String = "",
) {
    val isEmpty: Boolean get() = findings.isEmpty()

    /** The most severe findings first; the order ARTEX reported them otherwise. */
    fun bySeverity(): List<ArtexFinding> = findings.sortedBy { it.severity.rank }

    /** The findings of the given severities, in severity order. */
    fun withSeverities(severities: Set<ArtexSeverity>): List<ArtexFinding> =
        findings.filter { it.severity in severities }.sortedBy { it.severity.rank }
}

/** Why a finding file could not be read. */
data class ArtexImportProblem(val reason: String)

/**
 * Builds the material a model reviews when the operator selects findings.
 *
 * The result is deliberately plain: the selected findings, one after another,
 * with a short instruction. The model is asked to review the findings, not to
 * re-run anything, and the instruction says so.
 */
fun artexReviewMaterial(findings: List<ArtexFinding>): String {
    if (findings.isEmpty()) return ""
    return buildString {
        appendLine("Review the following ${findings.size} finding(s) recorded by an ARTEX penetration test.")
        appendLine("Each finding is ARTEX's own record, including the evidence it captured.")
        appendLine("Review them for accuracy, severity and what the owner should do next.")
        appendLine("Do not run, re-test or attack anything: only the recorded material is available to you.")
        findings.forEach { finding ->
            appendLine()
            appendLine("---")
            appendLine(finding.reviewMaterial())
        }
    }.trim()
}
