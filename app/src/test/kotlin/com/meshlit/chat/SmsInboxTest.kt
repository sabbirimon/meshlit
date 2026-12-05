package com.meshlit.chat

import kotlinx.serialization.json.buildJsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Tests for the SMS inbox tool's argument handling and its
 * read-only classification. The inbox itself needs a real device,
 * so what is checked here is the contract around it: that the
 * tool is a read, and that the direct chat path recognises an
 * inbox request without needing the model at all.
 */
class SmsInboxTest {

    @Test
    fun theInboxToolIsClassifiedAsARead() {
        val call = com.meshlit.core.mcp.McpToolRequest("sms_read", buildJsonObject {})
        assertTrue(
            !needsChatToolApproval(
                ChatApprovalMode.AUTO_READS,
                call,
                com.meshlit.core.mcp.McpToolSpec.Origin.BuiltIn,
            ),
        )
    }

    @Test
    fun anInboxRequestIsAnsweredDirectlyWithoutTheModel() {
        val intent = directChatToolIntent(
            "check my messages",
            optionsWithPhoneTools(),
            available = setOf("sms_read"),
        )
        assertEquals("sms_read", intent?.name)
    }

    @Test
    fun aRequestToSendIsNotTreatedAsAnInboxRead() {
        val intent = directChatToolIntent(
            "send a message to mum",
            optionsWithPhoneTools(),
            available = setOf("sms_read"),
        )
        assertEquals(null, intent?.name)
    }

    @Test
    fun anInboxRequestNeedsThePhoneTools() {
        val intent = directChatToolIntent(
            "check my messages",
            options = optionsWithPhoneTools(phoneTools = false),
            available = setOf("sms_read"),
        )
        assertEquals(null, intent?.name)
    }

    @Test
    fun anInboxRequestCountsAsAPhoneToolCall() {
        assertTrue(requiresPhoneToolCall("check my inbox for new messages"))
        assertTrue(requiresPhoneToolCall("read my sms"))
    }

    private fun optionsWithPhoneTools(phoneTools: Boolean = true) = com.meshlit.chat.ChatOptions(
        phoneTools = phoneTools,
    )
}
