package com.meshlit.workspace
import kotlin.test.*

class StrongStoolsTest {
    @Test fun catalogueIsInternallyConsistentAndUnique() {
        assertTrue(StrongStools.all.isNotEmpty())
        assertEquals(StrongStools.all.size, StrongStools.all.map { it.id }.distinct().size)
        StrongStools.all.forEach { tool ->
            assertTrue(tool.id.isNotBlank())
            assertTrue(tool.title.isNotBlank())
            assertTrue(tool.purpose.isNotBlank())
            assertTrue(tool.steps.isNotEmpty())
        }
    }

    @Test fun unknownToolIdIsNotResolved() {
        assertNull(StrongStools.find("no-such-tool"))
        assertNotNull(StrongStools.find("evidence-review"))
    }

    @Test fun catalogueContainsNoAttackCapability() {
        // The catalogue analyses operator-supplied material. It must not
        // advertise scanning, exploitation or credential attacks.
        val banned = listOf("exploit", "payload", "brute force", "brute-force", "ransomware", "keylogger", "ddos")
        StrongStools.all.forEach { tool ->
            val text = "${tool.id} ${tool.title} ${tool.purpose}".lowercase()
            banned.forEach { term -> assertFalse(text.contains(term), "${tool.id} advertises '$term'") }
        }
    }

    @Test fun scopeRecordRequiresTargetAndAuthorisation() {
        assertFails { StrongStoolScope("s1", "", "written authorisation", "2026-12-05") }
        assertFails { StrongStoolScope("s1", "example.test", "", "2026-12-05") }
        assertFails { StrongStoolScope("", "example.test", "written authorisation", "2026-12-05") }
        val scope = StrongStoolScope("s1", "example.test", "owner approved in ticket OPS-14", "2026-12-05")
        assertTrue(scope.recorded)
    }

    @Test fun scopeRequiredToolsBlockWithoutAnApprovedTarget() {
        val surface = StrongStools.find("surface-mapper")!!
        assertNotNull(strongStoolScopeRequirement(surface, null))
        val scope = StrongStoolScope("s1", "example.test", "owner approved in ticket OPS-14", "2026-12-05")
        assertNull(strongStoolScopeRequirement(surface, scope))
    }

    @Test fun materialOnlyToolsRunWithoutAnApprovedTarget() {
        val review = StrongStools.find("evidence-review")!!
        assertNull(strongStoolScopeRequirement(review, null))
        val audit = StrongStools.find("config-audit")!!
        assertNull(strongStoolScopeRequirement(audit, null))
    }

    @Test fun emptyOrOversizedMaterialIsUnavailableRatherThanAnalysed() {
        val review = StrongStools.find("evidence-review")!!
        assertNotNull(strongStoolRunDecision(review, null, "   ", StrongStoolModelSource.LOCAL))
        assertNotNull(strongStoolRunDecision(review, null, "x".repeat(131073), StrongStoolModelSource.LOCAL))
        assertNull(strongStoolRunDecision(review, null, "a finding worth reviewing", StrongStoolModelSource.LOCAL))
    }

    @Test fun promptStatesTheDefensiveBoundaryAndTheSuppliedScope() {
        val review = StrongStools.find("evidence-review")!!
        val scope = StrongStoolScope("s1", "example.test", "owner approved in ticket OPS-14", "2026-12-05")
        val prompt = StrongStoolPrompt(review, scope, "a log line", StrongStoolModelSource.LOCAL)
        val system = prompt.systemInstruction()
        assertTrue(system.contains("example.test"))
        assertTrue(system.contains("OPS-14"))
        assertTrue(system.contains("untrusted data"))
        assertTrue(system.contains("Do not produce exploit chains"))
        assertTrue(prompt.userTurn().contains("a log line"))
    }

    @Test fun promptWithoutScopeSaysSoInsteadOfImplyingOne() {
        val review = StrongStools.find("evidence-review")!!
        val system = StrongStoolPrompt(review, null, "material", StrongStoolModelSource.LOCAL).systemInstruction()
        assertTrue(system.contains("No target is approved"))
        assertFalse(system.contains("Operator-approved target"))
    }

    @Test fun promptRejectsOversizedMaterial() {
        val review = StrongStools.find("evidence-review")!!
        assertFails { StrongStoolPrompt(review, null, "x".repeat(131073), StrongStoolModelSource.LOCAL) }
    }

    @Test fun onlyTheLocalTierRunsWithoutNetwork() {
        assertFalse(StrongStoolModelSource.LOCAL.requiresNetwork)
        assertTrue(StrongStoolModelSource.LAN_CLUSTER.requiresNetwork)
        assertTrue(StrongStoolModelSource.CLOUD_PAID.requiresNetwork)
        assertTrue(StrongStoolModelSource.SELF_HOSTED_GATEWAY.requiresNetwork)
    }

    @Test fun everyTierIsNamedForTheOperator() {
        StrongStoolModelSource.entries.forEach { assertTrue(it.label.isNotBlank()) }
    }

    @Test fun thePromptSaysWhereTheAnalysisRunsAndWhereTheMaterialGoes() {
        val review = StrongStools.find("evidence-review")!!
        val local = StrongStoolPrompt(review, null, "material", StrongStoolModelSource.LOCAL).systemInstruction()
        assertTrue(local.contains("does not leave it"))
        assertFalse(local.contains("third party"))
        val lan = StrongStoolPrompt(review, null, "material", StrongStoolModelSource.LAN_CLUSTER).systemInstruction()
        assertTrue(lan.contains("LAN inference server"))
        val gateway = StrongStoolPrompt(review, null, "material", StrongStoolModelSource.SELF_HOSTED_GATEWAY).systemInstruction()
        assertTrue(gateway.contains("self-hosted gateway"))
        assertTrue(gateway.contains("operator's own control"))
        val cloud = StrongStoolPrompt(review, null, "material", StrongStoolModelSource.CLOUD_PAID).systemInstruction()
        assertTrue(cloud.contains("third party"))
        assertTrue(cloud.contains("paid hosted provider"))
    }

    @Test fun theCatalogueCarriesTheExpectedDefensiveTools() {
        val ids = StrongStools.all.map { it.id }
        listOf(
            "evidence-review", "surface-mapper", "config-audit", "dependency-triage",
            "log-analysis", "report-builder", "threat-model", "api-auth-review", "crypto-review",
            "secret-exposure-scan", "tls-review", "iam-review", "data-protection-review",
            "network-review", "supply-chain-review", "incident-triage", "secure-code-review",
            "container-review", "privacy-dpia", "patch-review", "backup-review",
        ).forEach { id -> assertTrue(ids.contains(id), "the catalogue is missing '$id'") }
    }

    @Test fun everyToolGivesTheModelConcreteSteps() {
        StrongStools.all.forEach { tool ->
            assertTrue(tool.steps.size >= 3, "${tool.id} needs at least three concrete steps")
            tool.steps.forEach { step ->
                assertTrue(step.length > 10, "${tool.id} has a step too short to be actionable")
                assertTrue(step.endsWith("."), "${tool.id} has a step that is not a full sentence")
            }
        }
    }

    @Test fun toolsThatNameATargetNeedAnApprovedScope() {
        // The set must only grow deliberately: a tool joins it when its output
        // describes a named system rather than only the supplied material.
        StrongStools.scopeRequired.forEach { id ->
            assertNotNull(StrongStools.find(id), "scope-required id '$id' is not in the catalogue")
        }
        assertTrue(StrongStools.scopeRequired.contains("surface-mapper"))
        assertTrue(StrongStools.scopeRequired.contains("threat-model"))
        assertTrue(StrongStools.scopeRequired.contains("network-review"))
        // A material-only tool must never demand a scope.
        listOf("evidence-review", "config-audit", "crypto-review", "incident-triage").forEach { id ->
            assertFalse(StrongStools.scopeRequired.contains(id), "'$id' only reads supplied material")
        }
    }

    @Test fun theScopeRequirementNamesTheTargetThatNeedsApproval() {
        val network = StrongStools.find("network-review")!!
        val reason = strongStoolScopeRequirement(network, null)
        assertNotNull(reason)
        assertTrue(reason.contains("authorisation") || reason.contains("authorized"))
        val scope = StrongStoolScope("s1", "example.test", "owner approved in ticket OPS-14", "2026-12-05")
        assertNull(strongStoolScopeRequirement(network, scope))
    }
}
