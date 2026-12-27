package me.mementosite.app

import java.io.ByteArrayInputStream
import java.io.File
import javax.xml.XMLConstants
import javax.xml.parsers.DocumentBuilderFactory
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.w3c.dom.Element

/**
 * The app's network security config trusts the system's CAs only and refuses clear text, in debug
 * builds too: one base config, no per-domain config, no debug overrides and no pins (no pinning
 * without a key-rotation plan for the server).
 */
class NetworkSecurityConfigTest {
    @Test
    fun theConfigRefusesCleartextAndUserCas() {
        val config = File(CONFIG_PATH)
        assertTrue("$CONFIG_PATH exists", config.isFile)
        assertEquals("the app's config", emptyList<String>(), problems(config.readBytes()))

        val userCa = SAFE.replace(
            """<certificates src="system"/>""",
            """<certificates src="system"/><certificates src="user"/>""",
        )
        assertTrue(
            "a copy that trusts user CAs is refused",
            problems(userCa.toByteArray()).any { it.contains("src=\"user\"") },
        )
        val cleartext = SAFE.replace(
            """cleartextTrafficPermitted="false"""",
            """cleartextTrafficPermitted="true"""",
        )
        assertTrue(
            "a copy that permits clear text is refused",
            problems(cleartext.toByteArray()).any { it.contains("cleartextTrafficPermitted") },
        )
    }

    @Test
    fun theConfigRefusesDomainDebugAndPinBlocks() {
        assertEquals("the safe copy", emptyList<String>(), problems(SAFE.toByteArray()))
        for (block in listOf("domain-config", "debug-overrides", "pin-set")) {
            val copy = SAFE.replace("</base-config>", "</base-config><$block/>")
            assertTrue(
                "a copy with <$block> is refused",
                problems(copy.toByteArray()).any { it.contains("<$block>") },
            )
        }
    }

    private companion object {
        /** The resource, relative to the module's folder, the unit tests' working folder. */
        const val CONFIG_PATH = "src/main/res/xml/network_security_config.xml"

        /** The form the app's config has, for the refused copies to start from. */
        const val SAFE = """<?xml version="1.0" encoding="utf-8"?>
<network-security-config>
    <base-config cleartextTrafficPermitted="false">
        <trust-anchors>
            <certificates src="system"/>
        </trust-anchors>
    </base-config>
</network-security-config>
"""

        /** Each way [xml] departs from the safe form, empty when it has none. */
        fun problems(xml: ByteArray): List<String> {
            val root = parse(xml)
            val found = mutableListOf<String>()
            if (root.tagName != "network-security-config") found += "the root element"
            for (name in listOf("domain-config", "debug-overrides", "pin-set")) {
                if (root.getElementsByTagName(name).length > 0) found += "<$name>"
            }
            val bases = children(root).filter { it.tagName == "base-config" }
            if (bases.size != 1) found += "one <base-config>"
            for (base in bases) {
                if (base.getAttribute("cleartextTrafficPermitted") != "false") {
                    found += "cleartextTrafficPermitted is not false"
                }
            }
            val anchors = root.getElementsByTagName("certificates")
            val sources = (0 until anchors.length).map {
                (anchors.item(it) as Element).getAttribute("src")
            }
            if (sources.contains("user")) found += "certificates src=\"user\""
            if (sources != listOf("system")) found += "one anchor, src=\"system\""
            return found
        }

        fun parse(xml: ByteArray): Element {
            val factory = DocumentBuilderFactory.newInstance()
            // The resource is the app's own, but a DOCTYPE has no place in it and would let the
            // parser reach for entities.
            factory.setFeature("http://apache.org/xml/features/disallow-doctype-decl", true)
            factory.setFeature(XMLConstants.FEATURE_SECURE_PROCESSING, true)
            return factory.newDocumentBuilder().parse(ByteArrayInputStream(xml)).documentElement
        }

        fun children(element: Element): List<Element> {
            val nodes = element.childNodes
            return (0 until nodes.length).mapNotNull { nodes.item(it) as? Element }
        }
    }
}
