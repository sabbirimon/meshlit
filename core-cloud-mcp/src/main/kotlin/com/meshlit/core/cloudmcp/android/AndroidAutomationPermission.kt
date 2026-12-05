package com.meshlit.core.cloudmcp.android

/**
 * Per-action permission policy for Android in-app automation.
 * Mirrors [com.meshlit.core.cloudmcp.browser.BrowserActionPermission]'s
 * shape so the agent loop emits the same permission-request
 * event regardless of whether the action targets the browser
 * or the device.
 *
 * Decision tree:
 *   1. **Sensitive target** — `app_type` into a password field,
 *      or any tool call into a high-risk package
 *      ([SettingsRepository.androidAutomationHighRiskPackagesFlow]).
 *      Always `Ask` (no allowlist override).
 *   2. **Allowlist hit** — when the [targetPackage] is in
 *      [SettingsRepository.androidAutomationAllowlistFlow], `Allow`.
 *   3. Default — `Ask`.
 *
 * The agent loop emits an [McpEvent.PermissionRequest] for
 * every `Ask` and waits for the user's response. The UI's
 * `AndroidAutomationConfirmDialog` shows the action verb,
 * the target app, and the parameters inline.
 */
class AndroidAutomationPermission(
    private val allowlist: Set<String> = emptySet(),
    private val highRiskPackages: Set<String> = emptySet(),
) {

    enum class Decision { Allow, Ask, Deny }

    /**
     * How much an action deserves to be checked.
     *
     * [ReadOnly] actions change nothing and can be trusted to
     * a package allowlist. [Ordinary] actions are taps and
     * typing into ordinary fields. [Sensitive] actions are the
     * ones a person should always confirm: anything that
     * spends money, deletes, publishes, sends, or touches a
     * password.
     */
    enum class Risk { ReadOnly, Ordinary, Sensitive }

    /**
     * Evaluate [request] against the policy. Returns the
     * decision; the agent loop surfaces `Ask` to the user.
     */
    fun evaluate(request: AutomationRequest): Decision {
        // 1. Sensitive targets.
        if (request is AutomationRequest.TypeRequest && request.isPasswordField) {
            return Decision.Ask
        }
        if (request.targetPackage in highRiskPackages) {
            return Decision.Ask
        }
        // 2. Allowlist hit — but only for actions that cannot
        //    lose anything on their own. A sensitive action in an
        //    allowed app still needs the human, because the
        //    allowlist says "you may drive this app", not "you
        //    may spend money in it".
        if (request.targetPackage in allowlist) {
            return if (risk(request) == Risk.Sensitive) Decision.Ask else Decision.Allow
        }
        // 3. Default — confirm.
        return Decision.Ask
    }

    /**
     * Classify an action by what it could do to the user, not
     * by which app it happens in.
     *
     * The classification is deliberately conservative: it reads
     * the words on the screen and the kind of action, and when
     * in doubt treats the action as sensitive.
     */
    fun risk(request: AutomationRequest): Risk = when (request) {
        is AutomationRequest.ListApps,
        is AutomationRequest.Snapshot,
        is AutomationRequest.ScreenshotRequest,
        is AutomationRequest.WaitForRequest -> Risk.ReadOnly

        is AutomationRequest.TypeRequest ->
            if (request.isPasswordField || sensitiveWords(request.text)) Risk.Sensitive else Risk.Ordinary

        is AutomationRequest.ClickRequest ->
            if (sensitiveWords(request.text) ||
                sensitiveWords(request.contentDescription) ||
                sensitiveWords(request.resourceId)
            ) Risk.Sensitive else Risk.Ordinary

        // Opening an app is harmless. Navigating away is
        // harmless. Neither commits anything.
        is AutomationRequest.OpenApp,
        is AutomationRequest.BackRequest,
        is AutomationRequest.HomeRequest -> Risk.Ordinary
    }

    /**
     * Words that mark an action as one a person should
     * approve even inside an app the user has already allowed.
     *
     * Matching is on word boundaries, so "delete" does not trip
     * on "undeleted" or "undelete", and the list covers the
     * everyday ways a phone can spend money or destroy
     * something.
     */
    private fun sensitiveWords(text: String?): Boolean {
        if (text.isNullOrBlank()) return false
        val lower = text.lowercase()
        return SENSITIVE_TERMS.any { term -> containsWord(lower, term) }
    }

    /**
     * True when [term] appears in [text] as a whole word, with
     * word boundaries defined by anything that is not a letter
     * or a digit. A term with a space in it ("place order")
     * matches the same way, because the space is part of the
     * term rather than a boundary.
     */
    private fun containsWord(text: String, term: String): Boolean {
        var from = 0
        while (true) {
            val at = text.indexOf(term, from)
            if (at < 0) return false
            val before = at - 1
            val after = at + term.length
            val startsClean = before < 0 || !isWordChar(text[before])
            val endsClean = after >= text.length || !isWordChar(text[after])
            if (startsClean && endsClean) return true
            from = at + 1
        }
    }

    private fun isWordChar(c: Char) = c.isLetterOrDigit()

    companion object {
        /**
         * Terms that make an action sensitive. Kept in one place
         * so the policy is auditable rather than scattered
         * through the UI.
         */
        val SENSITIVE_TERMS: List<String> = listOf(
            // spending money
            "pay", "payment", "purchase", "buy", "checkout", "subscribe", "subscription",
            "donate", "transfer", "withdraw", "top up", "topup", "wallet",
            // destroying things
            "delete", "remove", "erase", "wipe", "uninstall", "clear all", "reset",
            // publishing or sending
            "send", "share", "post", "publish", "confirm order", "place order", "submit order",
            "buy now", "sign up", "subscribe now",
            // security and access
            "password", "passcode", "otp", "2fa", "verification code", "two-factor",
            "grant", "revoke", "allow access", "authorize", "authorise",
            "install", "uninstall app", "disable", "enable",
            // irreversible commitments
            "agree", "accept terms", "confirm purchase", "confirm payment", "place bid",
        )
    }
}