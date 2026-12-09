// A sample that tries the corners of Kotlin's syntax.
@file:JvmName("Sample")
package org.example.sample

import kotlinx.coroutines.*
import java.util.List as JList

/** A KDoc comment with [links]. */
data class Point(val x: Int = 0, var y: Double = 1.5e-3) : Comparable<Point> {
    override fun compareTo(other: Point): Int = x.compareTo(other.x)
}

sealed interface Shape
object Origin : Shape
enum class Color(val rgb: Long) { RED(0xFF0000L), GREEN(0x00FF00) }

inline fun <reified T : Any> describe(value: T?): String {
    val name = T::class.simpleName ?: "unknown"
    return when (value) {
        null -> "null $name"
        is Number -> "number ${value.toInt() + 1}"
        in listOf("a", "b") -> "letter"
        else -> """raw "$value" ${'$'}"""
    }
}

suspend fun main(args: Array<String>) = coroutineScope {
    val c = 'x'; val esc = '\n'; val uni = 'é'
    val bits = 0b1010 shl 2 and 0xF
    val big = 1_000_000L
    var list = mutableListOf<Int>()
    for (i in 0 until 10 step 2) list += i
    list.forEach { println(it) }
    label@ while (true) { break@label }
    val f: (Int) -> Int = { n -> n * 2 }
    launch { delay(1) }
    try { throw IllegalStateException("x") } catch (e: Exception) { } finally { }
    println("$c$esc$uni$bits$big${f(2)}" as String?)
}

/* Block /* nested */ comment */
private tailrec infix fun Int.pow(n: Int): Int = if (n == 0) 1 else this * pow(n - 1)
