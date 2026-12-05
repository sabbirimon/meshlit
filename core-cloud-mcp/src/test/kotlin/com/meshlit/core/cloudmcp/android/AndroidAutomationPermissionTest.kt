package com.meshlit.core.cloudmcp.android

import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * Tests for [AndroidAutomationPermission] — verifies the
 * allowlist, sensitive-target, and high-risk policy paths.
 */
class AndroidAutomationPermissionTest {

    @Test
    fun allowlist_hit_returns_allow() {
        val policy = AndroidAutomationPermission(allowlist = setOf("com.google.android.gm"))
        val req = AutomationRequest.Snapshot("com.google.android.gm")
        assertEquals(AndroidAutomationPermission.Decision.Allow, policy.evaluate(req))
    }

    @Test
    fun password_field_always_returns_ask_even_when_allowlisted() {
        val policy = AndroidAutomationPermission(
            allowlist = setOf("com.google.android.gm"),
            highRiskPackages = emptySet(),
        )
        val req = AutomationRequest.TypeRequest(
            targetPackage = "com.google.android.gm",
            text = "secret",
            isPasswordField = true,
        )
        assertEquals(AndroidAutomationPermission.Decision.Ask, policy.evaluate(req))
    }

    @Test
    fun high_risk_package_returns_ask_even_when_allowlisted() {
        val policy = AndroidAutomationPermission(
            allowlist = setOf("com.android.settings"),
            highRiskPackages = setOf("com.android.settings"),
        )
        val req = AutomationRequest.Snapshot("com.android.settings")
        assertEquals(AndroidAutomationPermission.Decision.Ask, policy.evaluate(req))
    }

    @Test
    fun unknown_package_defaults_to_ask() {
        val policy = AndroidAutomationPermission()
        val req = AutomationRequest.Snapshot("com.example.unknown")
        assertEquals(AndroidAutomationPermission.Decision.Ask, policy.evaluate(req))
    }

    @Test
    fun click_into_allowlisted_app_returns_allow() {
        val policy = AndroidAutomationPermission(allowlist = setOf("com.google.android.gm"))
        val req = AutomationRequest.ClickRequest(
            targetPackage = "com.google.android.gm",
            text = "Archive",
        )
        assertEquals(AndroidAutomationPermission.Decision.Allow, policy.evaluate(req))
    }

    @Test
    fun type_into_allowlisted_app_returns_allow_when_not_password() {
        val policy = AndroidAutomationPermission(allowlist = setOf("com.google.android.gm"))
        val req = AutomationRequest.TypeRequest(
            targetPackage = "com.google.android.gm",
            text = "hello",
            isPasswordField = false,
        )
        assertEquals(AndroidAutomationPermission.Decision.Allow, policy.evaluate(req))
    }

    @Test
    fun reading_is_never_sensitive() {
        val policy = AndroidAutomationPermission()
        assertEquals(
            AndroidAutomationPermission.Risk.ReadOnly,
            policy.risk(AutomationRequest.Snapshot("com.example.app")),
        )
        assertEquals(
            AndroidAutomationPermission.Risk.ReadOnly,
            policy.risk(AutomationRequest.ListApps("com.example.app", null, false)),
        )
    }

    @Test
    fun ordinary_tap_is_not_sensitive() {
        val policy = AndroidAutomationPermission()
        assertEquals(
            AndroidAutomationPermission.Risk.Ordinary,
            policy.risk(AutomationRequest.ClickRequest("com.example.app", text = "Archive")),
        )
    }

    @Test
    fun spending_a_tap_is_sensitive() {
        val policy = AndroidAutomationPermission()
        val req = AutomationRequest.ClickRequest("com.example.app", text = "Pay now")
        assertEquals(AndroidAutomationPermission.Risk.Sensitive, policy.risk(req))
    }

    @Test
    fun deleting_is_sensitive() {
        val policy = AndroidAutomationPermission()
        val req = AutomationRequest.ClickRequest("com.example.app", contentDescription = "Delete draft")
        assertEquals(AndroidAutomationPermission.Risk.Sensitive, policy.risk(req))
    }

    @Test
    fun sending_is_sensitive() {
        val policy = AndroidAutomationPermission()
        val req = AutomationRequest.ClickRequest("com.example.app", text = "Send message")
        assertEquals(AndroidAutomationPermission.Risk.Sensitive, policy.risk(req))
    }

    @Test
    fun typing_a_password_is_sensitive() {
        val policy = AndroidAutomationPermission()
        val req = AutomationRequest.TypeRequest("com.example.app", "my password is hunter2")
        assertEquals(AndroidAutomationPermission.Risk.Sensitive, policy.risk(req))
    }

    @Test
    fun a_sensitive_tap_still_needs_the_human_inside_an_allowed_app() {
        val policy = AndroidAutomationPermission(allowlist = setOf("com.example.shop"))
        val req = AutomationRequest.ClickRequest("com.example.shop", text = "Purchase")
        assertEquals(AndroidAutomationPermission.Risk.Sensitive, policy.risk(req))
        assertEquals(AndroidAutomationPermission.Decision.Ask, policy.evaluate(req))
    }

    @Test
    fun an_ordinary_tap_runs_unattended_inside_an_allowed_app() {
        val policy = AndroidAutomationPermission(allowlist = setOf("com.example.shop"))
        val req = AutomationRequest.ClickRequest("com.example.shop", text = "Add to basket")
        assertEquals(AndroidAutomationPermission.Decision.Allow, policy.evaluate(req))
    }

    @Test
    fun sensitive_terms_do_not_match_inside_longer_words() {
        val policy = AndroidAutomationPermission()
        val req = AutomationRequest.ClickRequest("com.example.app", text = "Undeleted items")
        assertEquals(AndroidAutomationPermission.Risk.Ordinary, policy.risk(req))
    }
}