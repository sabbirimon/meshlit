package com.meshlit.cyber

import com.meshlit.workspace.StrongStoolScope
import org.junit.Assert.*
import org.junit.Test
import java.io.File
import java.util.UUID

class StrongStoolScopeStoreTest {
    private fun store(): Pair<StrongStoolScopeStore, File> {
        val directory = File(System.getProperty("java.io.tmpdir"), "strongstools-scope-${UUID.randomUUID()}")
        directory.mkdirs()
        return StrongStoolScopeStore(File(directory, "scopes.json")) to directory
    }

    @Test fun aRecordedScopeIsFoundByItsExactTarget() {
        val (store, _) = store()
        store.record(StrongStoolScope("scope-1", "shop.example", "Signed engagement letter", "2026-12-05"))
        assertEquals("shop.example", store.find("shop.example")?.target)
        assertNull(store.find("shop.example "))
        assertNull(store.find("other.example"))
    }

    @Test fun recordingTheSameTargetReplacesTheEarlierRecord() {
        val (store, _) = store()
        store.record(StrongStoolScope("scope-1", "shop.example", "First letter", "2026-12-05"))
        store.record(StrongStoolScope("scope-2", "shop.example", "Second letter", "2026-12-06"))
        assertEquals(1, store.read().size)
        assertEquals("Second letter", store.find("shop.example")?.authorization)
    }

    @Test fun forgettingRemovesOnlyThatTarget() {
        val (store, _) = store()
        store.record(StrongStoolScope("scope-1", "shop.example", "Signed engagement letter", "2026-12-05"))
        store.record(StrongStoolScope("scope-2", "other.example", "Signed engagement letter", "2026-12-05"))
        store.forget("shop.example")
        assertNull(store.find("shop.example"))
        assertNotNull(store.find("other.example"))
    }

    @Test fun anAbsentRecordReadsAsEmptyRatherThanFailing() {
        val (store, _) = store()
        assertTrue(store.read().isEmpty())
        assertNull(store.latest())
    }

    @Test fun theRecordSurvivesANewStoreOverTheSameFile() {
        val (store, directory) = store()
        store.record(StrongStoolScope("scope-1", "shop.example", "Signed engagement letter", "2026-12-05"))
        val reopened = StrongStoolScopeStore(File(directory, "scopes.json"))
        assertEquals("Signed engagement letter", reopened.find("shop.example")?.authorization)
    }
}
