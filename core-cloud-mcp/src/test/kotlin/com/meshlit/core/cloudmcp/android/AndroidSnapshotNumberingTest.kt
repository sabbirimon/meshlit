package com.meshlit.core.cloudmcp.android

import android.graphics.Rect
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Test

/**
 * Tests for the numbered element list a snapshot offers to a
 * model. The numbering is what lets a small local model act on
 * the phone without reproducing an exact label.
 */
class AndroidSnapshotNumberingTest {

    @Test
    fun clickable_and_editable_nodes_are_numbered() {
        val snapshot = snapshotOf(
            node("android.widget.Button", text = "Submit", clickable = true),
            node("android.widget.EditText", text = "hello", editable = true),
        )
        val actionable = snapshot.actionable()
        assertEquals(2, actionable.size)
        assertEquals(1, actionable[0].index)
        assertEquals(2, actionable[1].index)
        assertEquals("Submit", actionable[0].node.text)
        assertEquals("hello", actionable[1].node.text)
    }

    @Test
    fun plain_layout_nodes_are_not_numbered() {
        val snapshot = snapshotOf(
            node("android.widget.FrameLayout", clickable = false),
        )
        assertEquals(0, snapshot.actionable().size)
    }

    @Test
    fun labelled_leaf_without_click_is_numbered() {
        val snapshot = snapshotOf(
            node("android.widget.TextView", text = "Balance: 42"),
        )
        val actionable = snapshot.actionable()
        assertEquals(1, actionable.size)
        assertEquals("Balance: 42", actionable[0].node.text)
    }

    @Test
    fun numbering_is_depth_first_and_stable() {
        val child = node("android.widget.Button", text = "Child", clickable = true)
        val parent = node(
            "android.widget.LinearLayout",
            clickable = false,
            children = listOf(child),
        )
        val snapshot = snapshotOf(
            node("android.widget.Button", text = "First", clickable = true),
            parent,
        )
        val actionable = snapshot.actionable()
        assertEquals(listOf("First", "Child"), actionable.map { it.node.text })
        assertEquals(listOf(1, 2), actionable.map { it.index })
    }

    @Test
    fun password_nodes_are_never_numbered() {
        val snapshot = snapshotOf(
            node("android.widget.EditText", text = null, clickable = true, password = true),
        )
        assertEquals(0, snapshot.actionable().size)
    }

    @Test
    fun actionable_at_resolves_by_index() {
        val snapshot = snapshotOf(
            node("android.widget.Button", text = "One", clickable = true),
            node("android.widget.Button", text = "Two", clickable = true),
        )
        assertEquals("Two", snapshot.actionableAt(2)?.text)
        assertNull(snapshot.actionableAt(99))
        assertNull(snapshot.actionableAt(0))
    }

    @Test
    fun content_description_makes_an_icon_actionable() {
        val snapshot = snapshotOf(
            node(
                "android.widget.ImageButton",
                text = null,
                description = "Search",
                clickable = true,
            ),
        )
        val actionable = snapshot.actionable()
        assertEquals(1, actionable.size)
        assertEquals("Search", actionable[0].node.contentDescription)
    }

    @Test
    fun snapshot_without_elements_resolves_to_null() {
        val snapshot = snapshotOf(node("android.widget.FrameLayout"))
        assertNotNull(snapshot)
        assertNull(snapshot.actionableAt(1))
    }

    private fun node(
        className: String,
        text: String? = null,
        description: String? = null,
        clickable: Boolean = false,
        editable: Boolean = false,
        password: Boolean = false,
        children: List<AndroidNode> = emptyList(),
    ) = AndroidNode(
        className = className,
        text = text,
        contentDescription = description,
        resourceId = null,
        bounds = Rect(0, 0, 100, 100),
        isClickable = clickable,
        isEditable = editable,
        isPassword = password,
        children = children,
    )

    private fun snapshotOf(vararg nodes: AndroidNode) = AndroidSnapshot(
        packageName = "com.example.app",
        windowClass = "Activity",
        capturedAtMs = System.currentTimeMillis(),
        nodes = nodes.toList(),
    )
}
