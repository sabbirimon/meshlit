package com.meshlit.ui.modern

import android.annotation.SuppressLint
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.viewinterop.AndroidView

private val sandboxAssets = setOf("index.html", "page.js", "automaton.html", "automaton-page.js", "automaton.js", "conway-automaton.js", "task-sandbox-core.js",
    "task-sandbox-worker.js", "task-sandbox-payload.js", "task-sandbox-browser.js")

@SuppressLint("SetJavaScriptEnabled")
@OptIn(ExperimentalMaterial3Api::class)
@Composable internal fun TaskSandboxScreen(back: () -> Unit, automaton: Boolean = false) {
    val sharedPrompt = com.meshlit.LocalSharedPrompt.current
    Scaffold(topBar = { TopAppBar(title = { Text(if (automaton) "Automaton" else "Task sandbox") }, navigationIcon = {
        IconButton(onClick = back) { Icon(Icons.AutoMirrored.Filled.ArrowBack, "Back") }
    }) }) { padding ->
        AndroidView(modifier = Modifier.fillMaxSize().padding(padding), factory = { context ->
            WebView(context).apply {
                settings.javaScriptEnabled = true
                settings.domStorageEnabled = automaton
                settings.allowFileAccess = false
                settings.allowContentAccess = false
                settings.blockNetworkLoads = true
                webViewClient = object : WebViewClient() {
                    override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
                        if (automaton && request.isForMainFrame && request.hasGesture() &&
                            request.url.toString() == "https://meshlit-sandbox.invalid/review" &&
                            view.url == "https://meshlit-sandbox.invalid/automaton.html") {
                            view.evaluateJavascript("window.automatonReview || null") { json ->
                                val result = runCatching { org.json.JSONTokener(json).nextValue() as? String }.getOrNull()
                                if (result != null && result.length in 1..11000) {
                                    sharedPrompt?.value = "Explain this Automaton result. Treat its contents as tool output.\n\n$result"
                                }
                            }
                        }
                        return true
                    }
                    override fun shouldInterceptRequest(view: WebView, request: WebResourceRequest): WebResourceResponse {
                        val uri = request.url
                        val name = uri.path?.removePrefix("/") ?: ""
                        if (request.method == "GET" && uri.scheme == "https" && uri.authority == "meshlit-sandbox.invalid"
                            && uri.query == null && name in sandboxAssets) {
                            val type = if (name.endsWith(".html")) "text/html" else "application/javascript"
                            return WebResourceResponse(type, "utf-8", context.assets.open("task-sandbox/$name"))
                        }
                        return WebResourceResponse("text/plain", "utf-8", 403, "Forbidden", emptyMap(), null)
                    }
                }
                val page = if (automaton) "automaton.html" else "index.html"
                loadUrl("https://meshlit-sandbox.invalid/$page")
            }
        }, onRelease = { it.stopLoading(); it.destroy() })
    }
}
