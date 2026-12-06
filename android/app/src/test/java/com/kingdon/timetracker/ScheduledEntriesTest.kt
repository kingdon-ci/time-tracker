package com.kingdon.timetracker

import com.dylibso.chicory.runtime.Instance
import com.dylibso.chicory.runtime.Store
import com.dylibso.chicory.wasi.WasiOptions
import com.dylibso.chicory.wasi.WasiPreview1
import com.dylibso.chicory.wasm.Parser
import org.json.JSONArray
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File
import java.time.LocalDate

/**
 * Issue #15: entries dated after today (e.g. PTO entered ahead of time) are
 * scheduled, not worked. They show as "Coming soon!" but count toward nothing.
 */
class ScheduledEntriesTest {

    private val today = LocalDate.of(2026, 12, 4) // Friday

    // An 8h workday 09:00-17:00 EST (14:00-22:00 UTC), in Early's zone-less UTC format.
    private fun decemberDay(day: Int) = JSONObject(
        """{"activity": {"name": "Work"},
            "duration": {"startedAt": "2026-12-%02dT14:00:00.000", "stoppedAt": "2026-12-%02dT22:00:00.000"},
            "note": {"text": "", "tags": []}}""".format(day, day)
    )

    private fun computeMonthlyTarget(input: JSONObject): JSONObject {
        val wasmFile = listOf(
            "src/main/assets/brain.wasm",
            "app/src/main/assets/brain.wasm",
            "android/app/src/main/assets/brain.wasm"
        ).map(::File).first { it.exists() }

        val wasi = WasiPreview1.builder().withOptions(WasiOptions.builder().build()).build()
        val store = Store()
        wasi.toHostFunctions().forEach { store.addFunction(it) }
        val instance = Instance.builder(Parser.parse(wasmFile.inputStream()))
            .withImportValues(store.toImportValues())
            .build()

        val inputBytes = input.toString().toByteArray(Charsets.UTF_8)
        val memory = instance.memory()
        memory.write(instance.export("get_input_buffer_ptr").apply()[0].toInt(), inputBytes)
        var ptr = instance.export("compute_monthly_target").apply(inputBytes.size.toLong())[0].toInt()

        val out = StringBuilder()
        while (true) {
            val b = memory.read(ptr++).toInt()
            if (b == 0) break
            out.append(b.toChar())
        }
        return JSONObject(out.toString())
    }

    @Test
    fun scheduledPtoDoesNotPutYouAheadOfSchedule() {
        val entries = JSONArray()
        (1..4).forEach { entries.put(decemberDay(it)) }   // worked Tue Dec 1 - Fri Dec 4
        (21..24).forEach { entries.put(decemberDay(it)) } // PTO Mon Dec 21 - Thu Dec 24

        val response = computeMonthlyTarget(JSONObject().apply {
            put("today", today.toString())
            put("start_date", "2026-12-01")
            put("end_date", "2026-12-31")
            put("entries", entries)
        })
        assertFalse(response.has("error"))

        val progress = response.getJSONObject("progress").toTargetProgress()
        assertEquals(32.0, progress.expectedHours, 0.001)
        assertEquals(32.0, progress.billableHours, 0.001)
        assertEquals(0.0, progress.hoursDiff, 0.001)
        assertEquals(32.0, progress.scheduledHours, 0.001)

        // The PTO is still listed, and tagged as coming soon.
        val cleanEntries = (0 until response.getJSONArray("entries").length())
            .map { response.getJSONArray("entries").getJSONObject(it).toCleanEntry() }
        assertEquals(8, cleanEntries.size)
        assertEquals(4, cleanEntries.count { it.isScheduled(today) })
    }

    @Test
    fun entryDatedAfterTodayIsScheduled() {
        assertTrue(entry("2026-12-21").isScheduled(today))
    }

    @Test
    fun entryDatedTodayInThePastOrUndatedIsNotScheduled() {
        assertFalse(entry("2026-12-04").isScheduled(today))
        assertFalse(entry("2026-11-30").isScheduled(today))
        assertFalse(entry(null).isScheduled(today))
        assertFalse(entry("not-a-date").isScheduled(today))
    }

    private fun entry(date: String?) = CleanEntryData(
        activity = "PTO", duration = "08:00:00", durationHours = 8.0,
        note = "", nonbillable = false, date = date
    )
}
