package com.meshlit.qualification

import android.os.SystemClock
import android.webkit.WebView
import androidx.activity.ComponentActivity
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.core.view.allViews
import com.meshlit.ui.modern.TaskSandboxScreen
import org.json.JSONObject
import org.json.JSONTokener
import org.junit.Assert.*
import org.junit.Rule
import org.junit.Test
import java.util.concurrent.ArrayBlockingQueue
import java.util.concurrent.TimeUnit

class TaskSandboxTest {
    @get:Rule val compose = createAndroidComposeRule<ComponentActivity>()

    @Test fun bundledGuestRunsNumericTaskOffline() {
        compose.setContent { TaskSandboxScreen {} }
        lateinit var web: WebView
        compose.runOnIdle {
            web = compose.activity.window.decorView.allViews.filterIsInstance<WebView>().single()
            assertTrue(web.settings.blockNetworkLoads)
            assertFalse(web.settings.allowFileAccess)
            assertFalse(web.settings.allowContentAccess)
        }
        fun eval(source: String): String {
            val response = ArrayBlockingQueue<String>(1)
            compose.activity.runOnUiThread { web.evaluateJavascript(source) { response.offer(it ?: "null") } }
            return requireNotNull(response.poll(8, TimeUnit.SECONDS))
        }
        compose.waitUntil(30000) { eval("typeof document.getElementById('run')?.onclick==='function' && typeof MeshlitTaskSandbox==='object'") == "true" }
        eval("document.getElementById('task').value='numeric-stats';document.getElementById('data').value='[3,5,7]';document.getElementById('run').click()")
        var answer = ""
        val deadline = SystemClock.elapsedRealtime() + 30000
        while (SystemClock.elapsedRealtime() < deadline) {
            answer = JSONTokener(eval("document.getElementById('result').textContent")).nextValue().toString()
            if (answer.isNotEmpty() && answer != "Running…") break
            SystemClock.sleep(100)
        }
        assertTrue("Expected a numerical receipt, got: $answer", answer.startsWith("{"))
        val result = JSONObject(answer)
        assertEquals(3, result.getInt("count"))
        assertEquals(5.0, result.getDouble("median"), 0.000001)
        println("MESHLIT_TASK_SANDBOX count=3 median=5 networkBlocked=true")
    }
}
