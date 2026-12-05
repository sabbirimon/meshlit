package com.meshlit.cyber

import com.meshlit.core.common.control.*
import com.meshlit.core.mcp.*
import com.meshlit.workspace.StrongStoolScope
import com.meshlit.workspace.StrongStools
import kotlinx.coroutines.runBlocking
import kotlinx.serialization.json.*
import org.junit.Assert.*
import org.junit.Test
import java.io.File
import java.util.UUID

class StrongStoolsMcpToolsTest {
    private fun emptyStore(): StrongStoolScopeStore =
        StrongStoolScopeStore(File(System.getProperty("java.io.tmpdir"), "strongstools-test-${UUID.randomUUID()}"))

    private fun storeWith(target: String): StrongStoolScopeStore {
        val store = emptyStore()
        store.record(StrongStoolScope("scope-1", target, "Signed engagement letter", "2026-12-05"))
        return store
    }

    @Test fun catalogueListsToolsAndNeverClaimsExecution() = runBlocking {
        val tools = StrongStoolsMcpTools(OperationGate(), emptyStore()).specs()
        val list = tools.single { it.name == "strong_stools_list" }
        val result = list.handler(buildJsonObject {})
        assertTrue(result is McpToolResult.Json)
        val body = result.toString()
        assertTrue(body.contains("evidence-review"))
        assertTrue(body.contains("\"execution\":false"))
    }

    @Test fun unknownToolIdIsRejected() = runBlocking {
        val tools = StrongStoolsMcpTools(OperationGate(), emptyStore()).specs()
        val prepare = tools.single { it.name == "strong_stool_prepare" }
        val result = prepare.handler(buildJsonObject {
            put("tool", "not-a-tool")
            put("material", "some evidence")
        })
        assertTrue(result is McpToolResult.Error)
        assertEquals(McpToolResult.ErrorCode.INVALID_ARGS, (result as McpToolResult.Error).code)
    }

    @Test fun scopeRequiredToolIsBlockedWithoutARecordedScope() = runBlocking {
        val tools = StrongStoolsMcpTools(OperationGate(), emptyStore()).specs()
        val prepare = tools.single { it.name == "strong_stool_prepare" }
        val result = prepare.handler(buildJsonObject {
            put("tool", "threat-model")
            put("material", "a web service with an admin panel")
        })
        assertTrue(result is McpToolResult.Error)
        assertEquals(McpToolResult.ErrorCode.PERMISSION_DENIED, (result as McpToolResult.Error).code)
    }

    @Test fun scopeRequiredToolRunsOnceTheTargetIsApproved() = runBlocking {
        val tools = StrongStoolsMcpTools(OperationGate(), storeWith("shop.example")).specs()
        val prepare = tools.single { it.name == "strong_stool_prepare" }
        val result = prepare.handler(buildJsonObject {
            put("tool", "threat-model")
            put("material", "a web service with an admin panel")
            put("target", "shop.example")
        })
        assertTrue(result is McpToolResult.Json)
        val body = result.toString()
        assertTrue(body.contains("\"scope_recorded\":true"))
        assertTrue(body.contains("shop.example"))
    }

    @Test fun thePreparedBriefTellsTheModelToAnalyseRatherThanRepeatIt() = runBlocking {
        val tools = StrongStoolsMcpTools(OperationGate(), emptyStore()).specs()
        val prepare = tools.single { it.name == "strong_stool_prepare" }
        val result = prepare.handler(buildJsonObject {
            put("tool", "evidence-review")
            put("material", "a log line")
        })
        assertTrue(result is McpToolResult.Json)
        val body = result.toString()
        assertTrue(body.contains("Perform the analysis now"))
        assertTrue(body.contains("Do not restate this brief"))
    }

    @Test fun thePreparedBriefCarriesTheDefensiveBoundaryToTheLocalModel() = runBlocking {
        val tools = StrongStoolsMcpTools(OperationGate(), emptyStore()).specs()
        val prepare = tools.single { it.name == "strong_stool_prepare" }
        val result = prepare.handler(buildJsonObject {
            put("tool", "evidence-review")
            put("material", "a log line")
        })
        assertTrue(result is McpToolResult.Json)
        val body = result.toString()
        assertTrue(body.contains("Do not produce exploit chains"))
        assertTrue(body.contains("does not leave it"))
    }

    @Test fun everyCatalogueToolIsReachableByTheLocalModel() = runBlocking {
        val tools = StrongStoolsMcpTools(OperationGate(), emptyStore()).specs()
        val prepare = tools.single { it.name == "strong_stool_prepare" }
        val catalogue = tools.single { it.name == "strong_stools_list" }.handler(buildJsonObject {})
        assertTrue(catalogue is McpToolResult.Json)
        val ids = StrongStools.all.map { it.id }
        ids.forEach { id ->
            val result = prepare.handler(buildJsonObject {
                put("tool", id)
                put("material", "material worth reviewing")
            })
            // A scope-required tool reports a missing scope, not an unknown tool.
            if (result is McpToolResult.Error) {
                assertTrue(
                    "'$id' was rejected as unknown: ${result.message}",
                    result.code == McpToolResult.ErrorCode.PERMISSION_DENIED,
                )
            } else {
                assertTrue(result is McpToolResult.Json)
            }
        }
    }

    @Test fun aDifferentTargetIsNotApprovedByAPreviouslyRecordedOne() = runBlocking {
        val tools = StrongStoolsMcpTools(OperationGate(), storeWith("shop.example")).specs()
        val prepare = tools.single { it.name == "strong_stool_prepare" }
        val result = prepare.handler(buildJsonObject {
            put("tool", "threat-model")
            put("material", "a web service with an admin panel")
            put("target", "other.example")
        })
        assertTrue(result is McpToolResult.Error)
        assertEquals(McpToolResult.ErrorCode.PERMISSION_DENIED, (result as McpToolResult.Error).code)
    }

    @Test fun blankMaterialIsRejectedRatherThanAnalysed() = runBlocking {
        val tools = StrongStoolsMcpTools(OperationGate(), emptyStore()).specs()
        val prepare = tools.single { it.name == "strong_stool_prepare" }
        val result = prepare.handler(buildJsonObject {
            put("tool", "evidence-review")
            put("material", "   ")
        })
        assertTrue(result is McpToolResult.Error)
        assertEquals(McpToolResult.ErrorCode.INVALID_ARGS, (result as McpToolResult.Error).code)
    }

    @Test fun scopeRecordNeedsBothTheTargetAndTheBasis() = runBlocking {
        val tools = StrongStoolsMcpTools(OperationGate(), emptyStore()).specs()
        val record = tools.single { it.name == "strong_stool_scope_record" }
        val result = record.handler(buildJsonObject { put("target", "shop.example") })
        assertTrue(result is McpToolResult.Error)
        assertEquals(McpToolResult.ErrorCode.INVALID_ARGS, (result as McpToolResult.Error).code)
    }

    @Test fun aRecordedScopeIsTheOperatorsStatementNotAVerifiedFact() = runBlocking {
        val store = emptyStore()
        val tools = StrongStoolsMcpTools(OperationGate(), store).specs()
        val record = tools.single { it.name == "strong_stool_scope_record" }
        val result = record.handler(buildJsonObject {
            put("target", "shop.example")
            put("authorization", "Signed engagement letter")
        })
        assertTrue(result is McpToolResult.Json)
        val body = result.toString()
        assertTrue(body.contains("\"verified\":false"))
        assertNotNull(store.find("shop.example"))
    }


    @Test fun emergencyStopBlocksEveryCyberTool() = runBlocking {
        val gate = OperationGate()
        val tools = StrongStoolsMcpTools(gate, emptyStore()).specs()
        gate.emergencyStop()
        for (tool in tools) {
            try {
                tool.handler(buildJsonObject { put("tool", "evidence-review"); put("material", "x") })
                fail("Emergency stop must block ${tool.name}")
            } catch (_: IllegalStateException) {
            }
        }
    }

    @Test fun agentRevocationOfCyberBlocksTheTools() = runBlocking {
        val gate = OperationGate()
        val tools = StrongStoolsMcpTools(gate, emptyStore()).specs()
        gate.setFeature(ManagedFeature.CYBER, false, agentOnly = true)
        try {
            tools.single { it.name == "strong_stools_list" }.handler(buildJsonObject {})
            fail("Agent revocation must block the StrongStools catalogue")
        } catch (_: IllegalStateException) {
        }
    }
}
