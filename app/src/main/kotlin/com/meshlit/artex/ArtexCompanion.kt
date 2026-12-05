package com.meshlit.artex

import com.meshlit.workspace.ArtexFindingParser
import com.meshlit.workspace.ArtexFindingSet
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.*
import java.io.BufferedReader
import java.net.HttpURLConnection
import java.net.URL
import java.net.URLEncoder

/**
 * A client for an ARTEX instance the operator runs themselves.
 *
 * ARTEX (https://github.com/BaaRai/ARTEX) is an AGPL-3.0 autonomous
 * penetration-testing platform. Meshlit does not vendor its code, its
 * dashboard or its assets: it talks to the operator's own ARTEX server over
 * ARTEX's documented HTTP API. That keeps Meshlit's Apache-2.0 tree free of
 * AGPL-derived source, and it leaves ARTEX responsible for its own sandbox,
 * approval gates and tool execution.
 *
 * The operator still runs ARTEX and completes its own one-time setup.
 * Meshlit never creates an ARTEX account and never stores the ARTEX admin
 * password; the password is exchanged for a session token and then dropped.
 */
class ArtexCompanion(
    private val baseUrl: String,
    private val token: String,
) {
    /**
     * ARTEX serves its API over plain HTTP on loopback by default. A remote
     * ARTEX must be reached over HTTPS, exactly like every other remote host
     * Meshlit talks to.
     */
    val isLoopback: Boolean = runCatching {
        val host = URL(baseUrl).host
        host == "127.0.0.1" || host == "localhost" || host == "::1"
    }.getOrDefault(false)

    private fun request(path: String, method: String, body: String? = null): String {
        val connection = (URL(baseUrl.trimEnd('/') + path).openConnection() as HttpURLConnection).apply {
            requestMethod = method
            connectTimeout = 10_000
            readTimeout = 30_000
            instanceFollowRedirects = false
            setRequestProperty("Accept", "application/json")
            setRequestProperty("Authorization", "Bearer $token")
            if (body != null) {
                doOutput = true
                setRequestProperty("Content-Type", "application/json")
            }
        }
        try {
            body?.let { connection.outputStream.use { stream -> stream.write(it.toByteArray(Charsets.UTF_8)) } }
            val code = connection.responseCode
            val stream = if (code in 200..299) connection.inputStream else connection.errorStream
            val text = stream?.bufferedReader()?.use(BufferedReader::readText).orEmpty()
            if (code == 401 || code == 403) {
                throw ArtexException("unauthorised", "ARTEX rejected the session token. Sign in again.")
            }
            if (code !in 200..299) {
                throw ArtexException("http", "ARTEX returned HTTP $code.")
            }
            require(text.length <= 1_048_576) { "The ARTEX response exceeds 1 MiB." }
            return text
        } finally {
            connection.disconnect()
        }
    }

    /** The public health probe. It succeeds whether or not ARTEX is set up. */
    suspend fun health(): Boolean = withContext(Dispatchers.IO) {
        runCatching { request("/api/health", "GET") }.isSuccess
    }

    /** Whether ARTEX has an admin password set. `false` means /setup is still pending. */
    suspend fun initialized(): Boolean = withContext(Dispatchers.IO) {
        val body = request("/api/auth/status", "GET")
        Json.parseToJsonElement(body).jsonObject["initialized"]?.jsonPrimitive?.booleanOrNull ?: false
    }

    /**
     * Signs in with the ARTEX admin account and returns the session token.
     *
     * ARTEX's admin username is the fixed string "ARTEX". The password is the
     * one the operator chose during ARTEX's own setup. Meshlit passes it once,
     * for this call, and does not keep it.
     */
    suspend fun login(password: String): String = withContext(Dispatchers.IO) {
        val payload = buildJsonObject {
            put("username", "ARTEX")
            put("password", password)
        }.toString()
        val body = request("/api/auth/login", "POST", payload)
        val token = Json.parseToJsonElement(body).jsonObject["token"]?.jsonPrimitive?.contentOrNull
        require(!token.isNullOrBlank()) { "ARTEX did not return a session token." }
        token
    }

    /** The task list plus the id of the active task. */
    suspend fun tasks(): ArtexTaskList = withContext(Dispatchers.IO) {
        val root = Json.parseToJsonElement(request("/api/tasks", "GET")).jsonObject
        val list = root["tasks"]?.jsonArray ?: JsonArray(emptyList())
        ArtexTaskList(
            tasks = list.map { entry -> entry.jsonObject.let { task ->
                ArtexTask(
                    id = task["id"]?.jsonPrimitive?.contentOrNull.orEmpty(),
                    name = task["name"]?.jsonPrimitive?.contentOrNull.orEmpty(),
                    goal = task["goal"]?.jsonPrimitive?.contentOrNull.orEmpty(),
                    status = task["status"]?.jsonPrimitive?.contentOrNull.orEmpty(),
                    findings = task["findings"]?.jsonObject?.entries
                        ?.joinToString(", ") { (severity, count) -> "$severity $count" }
                        ?.takeIf { it.isNotBlank() }.orEmpty(),
                    inputTokens = task["tokens"]?.jsonObject?.get("input_tokens")?.jsonPrimitive?.longOrNull ?: 0L,
                    outputTokens = task["tokens"]?.jsonObject?.get("output_tokens")?.jsonPrimitive?.longOrNull ?: 0L,
                )
            } },
            activeTaskId = root["active"]?.jsonPrimitive?.contentOrNull.orEmpty(),
        )
    }

    /**
     * The individual findings of one task.
     *
     * ARTEX serves these from `GET /api/exploration/findings?task={id}`, which
     * answers with a bare array of findings for that task. The per-task branch
     * reads the task's own exploration nodes, so a finding keeps the evidence
     * ARTEX captured against it.
     *
     * The severity counts on a task object are a summary only; the findings
     * themselves are what a reviewer needs, so they are fetched separately.
     */
    suspend fun findings(taskId: String): ArtexFindingSet = withContext(Dispatchers.IO) {
        val query = if (taskId.isBlank()) "" else "?task=${encode(taskId)}"
        val body = request("/api/exploration/findings$query", "GET")
        ArtexFindingParser.parse(body, source = if (taskId.isBlank()) "ARTEX" else "ARTEX task $taskId")
    }

    /**
     * The findings of one task, filtered and sorted by ARTEX itself.
     *
     * The filter names are ARTEX's own query parameters: `severity`, `status`,
     * `report_state`, `verification_status`, `vulnclass`, `q` and `sort`.
     */
    suspend fun findings(
        taskId: String,
        severity: String = "",
        status: String = "",
        verificationStatus: String = "",
        query: String = "",
    ): ArtexFindingSet = withContext(Dispatchers.IO) {
        val params = buildList {
            if (taskId.isNotBlank()) add("task=${encode(taskId)}")
            if (severity.isNotBlank()) add("severity=${encode(severity)}")
            if (status.isNotBlank()) add("status=${encode(status)}")
            if (verificationStatus.isNotBlank()) add("verification_status=${encode(verificationStatus)}")
            if (query.isNotBlank()) add("q=${encode(query)}")
        }
        val suffix = if (params.isEmpty()) "" else "?" + params.joinToString("&")
        val body = request("/api/exploration/findings$suffix", "GET")
        ArtexFindingParser.parse(body, source = if (taskId.isBlank()) "ARTEX" else "ARTEX task $taskId")
    }

    /**
     * Sends a message to a task's main agent.
     *
     * ARTEX either answers inline (`mode` = "rule") or accepts the turn for
     * its agent to work on (`mode` = "llm"). Meshlit reports the accepted case
     * as accepted, not as an answer.
     */
    suspend fun send(message: String, taskId: String? = null): ArtexReply = withContext(Dispatchers.IO) {
        val payload = buildJsonObject { put("message", message.trim()) }.toString()
        val path = if (taskId.isNullOrBlank()) "/api/chat" else "/api/chat?task=${encode(taskId)}"
        val root = Json.parseToJsonElement(request(path, "POST", payload)).jsonObject
        ArtexReply(
            reply = root["reply"]?.jsonPrimitive?.contentOrNull,
            mode = root["mode"]?.jsonPrimitive?.contentOrNull.orEmpty(),
            status = root["status"]?.jsonPrimitive?.contentOrNull.orEmpty(),
        )
    }

    /** Pauses, resumes or resumes planning on one task. */
    suspend fun control(taskId: String, action: ArtexAction): Unit = withContext(Dispatchers.IO) {
        val payload = buildJsonObject { put("action", action.wire) }.toString()
        request("/api/tasks/${encode(taskId)}/control", "POST", payload)
        Unit
    }

    companion object {
        /**
         * Parses an ARTEX base address.
         *
         * Loopback may use plain HTTP, matching ARTEX's own default. Anything
         * else must be HTTPS, because the session token and every message
         * would otherwise cross the network in clear text.
         */
        fun parseBase(text: String): String {
            val trimmed = text.trim()
            require(trimmed.length in 1..2048 && trimmed.none { it.isWhitespace() || it.isISOControl() }) {
                "Enter an ARTEX address, for example http://127.0.0.1:8787."
            }
            val url = URL(trimmed)
            require(url.host != null && url.userInfo == null && url.query == null && url.ref == null) {
                "The ARTEX address must be a plain http or https URL."
            }
            val loopback = url.host == "127.0.0.1" || url.host == "localhost" || url.host == "::1"
            require(url.protocol == "https" || (url.protocol == "http" && loopback)) {
                "A remote ARTEX must use HTTPS. Only a loopback ARTEX may use plain HTTP."
            }
            val path = url.path.orEmpty().trimEnd('/')
            require(path.isEmpty() || path == "/api") { "Use the ARTEX base address, without /api." }
            return "${url.protocol}://${url.host}${if (url.port != -1) ":${url.port}" else ""}"
        }

        private fun encode(value: String): String =
            URLEncoder.encode(value, "UTF-8").replace("+", "%20")
    }
}

/** One ARTEX task, as reported by its own API. */
data class ArtexTask(
    val id: String,
    val name: String,
    val goal: String,
    val status: String,
    val findings: String,
    val inputTokens: Long,
    val outputTokens: Long,
)

data class ArtexTaskList(val tasks: List<ArtexTask>, val activeTaskId: String)

/**
 * The outcome of a chat turn.
 *
 * ARTEX either replies inline or accepts the turn for its agent to work on.
 * Meshlit reports the accepted case as accepted, not as an answer.
 */
data class ArtexReply(
    val reply: String?,
    val mode: String,
    val status: String,
) {
    val answered: Boolean get() = !reply.isNullOrBlank()
}

/** The task controls ARTEX accepts. */
enum class ArtexAction(val wire: String, val label: String) {
    PAUSE("pause", "Pause"),
    RESUME("resume", "Resume"),
    RESUME_PLANNING("resume_planning", "Resume planning"),
}

/** An ARTEX request that did not succeed. The message says what happened. */
class ArtexException(val code: String, message: String) : Exception(message)
