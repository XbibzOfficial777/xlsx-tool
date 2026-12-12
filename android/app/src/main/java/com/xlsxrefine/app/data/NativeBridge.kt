package com.xlsxrefine.app.data

import java.io.File
import org.json.JSONArray
import org.json.JSONObject
import uniffi.xlsxrefine_core.*

object NativeBridge {
    fun initialize(dir: File) = initializeStorage(dir.absolutePath)

    fun inspect(path: String) = JSONObject(inspectWorkbook(path))

    fun slice(path: String, sheet: String, first: Int) =
        JSONArray(readSheetSlice(path, sheet, first.toUInt(), (first + 59).toUInt()))

    fun run(
        path: String,
        output: String,
        instruction: String,
        config: JSONObject,
        cb: AgentProgressCallback,
    ) = JSONObject(runAgentClean(path, output, instruction, config.toString(), false, cb))

    fun report(period: String) = JSONObject(getUsageReport(period, null))

    fun models(key: String) = JSONArray(syncOpenrouterModels(key))
}
