package com.kingdon.timetracker

import com.dylibso.chicory.runtime.Instance
import com.dylibso.chicory.runtime.Store
import com.dylibso.chicory.wasi.WasiOptions
import com.dylibso.chicory.wasi.WasiPreview1
import com.dylibso.chicory.wasm.Parser
import org.json.JSONArray
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File

/**
 * Issue #19: the app reads history only from its bundled asset. When that asset
 * is stale, the Rolling Comp card must name the missing months instead of
 * quietly summing older ones.
 */
class StaleHistoryTest {

    private fun month(year: Int, month: Int, hoursDiff: Double) = JSONObject().apply {
        put("year", year)
        put("month", month)
        put("total_hours", 160.0 + hoursDiff)
        put("expected_hours", 160.0)
        put("hours_diff", hoursDiff)
        put("percentage", 100.0)
        put("weekdays", 20)
    }

    private fun computeMovingAverage(input: JSONObject): JSONObject {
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
        var ptr = instance.export("compute_moving_average").apply(inputBytes.size.toLong())[0].toInt()

        val out = StringBuilder()
        while (true) {
            val b = memory.read(ptr++).toInt()
            if (b == 0) break
            out.append(b.toChar())
        }
        return JSONObject(out.toString())
    }

    // The rolling comp as the app sees it when viewing December 2026.
    private fun decemberSummary(history: List<JSONObject>): HistorySummaryData {
        val response = computeMovingAverage(JSONObject().apply {
            put("view_year", 2026)
            put("view_month", 12)
            put("current_month_diff", -0.5)
            put("history", JSONArray(history))
        })
        assertTrue(response.toString(), !response.has("error"))
        return response.toHistorySummary()
    }

    @Test
    fun staleAssetNamesTheMissingMonths() {
        // The bundled history stops at September: October and November are missing.
        val summary = decemberSummary(listOf(
            month(2026, 5, 100.0), month(2026, 6, 100.0),
            month(2026, 7, 1.0), month(2026, 8, 2.0), month(2026, 9, 3.0)
        ))

        assertEquals(listOf("2026-10", "2026-11"), summary.missingMonths)
        assertEquals("History missing: Oct 2026, Nov 2026", summary.missingMonthsLabel())
        // May and June did not slide into the window to make up the numbers.
        assertEquals(6.0, summary.historicalDiff, 0.001)
        assertEquals(5.5, summary.compTimeBalance, 0.001)
        assertEquals(4, summary.lookbackCount)
    }

    @Test
    fun currentAssetShowsNoWarning() {
        val summary = decemberSummary(listOf(
            month(2026, 7, 1.0), month(2026, 8, 2.0), month(2026, 9, 3.0),
            month(2026, 10, 4.0), month(2026, 11, 5.0)
        ))

        assertTrue(summary.missingMonths.isEmpty())
        assertNull(summary.missingMonthsLabel())
        assertEquals(14.5, summary.compTimeBalance, 0.001)
        assertEquals(6, summary.lookbackCount)
    }

    @Test
    fun responseWithoutMissingMonthsMeansNothingMissing() {
        // An older brain.wasm does not send the field at all.
        val summary = JSONObject(
            """{"comp_time_balance": 1.0, "lookback_count": 2, "historical_diff": 0.5, "months": []}"""
        ).toHistorySummary()

        assertTrue(summary.missingMonths.isEmpty())
        assertNull(summary.missingMonthsLabel())
        assertEquals(1.0, summary.compTimeBalance, 0.001)
    }

    @Test
    fun unreadableMonthKeyIsShownAsIs() {
        val summary = HistorySummaryData(
            compTimeBalance = 0.0, lookbackCount = 1, historicalDiff = 0.0, months = emptyList(),
            missingMonths = listOf("2026-10", "not-a-month")
        )

        assertEquals("History missing: Oct 2026, not-a-month", summary.missingMonthsLabel())
    }
}
