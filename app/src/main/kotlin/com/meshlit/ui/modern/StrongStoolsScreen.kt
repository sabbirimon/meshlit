package com.meshlit.ui.modern

import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.meshlit.artex.ArtexAction
import com.meshlit.artex.ArtexCompanion
import com.meshlit.artex.ArtexSessionStore
import com.meshlit.artex.ArtexTask
import com.meshlit.workspace.ArtexFindingSet
import com.meshlit.workspace.artexReviewMaterial
import com.meshlit.chat.qwen3AnswerText
import com.meshlit.chat.qwen3ChatPrompt
import com.meshlit.chat.usesChatMlPrompt
import com.meshlit.core.common.MeshlitResult
import com.meshlit.core.inference.CoordinatorState
import com.meshlit.core.inference.InferenceCoordinator
import com.meshlit.core.inference.InferenceRequest
import com.meshlit.di.koinInject
import com.meshlit.workspace.*
import kotlinx.coroutines.*

/**
 * The StrongStools screen.
 *
 * StrongStools is a local-first defensive toolbox. It has no account, no login
 * and no setup: the operator supplies material, records their own scope, and
 * the tool reports what the evidence supports.
 *
 * The screen also carries the ARTEX companion, because ARTEX is the one part
 * of the security surface that reaches an external platform. It is a separate
 * operator-run service, and signing in to it is explicit.
 */
@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable fun StrongStoolsScreen(back: () -> Unit) {
    val artexStore = koinInject<ArtexSessionStore>()
    val scopeStore = koinInject<com.meshlit.cyber.StrongStoolScopeStore>()
    val coordinator = koinInject<InferenceCoordinator>()
    val coordinatorState by coordinator.state.collectAsStateWithLifecycle()
    val scope = rememberCoroutineScope()

    var selectedToolId by remember { mutableStateOf(StrongStools.all.first().id) }
    var scopeTarget by remember { mutableStateOf("") }
    var scopeAuthorization by remember { mutableStateOf("") }
    var scopeId by remember { mutableStateOf<String?>(null) }
    var material by remember { mutableStateOf("") }
    var output by remember { mutableStateOf("") }
    var failure by remember { mutableStateOf("") }
    var busy by remember { mutableStateOf(false) }
    var runJob by remember { mutableStateOf<Job?>(null) }

    var artexBase by remember { mutableStateOf(artexStore.baseUrl) }
    var artexPassword by remember { mutableStateOf("") }
    var artexTasks by remember { mutableStateOf(emptyList<ArtexTask>()) }
    var artexStatus by remember { mutableStateOf("") }
    var artexMessage by remember { mutableStateOf("") }
    var artexFindings by remember { mutableStateOf(ArtexFindingSet()) }
    var artexSelectedIds by remember { mutableStateOf(emptySet<String>()) }
    var artexTaskId by remember { mutableStateOf(artexStore.activeTaskId) }
    var artexReview by remember { mutableStateOf("") }
    var artexReviewFailure by remember { mutableStateOf("") }

    val tool = StrongStools.find(selectedToolId) ?: StrongStools.all.first()
    val loadedModel = coordinator.loadedModel()
    val modelReady = coordinatorState is CoordinatorState.Ready && loadedModel != null

    DisposableEffect(Unit) {
        onDispose {
            if (busy) { runJob?.cancel(); coordinator.cancel() }
        }
    }

    Scaffold(topBar = {
        TopAppBar(title = { Text(StrongStools.displayName) }, navigationIcon = { TextButton(onClick = back) { Text("Back") } })
    }) { padding ->
        LazyColumn(
            Modifier.fillMaxSize().padding(padding),
            contentPadding = PaddingValues(16.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            item {
                Text(
                    "A local-first defensive toolbox. There is no account, no login and no setup: everything runs on this device against material you supply. Each tool analyses what you give it and reports only what that evidence supports.",
                    style = MaterialTheme.typography.bodyMedium,
                )
            }
            item {
                Text(
                    if (modelReady) "Model: ${loadedModel!!.modelName} · running on this device. The material does not leave it."
                    else "No model is loaded. Load one in Models, then return here. Nothing is sent anywhere until a local model is ready.",
                    style = MaterialTheme.typography.bodySmall,
                )
            }

            item { Text("Approved scope", style = MaterialTheme.typography.titleMedium) }
            item {
                Text(
                    "A recorded scope is your own statement that you are authorised to work on that target. Meshlit does not verify it. Tools that only read supplied material do not need a scope.",
                    style = MaterialTheme.typography.bodySmall,
                )
            }
            item {
                OutlinedTextField(
                    scopeTarget, { scopeTarget = it.take(2048) },
                    label = { Text("Target you are authorised to test") },
                    modifier = Modifier.fillMaxWidth(),
                    singleLine = true,
                )
            }
            item {
                OutlinedTextField(
                    scopeAuthorization, { scopeAuthorization = it.take(2048) },
                    label = { Text("Basis for your authorisation") },
                    modifier = Modifier.fillMaxWidth(),
                    maxLines = 3,
                )
            }
            item {
                Button(
                    enabled = scopeTarget.isNotBlank() && scopeAuthorization.isNotBlank(),
                    onClick = {
                        val record = runCatching {
                            StrongStoolScope(
                                "scope-${System.currentTimeMillis()}",
                                scopeTarget.trim(),
                                scopeAuthorization.trim(),
                                java.time.LocalDate.now().toString(),
                            )
                        }.getOrElse {
                            failure = it.message ?: "The scope record was rejected."
                            return@Button
                        }
                        scopeStore.record(record)
                        scopeId = record.id
                        failure = ""
                        output = "Scope recorded for ${record.target}. It is your statement, not a verified fact."
                    },
                ) { Text("Record approved scope") }
            }
            scopeId?.let {
                item { Text("Approved scope: $scopeTarget", style = MaterialTheme.typography.bodyMedium) }
            }

            item { Text("Tool", style = MaterialTheme.typography.titleMedium) }
            item {
                FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    StrongStools.all.forEach { item ->
                        FilterChip(
                            selectedToolId == item.id, { selectedToolId = item.id },
                            label = { Text(item.title) },
                        )
                    }
                }
            }
            item {
                Card { Column(Modifier.fillMaxWidth().padding(12.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    Text(tool.title, style = MaterialTheme.typography.titleSmall)
                    Text(tool.purpose, style = MaterialTheme.typography.bodyMedium)
                    Text(
                        if (tool.id in StrongStools.scopeRequired) {
                            "Requires an approved scope."
                        } else {
                            "Does not require an approved scope."
                        },
                        style = MaterialTheme.typography.bodySmall,
                    )
                } }
            }

            item { Text("Material", style = MaterialTheme.typography.titleMedium) }
            item {
                OutlinedTextField(
                    material, { material = it.take(131072) },
                    label = { Text("Evidence, notes, configuration or logs") },
                    modifier = Modifier.fillMaxWidth(),
                    minLines = 4,
                    maxLines = 10,
                )
            }
            item {
                Button(
                    enabled = material.isNotBlank() && !busy && modelReady,
                    onClick = {
                        val scopeRecord = scopeId?.let {
                            StrongStoolScope(it, scopeTarget.trim(), scopeAuthorization.trim(), "today")
                        }
                        val blocked = strongStoolScopeRequirement(tool, scopeRecord)
                        if (blocked != null) { failure = blocked; output = ""; return@Button }
                        val unavailable = strongStoolRunDecision(
                            tool, scopeRecord, material, StrongStoolModelSource.LOCAL,
                        )
                        if (unavailable != null) {
                            failure = when (unavailable) {
                                is StrongStoolOutcome.Unavailable -> unavailable.reason
                                is StrongStoolOutcome.Blocked -> unavailable.reason
                                is StrongStoolOutcome.Analyzed -> ""
                            }
                            output = ""
                            return@Button
                        }
                        val model = coordinator.loadedModel()
                        if (model == null) {
                            failure = "No model is loaded. Load one in Models, then return here."
                            output = ""
                            return@Button
                        }
                        val prompt = StrongStoolPrompt(tool, scopeRecord, material, StrongStoolModelSource.LOCAL)
                        val engine = coordinator.engineTag
                        val chatMl = usesChatMlPrompt(engine, model.modelName)
                        val qwen3 = model.modelName.contains("Qwen3", ignoreCase = true)
                        val request = InferenceRequest(
                            prompt = if (chatMl) {
                                if (qwen3) qwen3ChatPrompt(prompt.systemInstruction(), emptyList(), prompt.userTurn())
                                else com.meshlit.chat.smolLmChatPrompt(prompt.systemInstruction(), emptyList(), prompt.userTurn())
                            } else {
                                prompt.systemInstruction() + "\n\n" + prompt.userTurn()
                            },
                            maxTokens = 2048,
                            temperature = 0.2f,
                            stopSequences = if (chatMl) listOf("<|im_end|>") else emptyList(),
                            expectedModelPath = model.modelPath,
                            onDeviceOnly = true,
                            publishEvents = false,
                            onToken = { token -> output += token },
                        )
                        failure = ""
                        output = ""
                        busy = true
                        runJob = scope.launch {
                            try {
                                val result = withTimeout(180_000) { coordinator.infer(request) }
                                when (result) {
                                    is MeshlitResult.Success -> {
                                        val text = result.value.finalText
                                        // A Qwen3 model may still emit a think block even when the
                                        // template asked for none; strip it before showing it.
                                        output = if (qwen3) qwen3AnswerText(text, text.trimStart().startsWith("<think>", ignoreCase = true)) else text
                                        if (output.isBlank()) failure = "The model returned no text."
                                    }
                                    is MeshlitResult.Failure -> {
                                        failure = "The analysis did not run: ${result.error.tag}"
                                        output = ""
                                    }
                                }
                            } catch (timeout: TimeoutCancellationException) {
                                failure = "The analysis timed out. The local model may still be loading, or the material is too large for it."
                                output = ""
                            } catch (cancelled: CancellationException) {
                                throw cancelled
                            } catch (error: Exception) {
                                failure = error.message ?: "The analysis did not run."
                                output = ""
                            } finally {
                                busy = false
                            }
                        }
                    },
                ) { Text(if (busy) "Analysing…" else "Run ${tool.title}") }
            }
            if (busy) {
                item {
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                        LinearProgressIndicator(Modifier.weight(1f))
                        TextButton(onClick = { runJob?.cancel(); coordinator.cancel() }) { Text("Stop") }
                    }
                }
            }
            if (failure.isNotBlank()) { item { Text(failure, color = MaterialTheme.colorScheme.error) } }
            if (output.isNotBlank()) {
                item { Text(output.take(65536), style = MaterialTheme.typography.bodySmall) }
            }

            item { HorizontalDivider() }
            item { Text("ARTEX companion", style = MaterialTheme.typography.titleMedium) }
            item {
                Text(
                    "ARTEX is an autonomous penetration-testing platform you run yourself. Meshlit talks to your own ARTEX server over its documented API; it does not install ARTEX, copy its code or replace its dashboard. ARTEX keeps its own sandbox, approval gates and tool execution.",
                    style = MaterialTheme.typography.bodyMedium,
                )
            }
            item {
                OutlinedTextField(
                    artexBase, { artexBase = it.take(2048) },
                    label = { Text("ARTEX base address") },
                    modifier = Modifier.fillMaxWidth(),
                    singleLine = true,
                )
            }
            item {
                Text(
                    "ARTEX serves plain HTTP on loopback by default, so http://127.0.0.1:8787 is correct for a local instance. A remote ARTEX must use HTTPS.",
                    style = MaterialTheme.typography.bodySmall,
                )
            }
            item {
                OutlinedTextField(
                    artexPassword, { artexPassword = it.take(512) },
                    label = { Text("ARTEX admin password · not stored") },
                    modifier = Modifier.fillMaxWidth(),
                    visualTransformation = PasswordVisualTransformation(),
                )
            }
            item {
                Button(
                    enabled = !busy && artexBase.isNotBlank() && artexPassword.isNotBlank(),
                    onClick = {
                        busy = true
                        scope.launch {
                            try {
                                val base = ArtexCompanion.parseBase(artexBase.trim())
                                val client = ArtexCompanion(base, "probe")
                                if (!client.initialized()) {
                                    artexStatus = "ARTEX has no admin password yet. Complete ARTEX's own /setup first."
                                    return@launch
                                }
                                val token = client.login(artexPassword)
                                artexStore.signIn(base, token)
                                artexPassword = ""
                                artexStatus = "Signed in to ARTEX at $base."
                            } catch (cancelled: CancellationException) {
                                throw cancelled
                            } catch (error: Exception) {
                                artexStatus = error.message ?: "ARTEX could not be reached or the password was rejected."
                            } finally {
                                busy = false
                            }
                        }
                    },
                ) { Text("Sign in to ARTEX") }
            }
            if (artexStatus.isNotBlank()) { item { Text(artexStatus, style = MaterialTheme.typography.bodyMedium) } }

            item {
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedButton(
                        enabled = !busy && artexStore.connected,
                        onClick = {
                            busy = true
                            scope.launch {
                                try {
                                    val client = ArtexCompanion(artexStore.baseUrl, artexStore.token.orEmpty())
                                    val list = client.tasks()
                                    artexTasks = list.tasks
                                    artexStatus = if (list.tasks.isEmpty()) {
                                        "ARTEX reports no tasks."
                                    } else {
                                        "ARTEX reports ${list.tasks.size} task(s)."
                                    }
                                } catch (cancelled: CancellationException) {
                                    throw cancelled
                                } catch (error: Exception) {
                                    artexStatus = error.message ?: "ARTEX could not be reached."
                                } finally {
                                    busy = false
                                }
                            }
                        },
                    ) { Text("Refresh tasks") }
                    OutlinedButton(
                        enabled = !busy && artexStore.connected,
                        onClick = { artexStore.signOut(); artexTasks = emptyList(); artexStatus = "Signed out of ARTEX." },
                    ) { Text("Sign out") }
                }
            }
            artexTasks.forEach { task ->
                item {
                    Card { Column(Modifier.fillMaxWidth().padding(12.dp)) {
                        Text(task.name.ifBlank { task.id }, style = MaterialTheme.typography.titleSmall)
                        Text("Status ${task.status} · findings ${task.findings.ifBlank { "none reported" }}", style = MaterialTheme.typography.bodySmall)
                        FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                            ArtexAction.entries.forEach { action ->
                                TextButton(
                                    enabled = !busy,
                                    onClick = {
                                        busy = true
                                        scope.launch {
                                            try {
                                                val client = ArtexCompanion(artexStore.baseUrl, artexStore.token.orEmpty())
                                                client.control(task.id, action)
                                                artexStatus = "${action.label} sent for ${task.name.ifBlank { task.id }}."
                                            } catch (cancelled: CancellationException) {
                                                throw cancelled
                                            } catch (error: Exception) {
                                                artexStatus = error.message ?: "ARTEX could not be reached."
                                            } finally {
                                                busy = false
                                            }
                                        }
                                    },
                                ) { Text(action.label) }
                            }
                        }
                    } }
                }
            }
            item {
                OutlinedTextField(
                    artexMessage, { artexMessage = it.take(65536) },
                    label = { Text("Message to the ARTEX agent") },
                    modifier = Modifier.fillMaxWidth(),
                    minLines = 2,
                    maxLines = 6,
                )
            }
            item {
                OutlinedButton(
                    enabled = !busy && artexMessage.isNotBlank() && artexStore.connected,
                    onClick = {
                        val text = artexMessage.trim()
                        artexMessage = ""
                        busy = true
                        scope.launch {
                            try {
                                val client = ArtexCompanion(artexStore.baseUrl, artexStore.token.orEmpty())
                                val outcome = client.send(text)
                                artexStatus = if (outcome.answered) {
                                    outcome.reply.orEmpty()
                                } else {
                                    "ARTEX accepted the message and its agent is working on it. This is not an answer yet."
                                }
                            } catch (cancelled: CancellationException) {
                                throw cancelled
                            } catch (error: Exception) {
                                artexStatus = error.message ?: "ARTEX could not be reached."
                            } finally {
                                busy = false
                            }
                        }
                    },
                ) { Text("Send to ARTEX") }
            }

            item { HorizontalDivider() }
            item { Text("ARTEX findings", style = MaterialTheme.typography.titleMedium) }
            item {
                Text(
                    "Read the findings your own ARTEX instance recorded and review them with the model loaded on this device. Importing a finding runs nothing: ARTEX already did the work, and Meshlit only reads the result.",
                    style = MaterialTheme.typography.bodyMedium,
                )
            }
            item {
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedButton(
                        enabled = !busy && artexStore.connected,
                        onClick = {
                            busy = true
                            scope.launch {
                                try {
                                    val client = ArtexCompanion(artexStore.baseUrl, artexStore.token.orEmpty())
                                    val set = client.findings(artexTaskId)
                                    artexFindings = set
                                    artexSelectedIds = emptySet()
                                    artexReview = ""
                                    artexReviewFailure = ""
                                    artexStatus = if (set.findings.isEmpty()) {
                                        if (set.unreadable > 0) {
                                            "ARTEX returned ${set.unreadable} entry(s) Meshlit could not read, and no readable findings."
                                        } else {
                                            "ARTEX reports no findings for this task."
                                        }
                                    } else {
                                        "Read ${set.findings.size} finding(s) from ARTEX."
                                    }
                                } catch (cancelled: CancellationException) {
                                    throw cancelled
                                } catch (error: Exception) {
                                    artexStatus = error.message ?: "ARTEX could not be reached."
                                } finally {
                                    busy = false
                                }
                            }
                        },
                    ) { Text("Read findings") }
                    OutlinedButton(
                        enabled = !busy && artexFindings.findings.isNotEmpty(),
                        onClick = {
                            artexSelectedIds = artexFindings.findings.map { it.id }.toSet()
                        },
                    ) { Text("Select all") }
                    OutlinedButton(
                        enabled = !busy && artexSelectedIds.isNotEmpty(),
                        onClick = { artexSelectedIds = emptySet() },
                    ) { Text("Clear selection") }
                }
            }
            item {
                Text(
                    if (artexFindings.findings.isEmpty()) {
                        "No findings loaded."
                    } else {
                        "${artexFindings.findings.size} finding(s) read from ${artexFindings.source.ifBlank { "ARTEX" }}." +
                            if (artexFindings.unreadable > 0) " ${artexFindings.unreadable} entry(s) could not be read." else ""
                    },
                    style = MaterialTheme.typography.bodySmall,
                )
            }
            artexFindings.bySeverity().forEach { finding ->
                item {
                    Card { Row(
                        Modifier.fillMaxWidth().padding(12.dp),
                        verticalAlignment = Alignment.Top,
                    ) {
                        Checkbox(
                            checked = finding.id in artexSelectedIds,
                            onCheckedChange = { checked ->
                                artexSelectedIds = if (checked) artexSelectedIds + finding.id else artexSelectedIds - finding.id
                            },
                        )
                        Column(Modifier.weight(1f)) {
                            Text(finding.label, style = MaterialTheme.typography.titleSmall)
                            Text(
                                listOfNotNull(
                                    finding.severity.name.lowercase().takeIf { finding.severity != ArtexSeverity.UNKNOWN },
                                    finding.vulnClass.takeIf { it.isNotBlank() },
                                    finding.status.takeIf { it.isNotBlank() },
                                    finding.verificationStatus.takeIf { it.isNotBlank() },
                                ).joinToString(" · "),
                                style = MaterialTheme.typography.bodySmall,
                            )
                            if (finding.assetLabels.isNotEmpty()) {
                                Text("Assets: ${finding.assetLabels.joinToString(", ")}", style = MaterialTheme.typography.bodySmall)
                            }
                            if (finding.summary.isNotBlank()) {
                                Text(finding.summary.take(600), style = MaterialTheme.typography.bodySmall)
                            }
                        }
                    } }
                }
            }
            item {
                Button(
                    enabled = !busy && artexSelectedIds.isNotEmpty() && modelReady,
                    onClick = {
                        val selected = artexFindings.findings.filter { it.id in artexSelectedIds }
                        val material = artexReviewMaterial(selected)
                        if (material.isBlank()) {
                            artexReviewFailure = "No findings were selected."
                            artexReview = ""
                            return@Button
                        }
                        val model = coordinator.loadedModel()
                        if (model == null) {
                            artexReviewFailure = "No model is loaded. Load one in Models, then return here."
                            artexReview = ""
                            return@Button
                        }
                        val engine = coordinator.engineTag
                        val chatMl = usesChatMlPrompt(engine, model.modelName)
                        val qwen3 = model.modelName.contains("Qwen3", ignoreCase = true)
                        val system = "You are reviewing penetration-test findings recorded by the operator's own ARTEX instance. " +
                            "Each finding includes the evidence ARTEX captured. Report what the evidence supports, what it does not establish, " +
                            "and what the owner of the system should do next. Do not propose or produce exploit code, and do not claim to have " +
                            "tested anything yourself."
                        val request = InferenceRequest(
                            prompt = if (chatMl) {
                                if (qwen3) qwen3ChatPrompt(system, emptyList(), material)
                                else com.meshlit.chat.smolLmChatPrompt(system, emptyList(), material)
                            } else {
                                system + "\n\n" + material
                            },
                            maxTokens = 2048,
                            temperature = 0.2f,
                            stopSequences = if (chatMl) listOf("<|im_end|>") else emptyList(),
                            expectedModelPath = model.modelPath,
                            onDeviceOnly = true,
                            publishEvents = false,
                            onToken = { token -> artexReview += token },
                        )
                        artexReviewFailure = ""
                        artexReview = ""
                        busy = true
                        scope.launch {
                            try {
                                val result = withTimeout(180_000) { coordinator.infer(request) }
                                when (result) {
                                    is MeshlitResult.Success -> {
                                        val text = result.value.finalText
                                        artexReview = if (qwen3) qwen3AnswerText(text, text.trimStart().startsWith("<think>", ignoreCase = true)) else text
                                        if (artexReview.isBlank()) artexReviewFailure = "The model returned no text."
                                    }
                                    is MeshlitResult.Failure -> {
                                        artexReviewFailure = "The review did not run: ${result.error.tag}"
                                        artexReview = ""
                                    }
                                }
                            } catch (timeout: TimeoutCancellationException) {
                                artexReviewFailure = "The review timed out. The local model may still be loading, or the selected findings are too large for it."
                                artexReview = ""
                            } catch (cancelled: CancellationException) {
                                throw cancelled
                            } catch (error: Exception) {
                                artexReviewFailure = error.message ?: "The review did not run."
                                artexReview = ""
                            } finally {
                                busy = false
                            }
                        }
                    },
                ) { Text("Review ${artexSelectedIds.size} finding(s) with the local model") }
            }
            if (artexReviewFailure.isNotBlank()) { item { Text(artexReviewFailure, color = MaterialTheme.colorScheme.error) } }
            if (artexReview.isNotBlank()) {
                item { Text(artexReview.take(65536), style = MaterialTheme.typography.bodySmall) }
            }

            item { HorizontalDivider() }
            item {
                Text(
                    "Boundary: StrongStools analyses material you supply. It does not scan, probe or attack a target, and it produces no exploit chain, credential attack or evasion step. Active testing needs a separate authorised environment that Meshlit does not run.",
                    style = MaterialTheme.typography.bodySmall,
                )
            }
            item {
                Text(
                    "Licence: ARTEX is AGPL-3.0 and is run as a separate service. Meshlit implements ARTEX's API independently and vendors none of its source, dashboard or assets.",
                    style = MaterialTheme.typography.bodySmall,
                )
            }
        }
    }
}
