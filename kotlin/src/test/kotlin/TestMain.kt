import com.ricemath.fluidcompressible.kotlin.FluidCompressibleException
import com.ricemath.fluidcompressible.kotlin.Measured
import com.ricemath.fluidcompressible.kotlin.WRAPPED_C_FUNCTIONS
import com.ricemath.fluidcompressible.kotlin.errorKind
import com.ricemath.fluidcompressible.kotlin.errorKindName
import com.ricemath.fluidcompressible.kotlin.isentropicMachFromAreaRatio
import com.ricemath.fluidcompressible.kotlin.isentropicTemperatureRatio
import com.ricemath.fluidcompressible.kotlin.statusName
import com.ricemath.fluidcompressible.kotlin.version
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.nio.file.Files
import java.nio.file.Path
import kotlin.math.abs
import kotlin.math.pow

private val FACADE: Class<*> = Class.forName("com.ricemath.fluidcompressible.kotlin.Compressible")
private val replayed = sortedSetOf<String>()

private fun check(condition: Boolean, message: String) {
    if (!condition) throw AssertionError(message)
}

private fun camel(name: String): String {
    val out = StringBuilder()
    var upper = false
    for (c in name) {
        if (c == '_') upper = true else { out.append(if (upper) c.uppercaseChar() else c); upper = false }
    }
    return out.toString()
}

private fun number(text: String): Double = when (text) {
    "nan" -> Double.NaN
    "inf" -> Double.POSITIVE_INFINITY
    "-inf" -> Double.NEGATIVE_INFINITY
    else -> text.toDouble()
}

private fun method(name: String, types: List<Class<*>>): Method =
    FACADE.getMethod(name, *types.toTypedArray())

private fun lines(path: String): List<String> = Files.readAllLines(Path.of(path))

private fun cNames(): List<String> {
    val names = sortedSetOf<String>()
    Files.list(Path.of("capi/include")).use { files ->
        files.filter { it.toString().endsWith(".h") }.forEach { file ->
            Regex("""\b(rm_[a-z0-9_]+)\(""").findAll(Files.readString(file)).forEach { names.add(it.groupValues[1]) }
        }
    }
    return names.toList()
}

private fun coverage() {
    val names = cNames()
    check(names.isNotEmpty(), "no C function found in capi/include")
    val absent = lines("kotlin/not-in-this-package.tsv").filter { it.isNotBlank() }.map {
        val cells = it.split("\t")
        check(cells.size == 2 && cells[1].isNotBlank(), "a line of not-in-this-package.tsv has no reason: $it")
        cells[0]
    }.toSet()
    val wrapped = WRAPPED_C_FUNCTIONS.toSet()
    val missing = names.filter { it !in wrapped && it !in absent }
    check(missing.isEmpty(), "C functions with no Kotlin call and no line in not-in-this-package.tsv: $missing")
    val stale = absent.filter { it !in names || it in wrapped }
    check(stale.isEmpty(), "lines of not-in-this-package.tsv that are wrong: $stale")
    println("coverage: ${names.size} C functions: ${names.size - absent.size} called, ${absent.size} listed with a reason")
}

private fun replayPlain(single: Boolean) {
    val path = "tests/fixtures/values" + (if (single) "_f32" else "") + ".tsv"
    var count = 0
    val seen = sortedSetOf<String>()
    for (line in lines(path)) {
        if (line.startsWith("#") || line.startsWith("function") || line.isBlank()) continue
        val f = line.split("\t")
        val types = mutableListOf<Class<*>>()
        val args = mutableListOf<Any>()
        for (i in intArrayOf(1, 3, 4)) {
            if (f[i] == "-") continue
            if (single) { types.add(Float::class.javaPrimitiveType!!); args.add(number(f[i]).toFloat()) }
            else { types.add(Double::class.javaPrimitiveType!!); args.add(number(f[i])) }
        }
        if (f[2] != "-") {
            types.add(Int::class.javaPrimitiveType!!)
            args.add(if (f[2] == "supersonic" || f[2] == "strong") 1 else 0)
        }
        val m = method(camel(f[0]), types)
        try {
            val got = (m.invoke(null, *args.toTypedArray()) as Number).toDouble()
            check(f[5] == "-", "missing error: $line")
            val oracle = number(f[6])
            val bound = number(f[9]) * 2.0.pow(if (single) -23 else -52) * number(f[8])
            check(got.isFinite() && abs(got - oracle) <= bound, "oracle mismatch: $line got $got bound $bound")
            if (f[10] != "-") {
                val cross = number(f[10])
                check(abs(got - cross) <= bound + abs(cross - oracle), "cross mismatch: $line")
            }
        } catch (wrapped: InvocationTargetException) {
            val error = wrapped.cause as? FluidCompressibleException ?: throw wrapped
            check(f[5] != "-", "unexpected error: $line: $error")
            val expected = if (f[5].startsWith("InvalidInput:")) "INVALID_INPUT" else "NO_VALUE"
            check(error.kind().name == expected, "wrong kind: $line")
            if (f[5].startsWith("InvalidInput:")) check(error.field() == f[5].substring(13), "wrong field: $line")
        }
        seen.add(camel(f[0])); count++
    }
    check(seen.size >= 40 && count > 6000, "incomplete replay: ${seen.size} functions, $count rows")
    replayed.addAll(seen)
    println("replay ${if (single) "float" else "double"}: $count rows, ${seen.size} functions")
}

private fun close(a: Double, b: Double): Boolean = abs(a - b) <= 1e-9 * abs(b) + 1e-13

private fun replayUncertain() {
    val x28 = Files.readString(Path.of("capi/include/ricemath_fluid_compressible_uncertain_x28.h"))
    var rows = 0
    for (line in lines("tests/data/uncertain_reference.tsv")) {
        if (line.startsWith("#") || line.isEmpty()) continue
        val c = line.split("\t")
        if (c.size == 11 || c[0].contains(":")) continue
        val name = camel(c[0])
        if (x28.contains("rm_comp_${c[0]}_propagate(")) continue
        val measuredType = Measured::class.java
        val candidates = FACADE.methods.filter { it.name == name && it.parameterTypes.isNotEmpty() && it.parameterTypes[0] == measuredType }
        if (candidates.isEmpty()) continue
        val v = mutableListOf<Double>()
        var sd: List<Double>? = null
        val value: Double
        val first: Int
        var std: Double? = null
        when (c.size) {
            7 -> { v.add(c[2].toDouble()); v.add(c[3].toDouble()); value = c[4].toDouble(); first = 5 }
            10 -> {
                v.add(c[2].toDouble()); v.add(c[3].toDouble())
                sd = listOf(c[4].toDouble(), c[5].toDouble())
                value = c[6].toDouble(); first = 7; std = c[9].toDouble()
            }
            else -> {
                for (i in 2 until 5) if (c[i].isNotEmpty()) v.add(c[i].toDouble())
                value = c[5].toDouble(); first = 6
            }
        }
        val branch = when (c[1]) { "sub", "weak" -> 0; "sup", "super", "strong" -> 1; else -> null }
        val m = candidates.firstOrNull { it.parameterCount == v.size + (if (branch != null) 1 else 0) } ?: continue
        val args = mutableListOf<Any>()
        for (i in v.indices) args.add(Measured(v[i], sd?.get(i) ?: 0.0))
        if (branch != null) args.add(branch)
        val r = m.invoke(null, *args.toTypedArray()) as com.ricemath.fluidcompressible.kotlin.Uncertain
        check(close(r.value(), value), line)
        val g = r.gradient()
        check(g.size == v.size, line)
        for (i in v.indices) check(close(g[i], c[first + i].toDouble()), line)
        if (std != null) check(close(r.stdDev(), std), "std $line")
        replayed.add(name)
        rows++
    }
    check(rows >= 300, "replayed rows $rows")
    println("replay uncertain: $rows rows")
}

private fun replay() {
    replayPlain(false)
    replayPlain(true)
    replayUncertain()
    val names = FACADE.methods.filter { java.lang.reflect.Modifier.isStatic(it.modifiers) && !it.name.contains('$') }
        .map { it.name.removeSuffix("Propagate") }.toSortedSet()
    val none = names.filter { it !in replayed }
    println("no replay data for ${none.size} functions: this test has no data file for them: ${none.joinToString(", ")}")
}

private fun errors() {
    try {
        isentropicTemperatureRatio(gamma = 1.0, mach = 2.0)
        throw AssertionError("invalid gamma accepted")
    } catch (error: FluidCompressibleException) {
        check(error.kind().name == "INVALID_INPUT", "kind")
        check(error.position() == 0 && error.field() == "gamma", "argument detail")
        check(error.reason().isNotEmpty() && error.message!!.contains("INVALID_INPUT"), "message")
    }
    try {
        isentropicMachFromAreaRatio(1.4, 2.0, -1)
        throw AssertionError("invalid regime accepted")
    } catch (error: FluidCompressibleException) {
        check(error.position() == 2 && error.field() == "regime", "regime detail")
    }
    try {
        isentropicTemperatureRatio(Measured(1.4, 0.0), Measured(2.0, 0.1)).let { check(it.stdDev() > 0.0, "std dev") }
        Measured(1.0, -1.0)
        throw AssertionError("negative standard deviation accepted")
    } catch (error: FluidCompressibleException) {
        check(error.field() == "std_dev", "std_dev field")
    }
    check(isentropicTemperatureRatio(mach = 0.0) == 1.0, "default gamma and recovery")
    check(errorKind(257).name == "INVALID_INPUT", "decoder")
    check(errorKindName(257).isNotEmpty() && statusName(257).isNotEmpty() && version().isNotEmpty(), "strings")
    println("errors: typed details, defaults, decoding and recovery passed")
}

private fun page() {
    val text = Files.readString(Path.of("kotlin/README.md"))
    check(!text.contains("<!-- package: in preparation -->"), "page still says in preparation")
    check(text.contains("## Release notes"), "no release notes")
    val names = FACADE.methods.filter { java.lang.reflect.Modifier.isStatic(it.modifiers) && !it.name.contains('$') }
        .map { it.name.removeSuffix("Propagate") }.toSortedSet()
        .filter { it != "pipelineInput" && it != "pipelineInputF32" }
    val missing = names.filter { !text.contains("| `$it` |") }
    check(missing.isEmpty(), "functions with no line in the table of the page: $missing")
    println("page: ${names.size} functions have a line in the table")
}

fun main(args: Array<String>) {
    when (args.singleOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("give one test name: coverage, replay, errors or page")
    }
}
