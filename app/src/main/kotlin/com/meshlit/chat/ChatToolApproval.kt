package com.meshlit.chat

import com.meshlit.core.mcp.McpToolRequest
import com.meshlit.core.mcp.McpToolSpec
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.withTimeoutOrNull
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.*
import java.util.UUID

@Serializable enum class ChatApprovalMode(val label:String) {
    ASK("Ask each time"), AUTO_READS("Auto approved reads"), SELECTED_TOOLS("Autopilot · approved tools")
}
internal data class PendingChatToolApproval(val id:String,val tool:String,val arguments:String,val expiresAtMs:Long)

/** First-party classifications only. Tool descriptions and model assertions never grant authority. */
internal fun needsChatToolApproval(mode:ChatApprovalMode,request:McpToolRequest,origin:McpToolSpec.Origin):Boolean {
    if(origin!=McpToolSpec.Origin.BuiltIn || mode==ChatApprovalMode.ASK)return true
    val args=request.arguments as? JsonObject
    // A tap or a typed line that reads like spending money, deleting, sending
    // or granting access always needs the human — even in autopilot, and even
    // inside an app the user has already allowed. This is checked before any
    // mode short-circuit so no mode can wave it through.
    if(request.name=="android_control" && sensitiveAndroidAction(args))return true
    if(mode==ChatApprovalMode.SELECTED_TOOLS)return false
    fun action()=(args?.get("action") as? JsonPrimitive)?.content
    val readOnly=when(request.name) {
        "android_control_status","android_package_status","sms_read","app_search","web_search","crawl_url","vm_status","ssh_nodes","remote_nodes","agent_team_status","cyber_skills_list","cyber_skill_read","peer_chat_read" -> true
        "android_control" -> action()=="snapshot"
        "device_connection" -> action() in setOf("list","request","connect","status")
        "personal_memory" -> action() in setOf("list","read","status")
        "crypto_local" -> (args?.get("operation") as? JsonPrimitive)?.content=="sha256"
        else -> false
    }
    return !readOnly
}

/**
 * True when an `android_control` call reads as a consequential action.
 *
 * The words are the ones the screen actually shows. Matching on whole
 * words keeps "delete" from tripping on unrelated text, and the
 * list is first-party: a tool description or a model's own claim
 * never makes an action safe.
 */
private fun sensitiveAndroidAction(args:JsonObject?):Boolean {
    if(args==null)return false
    fun value(key:String)=(args[key] as? JsonPrimitive)?.content
    val action=value("action")
    if(action=="type") return containsSensitiveTerm(value("text"))
    if(action=="click") {
        val label=listOfNotNull(value("text"),value("description"),value("resource_id"))
            .joinToString(" ")
        return containsSensitiveTerm(label)
    }
    return false
}

/**
 * True when [text] contains one of the sensitive terms as a whole
 * word. The same rule the device-side policy uses, so a tap the
 * device would treat as sensitive is also the tap the chat layer
 * asks about.
 */
private fun containsSensitiveTerm(text:String?):Boolean {
    if(text.isNullOrBlank())return false
    val lower=text.lowercase()
    return com.meshlit.core.cloudmcp.android.AndroidAutomationPermission.SENSITIVE_TERMS
        .any{term->containsWord(lower,term)}
}

private fun containsWord(text:String,term:String):Boolean {
    var from=0
    while(true){
        val at=text.indexOf(term,from)
        if(at<0)return false
        val before=at-1
        val after=at+term.length
        val startsClean=before<0 || !text[before].isLetterOrDigit()
        val endsClean=after>=text.length || !text[after].isLetterOrDigit()
        if(startsClean&&endsClean)return true
        from=at+1
    }
}

/** One ephemeral, exact-argument human decision. Timeout/Stop/restart never imply approval. */
internal class ChatToolApproval(private val timeoutMs:Long=60_000,private val clock:()->Long={System.nanoTime()/1_000_000}) {
    private val mutable=MutableStateFlow<PendingChatToolApproval?>(null)
    val pending=mutable.asStateFlow()
    private var active:Pair<PendingChatToolApproval,CompletableDeferred<Boolean>>?=null
    suspend fun review(mode:ChatApprovalMode,request:McpToolRequest,origin:McpToolSpec.Origin):Boolean {
        if(!needsChatToolApproval(mode,request,origin))return true
        val arguments=request.arguments.toString()
        require(arguments.length<=16_384){"Tool arguments are too large for a reviewed call"}
        val item=PendingChatToolApproval(UUID.randomUUID().toString(),request.name,arguments,clock()+timeoutMs)
        val answer=CompletableDeferred<Boolean>()
        synchronized(this){check(active==null){"Another tool is waiting for review"};active=item to answer;mutable.value=item}
        return try {withTimeoutOrNull(timeoutMs){answer.await()}==true}
        finally {synchronized(this){if(active?.first?.id==item.id){active=null;mutable.value=null}};answer.cancel()}
    }
    @Synchronized fun answer(id:String,allow:Boolean):Boolean {
        val current=active ?: return false
        if(current.first.id!=id || current.second.isCompleted)return false
        return current.second.complete(allow && clock()<current.first.expiresAtMs)
    }
}
