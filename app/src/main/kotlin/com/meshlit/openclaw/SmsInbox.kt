package com.meshlit.openclaw

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import android.provider.Telephony
import androidx.core.content.ContextCompat
import com.meshlit.core.mcp.*
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.*
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

/**
 * Reads the SMS inbox on the device.
 *
 * Reading is different from sending in one way that matters:
 * sending needs the user to approve a recipient, because a message
 * reaches a real person. Reading needs only the device's own
 * `READ_SMS` permission, because the messages are already on the
 * phone the user is holding. So the tool is a **read** — it is
 * classified read-only in the chat approval layer — but the
 * device permission is still required and still the user's choice.
 *
 * The build that ships to the Play review and the core candidate
 * does not declare `READ_SMS` at all, so the tool reports itself
 * unavailable there rather than failing at the permission prompt.
 *
 * Nothing is written back: Meshlit does not mark messages read,
 * does not delete them and does not send anything.
 */
class SmsInbox(private val context: Context) {

    /** One message from the inbox. */
    data class InboxMessage(
        val id: Long,
        val address: String,
        val body: String,
        val date: Long,
        val read: Boolean,
        val type: Int,
    )

    /** True when this build declares `READ_SMS` at all. */
    fun availableInThisBuild(): Boolean =
        !com.meshlit.BuildConfig.PLAY_REVIEW && !com.meshlit.BuildProfile.coreCandidate

    /** True when the user has granted the device permission. */
    fun granted(): Boolean =
        ContextCompat.checkSelfPermission(context, Manifest.permission.READ_SMS) ==
            PackageManager.PERMISSION_GRANTED

    /**
     * The newest messages, oldest first so the order reads as a
     * conversation. [limit] is capped so a large inbox cannot
     * flood the model's context.
     */
    suspend fun messages(limit: Int, query: String?): JsonObject =
        withContext(Dispatchers.IO) {
            if (!availableInThisBuild()) {
                return@withContext buildJsonObject {
                    put("ok", false)
                    put("available", false)
                    put("reason", "This build does not include SMS access.")
                }
            }
            if (!granted()) {
                return@withContext buildJsonObject {
                    put("ok", false)
                    put("available", true)
                    put("granted", false)
                    put("reason", "Grant Meshlit SMS access in App permissions to read messages.")
                }
            }
            val capped = limit.coerceIn(1, 50)
            val filter = query?.trim()?.takeIf { it.isNotEmpty() }
            val rows = mutableListOf<InboxMessage>()
            val cursor = context.contentResolver.query(
                Telephony.Sms.Inbox.CONTENT_URI,
                arrayOf(
                    android.provider.BaseColumns._ID,
                    Telephony.TextBasedSmsColumns.ADDRESS,
                    Telephony.TextBasedSmsColumns.BODY,
                    Telephony.TextBasedSmsColumns.DATE,
                    Telephony.TextBasedSmsColumns.READ,
                    Telephony.TextBasedSmsColumns.TYPE,
                ),
                null,
                null,
                "${Telephony.TextBasedSmsColumns.DATE} DESC LIMIT $capped",
            )
            cursor?.use {
                val idColumn = it.getColumnIndexOrThrow(android.provider.BaseColumns._ID)
                val addressColumn = it.getColumnIndexOrThrow(Telephony.TextBasedSmsColumns.ADDRESS)
                val bodyColumn = it.getColumnIndexOrThrow(Telephony.TextBasedSmsColumns.BODY)
                val dateColumn = it.getColumnIndexOrThrow(Telephony.TextBasedSmsColumns.DATE)
                val readColumn = it.getColumnIndexOrThrow(Telephony.TextBasedSmsColumns.READ)
                val typeColumn = it.getColumnIndexOrThrow(Telephony.TextBasedSmsColumns.TYPE)
                while (it.moveToNext()) {
                    val address = it.getString(addressColumn).orEmpty()
                    val body = it.getString(bodyColumn).orEmpty()
                    if (filter != null && !address.contains(filter, true) &&
                        !body.contains(filter, true)
                    ) continue
                    rows += InboxMessage(
                        id = it.getLong(idColumn),
                        address = address,
                        body = body,
                        date = it.getLong(dateColumn),
                        read = it.getInt(readColumn) == 1,
                        type = it.getInt(typeColumn),
                    )
                }
            }
            val formatter = SimpleDateFormat("yyyy-MM-dd HH:mm:ss", Locale.US)
            buildJsonObject {
                put("ok", true)
                put("available", true)
                put("granted", true)
                put("count", rows.size)
                put("messages", buildJsonArray {
                    rows.forEach { row ->
                        add(buildJsonObject {
                            put("id", row.id)
                            put("from", row.address)
                            put("body", row.body.take(2048))
                            put("date", formatter.format(Date(row.date)))
                            put("read", row.read)
                        })
                    }
                })
            }
        }

    fun specs() = listOf(
        McpToolSpec(
            "sms_read",
            "Read the newest messages from this phone's SMS inbox. " +
                "Returns the sender, the text and the time, oldest first. " +
                "Messages are read only: nothing is sent, marked read or deleted. " +
                "Requires the user to have granted SMS access.",
            objectSchema(
                mapOf(
                    "limit" to integerProp("How many of the newest messages to read. Default 20, maximum 50."),
                    "query" to stringProp("Only messages whose sender or text contains this text."),
                ),
            ),
        ) { arguments ->
            val args = arguments as? JsonObject
                ?: return@McpToolSpec McpToolResult.Error(
                    McpToolResult.ErrorCode.INVALID_ARGS,
                    "Object arguments required",
                )
            fun value(key: String) = (args[key] as? JsonPrimitive)?.contentOrNull
            val limit = value("limit")?.toIntOrNull() ?: 20
            val query = value("query")
            val result = messages(limit, query)
            if (result["ok"]?.jsonPrimitive?.booleanOrNull != true) {
                val reason = result["reason"]?.jsonPrimitive?.contentOrNull
                    ?: "SMS access is unavailable."
                return@McpToolSpec McpToolResult.Error(
                    McpToolResult.ErrorCode.PERMISSION_DENIED,
                    reason,
                )
            }
            McpToolResult.Json(result)
        },
    )
}
