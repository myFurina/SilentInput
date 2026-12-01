package com.silentinput.app.model

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File

class StringsXmlCompletenessTest {

    private val placeholderRegex = Regex("""%\d+\$[sd]""")

    private val optionalBlankKeys = setOf(
        "dark_mode_subtitle",
        "inline_trackpad_subtitle",
        "ime_switch_subtitle",
        "show_snippets_subtitle",
        "help_entry_subtitle"
    )

    @Test
    fun `all five strings xml files share identical keys and placeholders`() {
        val resDir = XmlStringResolver.findResDir()
        val folders = listOf("values", "values-zh-rCN", "values-zh-rTW", "values-b+zh+Hant", "values-pl")
        val baseMap = XmlStringResolver.parseStringsXml(File(resDir, "values/strings.xml"))
        assertTrue("Expected at least 150 string keys", baseMap.size >= 150)

        for (folder in folders) {
            val xmlFile = File(resDir, "$folder/strings.xml")
            assertTrue("Missing $folder/strings.xml", xmlFile.isFile)
            val locMap = XmlStringResolver.parseStringsXml(xmlFile)

            assertEquals("Key set mismatch for $folder", baseMap.keys, locMap.keys)

            for ((key, baseVal) in baseMap) {
                val locVal = locMap.getValue(key)
                if (key !in optionalBlankKeys) {
                    assertFalse("Blank translation for $folder/$key", locVal.isBlank())
                }
                val expectedPlaceholders = placeholderRegex.findAll(baseVal).map { it.value }.sorted().toList()
                val actualPlaceholders = placeholderRegex.findAll(locVal).map { it.value }.sorted().toList()
                assertEquals(
                    "Format placeholder mismatch for $folder/$key",
                    expectedPlaceholders,
                    actualPlaceholders
                )
            }
        }

        val twMap = XmlStringResolver.parseStringsXml(File(resDir, "values-zh-rTW/strings.xml"))
        val hantMap = XmlStringResolver.parseStringsXml(File(resDir, "values-b+zh+Hant/strings.xml"))
        assertEquals("values-zh-rTW and values-b+zh+Hant must match", twMap, hantMap)
    }

    @Test
    fun `android R string mapping covers all strings xml keys`() {
        val resDir = XmlStringResolver.findResDir()
        val baseMap = XmlStringResolver.parseStringsXml(File(resDir, "values/strings.xml"))
        assertEquals(baseMap.keys, AndroidStringIds.KEY_TO_RES_ID.keys)
    }

    @Test
    fun `all four resolved languages format non-blank strings and lambdas cleanly`() {
        for (lang in ResolvedLanguage.values()) {
            val s = AppStrings.forResolved(lang)
            assertFalse(s.settings.isBlank())
            assertFalse(s.tabKeyboard.isBlank())
            assertFalse(s.tabTrackpad.isBlank())
            assertFalse(s.tabText.isBlank())
            assertFalse(s.languageOptionSystem.isBlank())
            assertEquals("简体中文", s.languageOptionZh)
            assertEquals("繁體中文", s.languageOptionZhHant)
            assertEquals("English", s.languageOptionEn)
            assertEquals("Polski", s.languageOptionPl)

            assertTrue(s.netErrTlsInitFailed(null).isNotBlank())
            assertTrue(s.netErrTlsInitFailed("EOF").contains("EOF"))
            assertTrue(s.btStatusAuthFailed(null).isNotBlank())
            assertTrue(s.moreSettingsSummary(true, false, s.languageShortPl, 3).contains("3"))
            assertTrue(s.clipboardPull.statusComplete(120, 5).contains("120"))
            assertTrue(s.clipboardPull.statusComplete(120, 5).contains("5"))
            assertFalse(s.tpTuning.paramCopy(TuningParam.POINTER_SPEED).title.isBlank())
            assertFalse(s.quickEdit.title.isBlank())
        }
    }
}
