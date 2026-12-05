package com.meshlit.desktop

import com.meshlit.workspace.StrongStoolModelSource
import org.junit.Assert.*
import org.junit.Test

/**
 * The tier routing decides where the operator's material is sent.
 *
 * The rule that matters: the local tier must be used when the operator picked
 * it and a local GGUF is loaded, and a tier with nothing behind it must never
 * silently fall back to another tier.
 */
class StrongStoolTierTest {
    private val host = HostEndpoint.parse("https://cluster.example", HostProtocol.OPENAI)

    @Test fun theLocalTierUsesTheLoadedLocalModel() {
        val session = localSession()
        val tier = strongStoolTier(
            StrongStoolModelSource.LOCAL, session, "qwen-local",
            host, "token", "remote-model", "cluster", hostAllowed = true,
        )
        assertTrue(tier is StrongStoolTier.Local)
        assertEquals("qwen-local", (tier as StrongStoolTier.Local).model)
    }

    @Test fun theLocalTierIsUnavailableWhenNoModelIsLoaded() {
        val tier = strongStoolTier(
            StrongStoolModelSource.LOCAL, null, "",
            host, "token", "remote-model", "cluster", hostAllowed = true,
        )
        assertNull(tier)
    }

    @Test fun theLocalTierIsUnavailableWhenTheModelNameIsBlank() {
        val tier = strongStoolTier(
            StrongStoolModelSource.LOCAL, localSession(), "",
            host, "token", "remote-model", "cluster", hostAllowed = true,
        )
        assertNull(tier)
    }

    @Test fun theLocalTierNeverFallsBackToAHostWhenTheLocalModelIsMissing() {
        val tier = strongStoolTier(
            StrongStoolModelSource.LOCAL, null, "",
            host, "token", "remote-model", "cluster", hostAllowed = true,
        )
        assertNull(tier)
    }

    @Test fun lanAndGatewayTiersUseTheAuthorisedHost() {
        listOf(StrongStoolModelSource.LAN_CLUSTER, StrongStoolModelSource.SELF_HOSTED_GATEWAY).forEach { source ->
            val tier = strongStoolTier(
                source, localSession(), "qwen-local",
                host, "token", "remote-model", "cluster", hostAllowed = true,
            )
            assertTrue(tier is StrongStoolTier.Host)
            assertEquals("remote-model", (tier as StrongStoolTier.Host).model)
        }
    }

    @Test fun theCloudTierIsDistinctFromTheHostTier() {
        val tier = strongStoolTier(
            StrongStoolModelSource.CLOUD_PAID, localSession(), "qwen-local",
            host, "token", "remote-model", "cluster", hostAllowed = true,
        )
        assertTrue(tier is StrongStoolTier.Cloud)
    }

    @Test fun aHostTierIsUnavailableWhenTheSessionIsNotAllowed() {
        val tier = strongStoolTier(
            StrongStoolModelSource.LAN_CLUSTER, localSession(), "qwen-local",
            host, "token", "remote-model", "cluster", hostAllowed = false,
        )
        assertNull(tier)
    }

    @Test fun readinessMatchesWhatTheTierResolverFinds() {
        assertTrue(
            strongStoolTierReady(
                StrongStoolModelSource.LOCAL, localSession(), "qwen-local",
                null, "", hostAllowed = false,
            )
        )
        assertFalse(
            strongStoolTierReady(
                StrongStoolModelSource.LOCAL, null, "",
                null, "", hostAllowed = false,
            )
        )
        assertFalse(
            strongStoolTierReady(
                StrongStoolModelSource.CLOUD_PAID, localSession(), "qwen-local",
                host, "remote-model", hostAllowed = false,
            )
        )
    }

    private fun localSession(): LocalSession = LocalSession(
        endpoint = HostEndpoint.parse("http://127.0.0.1:18080", HostProtocol.OPENAI),
        token = "local-token",
        context = 4096,
        admission = EngineAdmission(1024L, 2048L, 512L),
        backend = "llama.cpp",
    )
}
