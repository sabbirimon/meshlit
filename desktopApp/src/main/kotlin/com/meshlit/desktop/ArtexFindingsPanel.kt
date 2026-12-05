package com.meshlit.desktop

import androidx.compose.foundation.layout.*
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.rememberScrollState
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
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.nio.file.Files
import java.nio.file.LinkOption
import javax.swing.JFileChooser

/**
 * The ARTEX findings view.
 *
 * It connects to the operator's own ARTEX instance, lists the findings ARTEX
 * recorded, and lets the operator choose which of them a model should review.
 * The selected findings are handed to the model Meshlit is already configured
 * with — a local GGUF, a LAN server, a self-hosted gateway or a paid provider.
 *
 * The boundary is the same one StrongStools keeps: this view reads findings
 * that ARTEX already produced. It does not run a test, re-test a target or
 * attack anything, and importing a finding grants no capability.
 */
@Composable internal fun ArtexFindingsPanel(
    localSession: LocalSession?,
    localModel: String,
    hostEndpoint: HostEndpoint?,
    hostToken: String,
    hostModel: String,
    hostLabel: String,
    hostAllowed: Boolean,
    onRequestHostAccess: () -> Unit,
) {
    val scope = rememberCoroutineScope()
    val clipboard = LocalClipboardManager.current
    val session = remember { ArtexDesktopSession() }

    var base by remember { mutableStateOf(session.baseUrl) }
    var password by remember { mutableStateOf("") }
    var tasks by remember { mutableStateOf(emptyList<ArtexDesktopTask>()) }
    var selectedTaskId by remember { mutableStateOf(session.activeTaskId) }
    var findingSet by remember { mutableStateOf(ArtexFindingSet()) }
    var selectedFindingIds by remember { mutableStateOf(emptySet<String>()) }
    var severityFilter by remember { mutableStateOf("") }
    var statusFilter by remember { mutableStateOf("") }
    var searchText by remember { mutableStateOf("") }
    var tier by remember { mutableStateOf(StrongStoolModelSource.LOCAL) }
    var busy by remember { mutableStateOf(false) }
    var status by remember { mutableStateOf("") }
    var failure by remember { mutableStateOf<String?>(null) }
    var review by remember { mutableStateOf<String?>(null) }
    var usage by remember { mutableStateOf<GenerationUsage?>(null) }

    val localReady = localSession != null && localModel.isNotBlank()
    val hostReady = hostEndpoint != null && hostModel.isNotBlank() && hostAllowed
    val tierAvailable = strongStoolTierReady(tier, localSession, localModel, hostEndpoint, hostModel, hostAllowed)
    val connected = session.connected

    val visibleFindings = remember(findingSet, severityFilter, statusFilter, searchText) {
        findingSet.findings.filter { finding ->
            (severityFilter.isBlank() || finding.severity.name.equals(severityFilter, ignoreCase = true)) &&
                (statusFilter.isBlank() || finding.status.equals(statusFilter, ignoreCase = true)) &&
                (searchText.isBlank() || finding.label.contains(searchText, ignoreCase = true) ||
                    finding.summary.contains(searchText, ignoreCase = true))
        }
    }
    val selectedFindings = remember(findingSet, selectedFindingIds) {
        findingSet.findings.filter { it.id in selectedFindingIds }
    }

    fun signIn() {
        if (busy) return
        busy = true; failure = null; status = ""
        scope.launch {
            try {
                val baseAddress = ArtexDesktopClient.parseBase(base.trim())
                val client = ArtexDesktopClient(baseAddress, "probe")
                if (!client.initialized()) {
                    status = "ARTEX has no admin password yet. Complete ARTEX's own /setup first."
                } else {
                    val token = client.login(password)
                    session.signIn(baseAddress, token)
                    password = ""
                    status = "Signed in to ARTEX at $baseAddress."
                }
            } catch (cancelled: CancellationException) { throw cancelled }
            catch (e: Exception) {
                failure = e.message ?: "ARTEX could not be reached or the password was rejected."
            } finally { busy = false }
        }
    }

    fun loadTasks() {
        if (busy) return
        busy = true; failure = null
        scope.launch {
            try {
                val client = ArtexDesktopClient(session.baseUrl, session.token.orEmpty())
                tasks = client.tasks()
                status = if (tasks.isEmpty()) "ARTEX reports no tasks." else "ARTEX reports ${tasks.size} task(s)."
            } catch (cancelled: CancellationException) { throw cancelled }
            catch (e: Exception) { failure = e.message ?: "ARTEX could not be reached." }
            finally { busy = false }
        }
    }

    fun loadFindings() {
        if (busy) return
        busy = true; failure = null
        scope.launch {
            try {
                val client = ArtexDesktopClient(session.baseUrl, session.token.orEmpty())
                val set = client.findings(
                    taskId = selectedTaskId,
                    severity = severityFilter.lowercase(),
                    status = statusFilter.lowercase(),
                    query = searchText.trim(),
                )
                findingSet = set
                selectedFindingIds = emptySet()
                status = when {
                    set.findings.isEmpty() -> "ARTEX reports no findings for this selection."
                    set.unreadable > 0 -> "Read ${set.findings.size} finding(s); ${set.unreadable} entry/entries could not be read."
                    else -> "Read ${set.findings.size} finding(s)."
                }
            } catch (cancelled: CancellationException) { throw cancelled }
            catch (e: Exception) { failure = e.message ?: "ARTEX could not be reached." }
            finally { busy = false }
        }
    }

    fun importFile() {
        val picker = JFileChooser().apply { dialogTitle = "Choose an exported ARTEX findings file" }
        if (picker.showOpenDialog(null) != JFileChooser.APPROVE_OPTION) return
        val path = picker.selectedFile.toPath()
        val result = runCatching {
            require(Files.isRegularFile(path, LinkOption.NOFOLLOW_LINKS))
            require(Files.size(path) <= 8L * 1024 * 1024)
            com.meshlit.workspace.ArtexFindingParser.parse(
                Files.readString(path), source = path.fileName.toString(),
            )
        }.getOrElse {
            failure = "The file could not be read as ARTEX findings JSON within 8 MiB."
            return
        }
        findingSet = result
        selectedFindingIds = emptySet()
        failure = null
        status = if (result.findings.isEmpty()) {
            "No findings could be read from that file."
        } else {
            "Read ${result.findings.size} finding(s) from ${path.fileName}."
        }
    }

    fun reviewSelected() {
        if (busy) return
        if (selectedFindings.isEmpty()) { failure = "Select at least one finding to review."; return }
        val target = strongStoolTier(
            tier, localSession, localModel, hostEndpoint, hostToken, hostModel, hostLabel, hostAllowed,
        )
        if (target == null) {
            failure = when (tier) {
                StrongStoolModelSource.LOCAL -> "No local model is loaded. Load one in Models, then return here."
                else -> "No authorised host is selected. Choose a host in Settings, allow requests for this session, then return here."
            }
            return
        }
        val material = artexReviewMaterial(selectedFindings)
        val system = "You are reviewing penetration-test findings recorded by the operator's own ARTEX instance. " +
            "Each finding includes the evidence ARTEX captured. Report what the evidence supports, what it does not establish, " +
            "and what the owner of the system should do next. Do not propose or produce exploit code, and do not claim to have tested anything."
        busy = true; failure = null; review = null
        scope.launch {
            try {
                val reply = StringBuilder()
                val result = withContext(Dispatchers.IO) {
                    when (target) {
                        is StrongStoolTier.Local -> HostClient(target.session.endpoint, target.session.token).use {
                            it.generateConfigured(target.model, listOf(ChatTurn("user", material)),
                                GenerationBudget(2048), system) { chunk -> reply.append(chunk) }
                        }
                        is StrongStoolTier.Host -> HostClient(target.endpoint, target.token).use {
                            it.generateConfigured(target.model, listOf(ChatTurn("user", material)),
                                GenerationBudget(2048), system) { chunk -> reply.append(chunk) }
                        }
                        is StrongStoolTier.Cloud -> HostClient(target.endpoint, target.token).use {
                            it.generateConfigured(target.model, listOf(ChatTurn("user", material)),
                                GenerationBudget(2048), system) { chunk -> reply.append(chunk) }
                        }
                    }
                }
                if (reply.isBlank()) { failure = "The model returned no text." }
                else { review = reply.toString(); usage = result }
            } catch (cancelled: CancellationException) { throw cancelled }
            catch (e: Exception) {
                failure = "The review did not complete. The host may be unreachable, unauthenticated or out of context."
            } finally { busy = false }
        }
    }

    Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Text("ARTEX findings", style = MaterialTheme.typography.h5)
        Text("ARTEX is a self-hosted penetration-testing platform that you run. Meshlit talks to your own ARTEX server over its documented API; it does not install ARTEX, copy its code or replace its dashboard. ARTEX keeps its own sandbox, approval gates and tool execution.",
            style = MaterialTheme.typography.body2)

        // ---- Connection ---------------------------------------------------
        Text("ARTEX connection", style = MaterialTheme.typography.h6)
        OutlinedTextField(base, { base = it.take(2048) }, label = { Text("ARTEX base address") },
            modifier = Modifier.fillMaxWidth(), singleLine = true)
        Text("ARTEX serves plain HTTP on loopback by default, so http://127.0.0.1:8787 is correct for a local instance. A remote ARTEX must use HTTPS.",
            style = MaterialTheme.typography.caption)
        if (!connected) {
            OutlinedTextField(password, { password = it.take(512) }, label = { Text("ARTEX admin password · not stored") },
                modifier = Modifier.fillMaxWidth(), singleLine = true, visualTransformation = PasswordVisualTransformation())
            Row {
                Button({ signIn() }, enabled = !busy && base.isNotBlank() && password.isNotBlank()) {
                    Text(if (busy) "Signing in…" else "Sign in to ARTEX")
                }
            }
        } else {
            Row {
                Text("Signed in to ${session.baseUrl}", style = MaterialTheme.typography.body2)
                TextButton({ session.signOut(); tasks = emptyList(); findingSet = ArtexFindingSet(); selectedFindingIds = emptySet(); status = "Signed out of ARTEX." },
                    enabled = !busy) { Text("Sign out") }
            }
        }
        status.takeIf { it.isNotBlank() }?.let { Text(it, style = MaterialTheme.typography.body2) }

        // ---- Tasks --------------------------------------------------------
        if (connected) {
            Text("ARTEX task", style = MaterialTheme.typography.h6)
            Row {
                TextButton({ loadTasks() }, enabled = !busy) { Text("Load tasks") }
                TextButton({ importFile() }, enabled = !busy) { Text("Import findings file") }
            }
            if (tasks.isNotEmpty()) {
                Column {
                    tasks.forEach { task ->
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            RadioButton(selectedTaskId == task.id, {
                                selectedTaskId = task.id
                                session.selectTask(task.id)
                            })
                            Text("${task.label} · ${task.status}" +
                                if (task.findingSummary.isNotBlank()) " · ${task.findingSummary}" else "",
                                style = MaterialTheme.typography.body2)
                        }
                    }
                }
                Text("Leave no task selected to read the global findings list.", style = MaterialTheme.typography.caption)
            }

            // ---- Filters ---------------------------------------------------
            Text("Filters", style = MaterialTheme.typography.h6)
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlinedTextField(searchText, { searchText = it.take(200) }, label = { Text("Search findings") },
                    modifier = Modifier.weight(1f), singleLine = true)
                OutlinedTextField(statusFilter, { statusFilter = it.take(64) }, label = { Text("Status") },
                    modifier = Modifier.width(180.dp), singleLine = true)
            }
            Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                TextButton({ severityFilter = if (severityFilter.isBlank()) "critical" else if (severityFilter == "critical") "high" else if (severityFilter == "high") "medium" else if (severityFilter == "medium") "low" else "" },
                    enabled = !busy) { Text("Severity: ${severityFilter.ifBlank { "any" }}") }
                TextButton({ loadFindings() }, enabled = !busy) { Text(if (busy) "Reading…" else "Read findings") }
                TextButton({ severityFilter = ""; statusFilter = ""; searchText = "" }, enabled = !busy) { Text("Clear filters") }
            }

            // ---- Findings --------------------------------------------------
            if (findingSet.findings.isNotEmpty()) {
                Text("Findings (${visibleFindings.size} shown, ${selectedFindingIds.size} selected)",
                    style = MaterialTheme.typography.h6)
                Row {
                    TextButton({
                        selectedFindingIds = visibleFindings.map { it.id }.toSet()
                    }, enabled = !busy && visibleFindings.isNotEmpty()) { Text("Select all shown") }
                    TextButton({ selectedFindingIds = emptySet() }, enabled = !busy) { Text("Clear selection") }
                }
                Column(Modifier.verticalScroll(rememberScrollState()).heightIn(max = 340.dp)) {
                    visibleFindings.forEach { finding ->
                        FindingRow(finding, finding.id in selectedFindingIds, enabled = !busy) {
                            selectedFindingIds = if (finding.id in selectedFindingIds) {
                                selectedFindingIds - finding.id
                            } else {
                                selectedFindingIds + finding.id
                            }
                        }
                    }
                }
            }

            // ---- Model source ---------------------------------------------
            Text("Review with", style = MaterialTheme.typography.h6)
            Row {
                StrongStoolModelSource.entries.forEach { source ->
                    TextButton({ tier = source; failure = null; review = null }, enabled = !busy) {
                        Text((if (tier == source) "• " else "") + source.name.lowercase().replace('_', ' '))
                    }
                }
            }
            Text(
                when (tier) {
                    StrongStoolModelSource.LOCAL -> "The review runs on the local model in this machine. The findings never leave it."
                    StrongStoolModelSource.LAN_CLUSTER -> "The review runs on your LAN server. The findings go to your own network."
                    StrongStoolModelSource.SELF_HOSTED_GATEWAY -> "The review runs on your own OpenAI-compatible gateway."
                    StrongStoolModelSource.CLOUD_PAID -> "The review runs on a paid provider. The findings are sent to a third party under their policy."
                },
                style = MaterialTheme.typography.caption,
            )
            Row(verticalAlignment = Alignment.CenterVertically) {
                Button({ reviewSelected() }, enabled = !busy && selectedFindings.isNotEmpty() && tierAvailable) {
                    Text(if (busy) "Reviewing…" else "Review ${selectedFindings.size} finding(s)")
                }
                if (!tierAvailable) Text(" · model source not ready", style = MaterialTheme.typography.caption)
                if (!localReady && tier == StrongStoolModelSource.LOCAL) {
                    TextButton(onRequestHostAccess, enabled = !busy) { Text("Open host settings") }
                }
            }
            if (busy) LinearProgressIndicator(Modifier.fillMaxWidth())
            failure?.let { Text(it, color = MaterialTheme.colors.error) }

            review?.let { text ->
                Surface(elevation = 1.dp) { Column(Modifier.fillMaxWidth().padding(12.dp)) {
                    Text("Review", style = MaterialTheme.typography.h6)
                    SelectionContainer { Text(text, Modifier.fillMaxWidth(), style = MaterialTheme.typography.body2) }
                    Row {
                        TextButton({ clipboard.setText(AnnotatedString(text)) }) { Text("Copy review") }
                        usage?.let { measured ->
                            Text("Output tokens: ${measured.outputTokens ?: "unknown"} · ${measured.tokensPerSecond?.let { "%.2f".format(it) } ?: "unknown"} tokens/s",
                                style = MaterialTheme.typography.caption)
                        }
                    }
                } }
            }
        }

        Divider()
        Text("Boundary: this view reads findings ARTEX already recorded. It does not run a test, re-test a target or attack anything, and a finding grants no capability. ARTEX is AGPL-3.0 and runs as a separate service; Meshlit implements its API independently and vendors none of its source, dashboard or assets.",
            style = MaterialTheme.typography.caption)
    }
}

/** One finding, with its severity, status and a short summary. */
@Composable private fun FindingRow(finding: ArtexFinding, selected: Boolean, enabled: Boolean, onToggle: () -> Unit) {
    Surface(elevation = if (selected) 3.dp else 1.dp) {
        Row(Modifier.fillMaxWidth().padding(8.dp), verticalAlignment = Alignment.Top) {
            Checkbox(selected, { onToggle() }, enabled = enabled)
            Column(Modifier.weight(1f)) {
                Text(
                    "${finding.severity.name} · ${finding.label}" +
                        if (finding.status.isNotBlank()) " · ${finding.status}" else "",
                    style = MaterialTheme.typography.body2,
                )
                if (finding.assetLabels.isNotEmpty()) {
                    Text(finding.assetLabels.joinToString(", "), style = MaterialTheme.typography.caption)
                }
                if (finding.summary.isNotBlank()) {
                    Text(finding.summary.take(400), style = MaterialTheme.typography.caption, fontFamily = FontFamily.Monospace)
                }
            }
        }
    }
}
