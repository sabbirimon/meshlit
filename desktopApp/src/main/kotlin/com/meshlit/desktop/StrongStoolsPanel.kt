package com.meshlit.desktop

import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import com.meshlit.workspace.*
import kotlinx.coroutines.*
import kotlinx.serialization.json.*
import java.nio.file.Path
import java.nio.file.attribute.PosixFileAttributeView
import java.nio.file.attribute.PosixFilePermissions
import java.time.LocalDate
import java.util.UUID
import javax.swing.JFileChooser

/**
 * Persisted StrongStools scope records.
 *
 * Only the operator's own approval words and target are stored. There is no
 * credential, no key and no permission grant here, and a stored record is the
 * operator's statement rather than proof that it is true.
 */
class StrongStoolScopeStore(private val directory: Path = Path.of(System.getProperty("meshlit.desktop.dataDir",
    Path.of(System.getProperty("user.home"), ".meshlit", "desktop").toString()))) {
    private val file get() = directory.resolve("strongstools-scopes.json")
    fun load(): List<StrongStoolScope> {
        if (!java.nio.file.Files.exists(file, java.nio.file.LinkOption.NOFOLLOW_LINKS)) return emptyList()
        require(!java.nio.file.Files.isSymbolicLink(directory) &&
            java.nio.file.Files.isRegularFile(file, java.nio.file.LinkOption.NOFOLLOW_LINKS))
        require(java.nio.file.Files.size(file) <= 262144)
        val root = boundedJson(java.nio.file.Files.readString(file))
        require(root["version"]?.jsonPrimitive?.int == 1)
        val scopes = root["scopes"]!!.jsonArray
        require(scopes.size <= 64)
        return scopes.map { entry -> entry.jsonObject.let { value -> StrongStoolScope(
            value["id"]!!.jsonPrimitive.content,
            value["target"]!!.jsonPrimitive.content,
            value["authorization"]!!.jsonPrimitive.content,
            value["approvedOn"]!!.jsonPrimitive.content
        ) } }.also { require(it.map(StrongStoolScope::id).distinct().size == it.size) }
    }
    fun save(scopes: List<StrongStoolScope>) {
        require(scopes.size <= 64 && scopes.map(StrongStoolScope::id).distinct().size == scopes.size)
        require(!java.nio.file.Files.isSymbolicLink(directory) && !java.nio.file.Files.isSymbolicLink(file))
        java.nio.file.Files.createDirectories(directory)
        fun privatePermissions(path: Path, permissions: String) {
            if (java.nio.file.Files.getFileAttributeView(path, PosixFileAttributeView::class.java) != null)
                java.nio.file.Files.setPosixFilePermissions(path, PosixFilePermissions.fromString(permissions))
        }
        privatePermissions(directory, "rwx------")
        val text = buildJsonObject {
            put("version", 1)
            putJsonArray("scopes") { scopes.forEach { scope -> add(buildJsonObject {
                put("id", scope.id); put("target", scope.target)
                put("authorization", scope.authorization); put("approvedOn", scope.approvedOn)
            }) } }
        }.toString()
        val temporary = java.nio.file.Files.createTempFile(directory, "strongstools-", ".tmp")
        try {
            privatePermissions(temporary, "rw-------")
            java.nio.file.Files.writeString(temporary, text)
            java.nio.channels.FileChannel.open(temporary, java.nio.file.StandardOpenOption.WRITE).use { it.force(true) }
            java.nio.file.Files.move(temporary, file, java.nio.file.StandardCopyOption.ATOMIC_MOVE, java.nio.file.StandardCopyOption.REPLACE_EXISTING)
        } finally { java.nio.file.Files.deleteIfExists(temporary) }
    }
}

/** Where the model that reasons over StrongStools material comes from. */
internal sealed interface StrongStoolTier {
    /** The GGUF running on this machine. */
    data class Local(val session: LocalSession, val model: String) : StrongStoolTier

    /** A trusted remote host Meshlit already knows: LAN cluster or self-hosted gateway. */
    data class Host(val endpoint: HostEndpoint, val token: String, val model: String, val label: String) : StrongStoolTier

    /** A paid hosted provider the operator configured in Meshlit. */
    data class Cloud(val endpoint: HostEndpoint, val token: String, val model: String, val label: String) : StrongStoolTier
}

/**
 * Picks the tier a run will use.
 *
 * The local tier is chosen only when a local GGUF is actually loaded; every
 * other tier needs an authorised host. When the selected tier has nothing
 * behind it the result is null and the caller reports that the model source is
 * not ready — it never substitutes another tier silently.
 */
internal fun strongStoolTier(
    source: StrongStoolModelSource,
    localSession: LocalSession?,
    localModel: String,
    hostEndpoint: HostEndpoint?,
    hostToken: String,
    hostModel: String,
    hostLabel: String,
    hostAllowed: Boolean,
): StrongStoolTier? = when (source) {
    StrongStoolModelSource.LOCAL ->
        if (localSession == null || localModel.isBlank()) null
        else StrongStoolTier.Local(localSession, localModel)
    StrongStoolModelSource.LAN_CLUSTER,
    StrongStoolModelSource.SELF_HOSTED_GATEWAY ->
        if (hostEndpoint == null || hostModel.isBlank() || !hostAllowed) null
        else StrongStoolTier.Host(hostEndpoint, hostToken, hostModel, hostLabel)
    StrongStoolModelSource.CLOUD_PAID ->
        if (hostEndpoint == null || hostModel.isBlank() || !hostAllowed) null
        else StrongStoolTier.Cloud(hostEndpoint, hostToken, hostModel, hostLabel)
}

/** Whether the selected tier has something real behind it. */
internal fun strongStoolTierReady(
    source: StrongStoolModelSource,
    localSession: LocalSession?,
    localModel: String,
    hostEndpoint: HostEndpoint?,
    hostModel: String,
    hostAllowed: Boolean,
): Boolean = when (source) {
    StrongStoolModelSource.LOCAL -> localSession != null && localModel.isNotBlank()
    StrongStoolModelSource.LAN_CLUSTER,
    StrongStoolModelSource.SELF_HOSTED_GATEWAY,
    StrongStoolModelSource.CLOUD_PAID -> hostEndpoint != null && hostModel.isNotBlank() && hostAllowed
}

/**
 * The StrongStools dashboard.
 *
 * It is a dedicated workspace: its own tool catalogue, its own scope record and
 * its own run area. Model intelligence comes from Meshlit's existing routes —
 * a local GGUF, a LAN cluster, a paid cloud provider or a self-hosted
 * OpenAI-compatible gateway — so StrongStools never introduces a second client,
 * a second credential store or a login.
 */
@Composable internal fun StrongStoolsPanel(
    localSession: LocalSession?,
    localModel: String,
    hostEndpoint: HostEndpoint?,
    hostToken: String,
    hostModel: String,
    hostLabel: String,
    hostAllowed: Boolean,
    onRequestHostAccess: () -> Unit
) {
    val scope = rememberCoroutineScope()
    val clipboard = LocalClipboardManager.current
    val store = remember { StrongStoolScopeStore() }
    val initial = remember { runCatching { store.load() } }
    var scopes by remember { mutableStateOf(initial.getOrDefault(emptyList())) }
    var storeFailure by remember { mutableStateOf(initial.isFailure) }

    var selectedToolId by remember { mutableStateOf(StrongStools.all.first().id) }
    var selectedScopeId by remember { mutableStateOf<String?>(null) }
    var material by remember { mutableStateOf("") }
    var tier by remember { mutableStateOf<StrongStoolModelSource>(StrongStoolModelSource.LOCAL) }
    var busy by remember { mutableStateOf(false) }
    var output by remember { mutableStateOf<String?>(null) }
    var failure by remember { mutableStateOf<String?>(null) }
    var usage by remember { mutableStateOf<GenerationUsage?>(null) }

    val tool = StrongStools.find(selectedToolId) ?: StrongStools.all.first()
    val scopeRecord = scopes.firstOrNull { it.id == selectedScopeId }

    // A tier is only offered when Meshlit actually has something behind it.
    val localReady = localSession != null && localModel.isNotBlank()
    val hostReady = hostEndpoint != null && hostModel.isNotBlank() && hostAllowed
    val tierAvailable = strongStoolTierReady(tier, localSession, localModel, hostEndpoint, hostModel, hostAllowed)

    fun run() {
        if (busy) return
        val scopeBlock = strongStoolScopeRequirement(tool, scopeRecord)
        if (scopeBlock != null) { failure = scopeBlock; output = null; return }
        val blocked = strongStoolRunDecision(tool, scopeRecord, material, tier)
        if (blocked != null) {
            failure = when (blocked) {
                is StrongStoolOutcome.Unavailable -> blocked.reason
                is StrongStoolOutcome.Blocked -> blocked.reason
                is StrongStoolOutcome.Analyzed -> null
            }
            output = null; return
        }
        val target = strongStoolTier(
            tier, localSession, localModel, hostEndpoint, hostToken, hostModel, hostLabel, hostAllowed,
        )
        if (target == null) {
            failure = when (tier) {
                StrongStoolModelSource.LOCAL -> "No local model is loaded. Load one in Models, then return here."
                else -> "No authorised host is selected. Choose a host in Settings, allow requests for this session, then return here."
            }
            output = null; return
        }
        val prompt = StrongStoolPrompt(tool, scopeRecord, material, tier)
        busy = true; failure = null; output = null
        scope.launch {
            try {
                val reply = StringBuilder()
                val result = withContext(Dispatchers.IO) {
                    when (target) {
                        is StrongStoolTier.Local -> HostClient(target.session.endpoint, target.session.token).use {
                            it.generateConfigured(target.model, listOf(ChatTurn("user", prompt.userTurn())),
                                GenerationBudget(2048), prompt.systemInstruction()) { chunk -> reply.append(chunk) }
                        }
                        is StrongStoolTier.Host -> HostClient(target.endpoint, target.token).use {
                            it.generateConfigured(target.model, listOf(ChatTurn("user", prompt.userTurn())),
                                GenerationBudget(2048), prompt.systemInstruction()) { chunk -> reply.append(chunk) }
                        }
                        is StrongStoolTier.Cloud -> HostClient(target.endpoint, target.token).use {
                            it.generateConfigured(target.model, listOf(ChatTurn("user", prompt.userTurn())),
                                GenerationBudget(2048), prompt.systemInstruction()) { chunk -> reply.append(chunk) }
                        }
                    }
                }
                if (reply.isBlank()) { failure = "The model returned no text."; output = null }
                else { output = reply.toString(); usage = result }
            } catch (cancelled: CancellationException) { throw cancelled }
            catch (e: Exception) { failure = "The run did not complete. The host may be unreachable, unauthenticated or out of context."; output = null }
            finally { busy = false }
        }
    }

    Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Text(StrongStools.displayName, style = MaterialTheme.typography.h5)
        Text("A local-first defensive toolbox. There is no account, no login and no setup: everything runs on this machine against material you supply. Each tool analyses what you give it and reports only what that evidence supports.",
            style = MaterialTheme.typography.body2)

        // ---- Model source -------------------------------------------------
        Text("Model source", style = MaterialTheme.typography.h6)
        Row {
            StrongStoolModelSource.entries.forEach { source ->
                TextButton({ tier = source; failure = null; output = null }, enabled = !busy) {
                    Text((if (tier == source) "✓ " else "") + source.label)
                }
            }
        }
        Text(
            when (tier) {
                StrongStoolModelSource.LOCAL -> "Uses the GGUF loaded on this machine through Meshlit's own CPU process. No network request is made and the material stays here. " +
                    if (localReady) "Ready: ${localModel}." else "Not ready: no local model is loaded."
                StrongStoolModelSource.LAN_CLUSTER -> "Uses a LAN inference server you operate, reached through Meshlit's existing host connection. " +
                    if (hostReady) "Ready: ${hostLabel} · $hostModel." else "Not ready: no authorised host is selected."
                StrongStoolModelSource.SELF_HOSTED_GATEWAY -> "Uses a self-hosted OpenAI-compatible gateway you run, through Meshlit's existing host connection. The gateway keeps its own accounts; Meshlit stores no gateway credential of its own. " +
                    "Address it by its literal loopback address, for example http://127.0.0.1:3001/v1 — a gateway reached over the network must use HTTPS. " +
                    if (hostReady) "Ready: ${hostLabel} · $hostModel." else "Not ready: no authorised host is selected."
                StrongStoolModelSource.CLOUD_PAID -> "Uses a paid hosted provider. The material you supply and the reply are sent to that provider under its own policy and are billed to your account. " +
                    if (hostReady) "Ready: ${hostLabel} · $hostModel." else "Not ready: no authorised host is selected."
            }, style = MaterialTheme.typography.caption)
        if (tier != StrongStoolModelSource.LOCAL && !hostReady) {
            TextButton(onRequestHostAccess, enabled = !busy) { Text("Open host settings") }
        }

        // ---- Scope --------------------------------------------------------
        Text("Approved scope", style = MaterialTheme.typography.h6)
        Text("A recorded scope is your own statement that you are authorised to work on that target. Meshlit does not verify it and no tool may act on a target without it. Tools that only read supplied material do not need a scope.",
            style = MaterialTheme.typography.caption)
        Row {
            TextButton({ selectedScopeId = null }, enabled = !busy) { Text((if (selectedScopeId == null) "✓ " else "") + "No target") }
            scopes.forEach { record ->
                TextButton({ selectedScopeId = record.id }, enabled = !busy) {
                    Text((if (selectedScopeId == record.id) "✓ " else "") + record.target)
                }
            }
        }
        scopeRecord?.let { record ->
            Surface(elevation = 1.dp) { Column(Modifier.fillMaxWidth().padding(12.dp)) {
                Text(record.target); Text(record.authorization, style = MaterialTheme.typography.body2)
                Text("Recorded ${record.approvedOn} · operator statement, not verified", style = MaterialTheme.typography.caption)
            } }
        }
        var newTarget by remember { mutableStateOf("") }
        var newAuthorization by remember { mutableStateOf("") }
        OutlinedTextField(newTarget, { newTarget = it.take(2048) }, label = { Text("Target you are authorised to test") }, modifier = Modifier.fillMaxWidth(), singleLine = true)
        OutlinedTextField(newAuthorization, { newAuthorization = it.take(2048) }, label = { Text("Basis for your authorisation") }, modifier = Modifier.fillMaxWidth(), maxLines = 3)
        Button({
            val record = StrongStoolScope(UUID.randomUUID().toString(), newTarget.trim(), newAuthorization.trim(), LocalDate.now().toString())
            runCatching { store.save(scopes + record) }.onSuccess {
                scopes = scopes + record
                selectedScopeId = record.id
                newTarget = ""; newAuthorization = ""; storeFailure = false
            }.onFailure { storeFailure = true }
        }, enabled = !busy && newTarget.isNotBlank() && newAuthorization.isNotBlank() && scopes.size < 64) { Text("Record approved scope") }
        scopes.forEach { record -> Row(verticalAlignment = Alignment.CenterVertically) {
            TextButton({ selectedScopeId = record.id }, enabled = !busy) { Text((if (selectedScopeId == record.id) "• " else "") + record.target) }
            TextButton({
                runCatching { store.save(scopes.filterNot { it.id == record.id }) }.onSuccess {
                    scopes = scopes.filterNot { it.id == record.id }
                    if (selectedScopeId == record.id) selectedScopeId = null
                    storeFailure = false
                }.onFailure { storeFailure = true }
            }, enabled = !busy) { Text("Forget") }
        } }
        if (storeFailure) Text("The scope record could not be saved. Existing records are retained.", color = MaterialTheme.colors.error)

        // ---- Tool ---------------------------------------------------------
        Text("Tool", style = MaterialTheme.typography.h6)
        Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            StrongStools.all.chunked(3).forEach { group -> Column {
                group.forEach { item -> TextButton({ selectedToolId = item.id; failure = null; output = null }, enabled = !busy) {
                    Text((if (selectedToolId == item.id) "• " else "") + item.title)
                } }
            } }
        }
        Surface(elevation = 1.dp) { Column(Modifier.fillMaxWidth().padding(12.dp)) {
            Text(tool.title, style = MaterialTheme.typography.h6); Text(tool.purpose, style = MaterialTheme.typography.body2)
            Text("Needs: ${when (tool.inputKind) { StrongStoolInputKind.NOTES -> "notes, logs or observations"; StrongStoolInputKind.FILE -> "a file you select"; StrongStoolInputKind.VALUE -> "a value such as a host or configuration excerpt" }}",
                style = MaterialTheme.typography.caption)
            Text(if (tool.id in StrongStools.scopeRequired) "Requires an approved scope." else "Does not require an approved scope.",
                style = MaterialTheme.typography.caption)
        } }

        // ---- Material -----------------------------------------------------
        Text("Material", style = MaterialTheme.typography.h6)
        OutlinedTextField(material, { material = it.take(131072) }, label = { Text("Evidence, notes, configuration or logs") },
            modifier = Modifier.fillMaxWidth().height(220.dp), textStyle = MaterialTheme.typography.body2.copy(fontFamily = FontFamily.Monospace))
        Row {
            TextButton({
                val picker = JFileChooser().apply { dialogTitle = "Choose material to analyse" }
                if (picker.showOpenDialog(null) == JFileChooser.APPROVE_OPTION) {
                    val path = picker.selectedFile.toPath()
                    runCatching {
                        require(java.nio.file.Files.isRegularFile(path))
                        require(java.nio.file.Files.size(path) <= 4L * 1024 * 1024)
                        java.nio.file.Files.readString(path)
                    }.onSuccess { material = it.take(131072) }
                        .onFailure { failure = "The file could not be read as UTF-8 text within 4 MiB." }
                }
            }, enabled = !busy) { Text("Load material from file") }
            TextButton({ material = ""; output = null; failure = null }, enabled = !busy) { Text("Clear") }
        }

        Row(verticalAlignment = Alignment.CenterVertically) {
            Button({ run() }, enabled = !busy && material.isNotBlank() && tierAvailable) {
                Text(if (busy) "Analysing…" else "Run ${tool.title}")
            }
            if (!tierAvailable) Text(" · model source not ready", style = MaterialTheme.typography.caption)
        }
        if (busy) LinearProgressIndicator(Modifier.fillMaxWidth())

        // ---- Result -------------------------------------------------------
        failure?.let { Text(it, color = MaterialTheme.colors.error) }
        output?.let { text ->
            Surface(elevation = 1.dp) { Column(Modifier.fillMaxWidth().padding(12.dp)) {
                Text("Result", style = MaterialTheme.typography.h6)
                SelectionContainer { Text(text, Modifier.fillMaxWidth(), style = MaterialTheme.typography.body2) }
                Row {
                    TextButton({ clipboard.setText(AnnotatedString(text)) }) { Text("Copy result") }
                    usage?.let { measured ->
                        Text("Output tokens: ${measured.outputTokens ?: "unknown"} · ${measured.tokensPerSecond?.let { "%.2f".format(it) } ?: "unknown"} tokens/s",
                            style = MaterialTheme.typography.caption)
                    }
                }
            } }
        }

        Divider()
        Text("Boundary: StrongStools analyses material you supply. It does not scan, probe or attack a target, and it produces no exploit chain, credential attack or evasion step. Active testing needs a separate authorised environment that Meshlit does not run. Reviewed reference: ${StrongStools.reviewedSource}",
            style = MaterialTheme.typography.caption)
    }
}
