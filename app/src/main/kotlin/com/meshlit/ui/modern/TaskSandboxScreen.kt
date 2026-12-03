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

private val sandboxAssets = setOf("index.html", "page.js", "task-sandbox-core.js",
    "task-sandbox-worker.js", "task-sandbox-payload.js", "task-sandbox-browser.js")

@SuppressLint("SetJavaScriptEnabled")
@OptIn(ExperimentalMaterial3Api::class)
@Composable internal fun TaskSandboxScreen(back: () -> Unit) {
    Scaffold(topBar = { TopAppBar(title = { Text("Task sandbox") }, navigationIcon = {
        IconButton(onClick = back) { Icon(Icons.AutoMirrored.Filled.ArrowBack, "Back") }
    }) }) { padding ->
        AndroidView(modifier = Modifier.fillMaxSize().padding(padding), factory = { context ->
            WebView(context).apply {
                settings.javaScriptEnabled = true
                settings.allowFileAccess = false
                settings.allowContentAccess = false
                settings.blockNetworkLoads = true
                webViewClient = object : WebViewClient() {
                    override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest) = true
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
                loadUrl("https://meshlit-sandbox.invalid/index.html")
            }
        }, onRelease = { it.stopLoading(); it.destroy() })
    }
}
