package com.meshlit.workspace

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

class ArtexFindingParserTest {

    @Test fun readsTheBareArrayArtixServesForOneTask() {
        val set = ArtexFindingParser.parse(
            """
            [
              {"id":"12","name":"Reflected XSS in search","severity":"high","status":"open",
               "summary":"Search reflects unescaped input.","evidence":"GET /s?q=<script>",
               "verification_status":"verified","poe_level":3,"vulnclass":"xss",
               "assets":[{"id":"a1","type":"host","label":"shop.example"}]},
              {"id":"13","name":"Missing HSTS","severity":"low","status":"open"}
            ]
            """.trimIndent(),
            source = "task 7",
        )
        assertEquals(2, set.findings.size)
        val first = set.findings.first()
        assertEquals("Reflected XSS in search", first.name)
        assertEquals(ArtexSeverity.HIGH, first.severity)
        assertEquals("GET /s?q=<script>", first.evidence)
        assertEquals("verified", first.verificationStatus)
        assertEquals(3, first.proofOfExploitationLevel)
        assertEquals("xss", first.vulnClass)
        assertEquals(listOf("shop.example"), first.assetLabels)
        assertEquals("task 7", set.source)
    }

    @Test fun readsThePaginatedEnvelopeArtixServesForTheGlobalList() {
        val set = ArtexFindingParser.parse(
            """
            {"items":[{"id":"1","name":"A","severity":"critical"}],"total":91,"page":1,"page_size":20}
            """.trimIndent(),
        )
        assertEquals(1, set.findings.size)
        assertEquals(ArtexSeverity.CRITICAL, set.findings.first().severity)
    }

    @Test fun readsASingleFindingObject() {
        val set = ArtexFindingParser.parse("""{"id":"5","name":"Weak session cookie","severity":"medium"}""")
        assertEquals(1, set.findings.size)
        assertEquals("Weak session cookie", set.findings.single().name)
    }

    @Test fun severityIsParsedCaseInsensitivelyAndUnknownStaysUnknown() {
        assertEquals(ArtexSeverity.CRITICAL, ArtexSeverity.parse("Critical"))
        assertEquals(ArtexSeverity.HIGH, ArtexSeverity.parse("  HIGH "))
        assertEquals(ArtexSeverity.MEDIUM, ArtexSeverity.parse("Medium"))
        assertEquals(ArtexSeverity.LOW, ArtexSeverity.parse("low"))
        assertEquals(ArtexSeverity.INFO, ArtexSeverity.parse("informational"))
        assertEquals(ArtexSeverity.UNKNOWN, ArtexSeverity.parse("spicy"))
        assertEquals(ArtexSeverity.UNKNOWN, ArtexSeverity.parse(""))
    }

    @Test fun unreadableEntriesAreCountedRatherThanDroppedSilently() {
        val set = ArtexFindingParser.parse(
            """
            [{"id":"1","name":"Real","severity":"high"},"not an object",{"unrelated":true}]
            """.trimIndent(),
        )
        assertEquals(1, set.findings.size)
        assertEquals(2, set.unreadable)
    }

    @Test fun malformedJsonIsReportedRatherThanThrowing() {
        val set = ArtexFindingParser.parse("{not json")
        assertTrue(set.isEmpty)
        assertEquals(1, set.unreadable)
    }

    @Test fun aFindingWithOnlyAnIdIsNotTreatedAsAFinding() {
        val set = ArtexFindingParser.parse("""[{"id":"9"}]""")
        assertTrue(set.isEmpty)
        assertEquals(1, set.unreadable)
    }

    @Test fun aFindingWithContentButNoIdIsStillUsable() {
        val set = ArtexFindingParser.parse("""[{"name":"Deserialisation risk","severity":"high"}]""")
        assertEquals(1, set.findings.size)
        assertEquals("Deserialisation risk", set.findings.single().name)
    }

    @Test fun theMaterialCarriesTheRecordedEvidenceAndSaysNotToRetest() {
        val set = ArtexFindingParser.parse(
            """[{"id":"1","name":"SQLi","severity":"critical","summary":"Unparameterised id.","evidence":"id=1' OR 1=1--","assets":[{"label":"api.example"}]}]""",
        )
        val material = artexReviewMaterial(set.findings)
        assertTrue(material.contains("SQLi"))
        assertTrue(material.contains("Unparameterised id."))
        assertTrue(material.contains("id=1' OR 1=1--"))
        assertTrue(material.contains("api.example"))
        assertTrue(material.contains("Do not run, re-test or attack anything"))
    }

    @Test fun selectedFindingsAreOrderedMostSevereFirst() {
        val set = ArtexFindingParser.parse(
            """[{"id":"1","name":"Low thing","severity":"low"},{"id":"2","name":"Crit thing","severity":"critical"},{"id":"3","name":"Med thing","severity":"medium"}]""",
        )
        assertEquals(
            listOf("Crit thing", "Med thing", "Low thing"),
            set.bySeverity().map { it.name },
        )
        assertEquals(
            listOf("Crit thing", "Med thing"),
            set.withSeverities(setOf(ArtexSeverity.CRITICAL, ArtexSeverity.MEDIUM)).map { it.name },
        )
    }

    @Test fun noSelectedFindingsMeansNoMaterial() {
        assertEquals("", artexReviewMaterial(emptyList()))
    }
}
