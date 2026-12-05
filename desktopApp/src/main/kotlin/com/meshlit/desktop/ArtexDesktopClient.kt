package com.meshlit.desktop

import com.meshlit.workspace.ArtexFindingParser
import com.meshlit.workspace.ArtexFindingSet
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import java.io.BufferedReader
import java.net.HttpURLConnection
import java.net.URL
import java.net.URLEncoder

/**
 * A desktop client for an ARTEX instance the operator runs themselves.
 *
 * ARTEX (https://github.com/BaaRai/ARTEX) is an AGPL-3.0 autonomous
 * penetration-testing platform. Meshlit does not vendor its code, its dashboard
 * or its assets: this client speaks ARTEX's documented HTTP API, which keeps
 * Meshlit's Apache-2.0 tree free of AGPL-derived source and leaves ARTEX
 * responsible for its own sandbox, approval gates and tool execution.
 *
 * The operator still runs ARTEX and completes its own one-time setup. Meshlit
 * never creates an ARTEX account and never stores the ARTEX admin password;
 * the password is exchanged for a session token and then dropped.
 */
class ArtexDesktopClient(
    private val baseUrl: String,
    private val token: String,
) {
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
                throw ArtexDesktopException("unauthorised", "ARTEX rejected the session token. Sign in again.")
            }
            if (code !in 200..299) {
                throw ArtexDesktopException("http", "ARTEX returned HTTP $code.")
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

    /** Whether ARTEX has an admin password set. `false` means /setup is pending. */
    suspend fun initialized(): Boolean = withContext(Dispatchers.IO) {
        val body = request("/api/auth/status", "GET")
        Json.parseToJsonElement(body).jsonObject["initialized"]?.jsonPrimitive?.contentOrNull?.toBooleanStrictOrNull() ?: false
    }

    /**
     * Signs in with the ARTEX admin account and returns the session token.
     *
     * ARTEX's admin username is the fixed string "ARTEX". The password is the
     * one the operator chose during ARTEX's own setup. Meshlit passes it once,
     * for this call, and does not keep it.
     */
    suspend fun login(password: String): String = withContext(Dispatchers.IO) {
        val payload = """{"username":"ARTEX","password":${JsonPrimitive(password)}}"""
        val body = request("/api/auth/login", "POST", payload)
        val token = Json.parseToJsonElement(body).jsonObject["token"]?.jsonPrimitive?.contentOrNull
        require(!token.isNullOrBlank()) { "ARTEX did not return a session token." }
        token
    }

    /** The ARTEX tasks, newest first as ARTEX orders them. */
    suspend fun tasks(): List<ArtexDesktopTask> = withContext(Dispatchers.IO) {
        val root = Json.parseToJsonElement(request("/api/tasks", "GET")).jsonObject
        val list = root["tasks"] as? JsonArray ?: JsonArray(emptyList())
        list.mapNotNull { entry ->
            val task = entry.jsonObject
            ArtexDesktopTask(
                id = task["id"]?.jsonPrimitive?.contentOrNull.orEmpty(),
                name = task["name"]?.jsonPrimitive?.contentOrNull.orEmpty(),
                status = task["status"]?.jsonPrimitive?.contentOrNull.orEmpty(),
                goal = task["goal"]?.jsonPrimitive?.contentOrNull.orEmpty(),
                findingCounts = readCounts(task["findings"]),
            )
        }
    }

    /**
     * The individual findings of one task.
     *
     * ARTEX serves these from `GET /api/exploration/findings?task={id}`, which
     * answers with a bare array of findings for that task. The severity counts
     * on a task object are only a summary; the findings themselves carry the
     * evidence ARTEX captured, and that is what a reviewer needs.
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
     * `verification_status` and `q`.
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

    private fun readCounts(element: kotlinx.serialization.json.JsonElement?): Map<String, Int> {
        val obj = element as? kotlinx.serialization.json.JsonObject ?: return emptyMap()
        return obj.entries.mapNotNull { (severity, count) ->
            val value = (count as? JsonPrimitive)?.contentOrNull?.toIntOrNull() ?: return@mapNotNull null
            severity to value
        }.filter { it.second > 0 }.toMap()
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
data class ArtexDesktopTask(
    val id: String,
    val name: String,
    val status: String,
    val goal: String,
    val findingCounts: Map<String, Int> = emptyMap(),
) {
    val label: String get() = name.ifBlank { id }
    val findingSummary: String
        get() = findingCounts.entries.joinToString(", ") { "${it.key} ${it.value}" }
}

/** An ARTEX request that did not succeed. The message says what happened. */
class ArtexDesktopException(val code: String, message: String) : Exception(message)
