#!/usr/bin/env groovy
// A sample that tries the corners of Groovy's syntax.
package org.example

import groovy.transform.CompileStatic
import static java.lang.Math.max

/** A Groovydoc comment. */
@CompileStatic
class Person implements Comparable<Person> {
    String name = 'nobody'
    int age = 0x1F
    def tags = [] as Set

    int compareTo(Person other) { age <=> other.age }

    def greet(String who = "world") {
        def s = "Hello, ${who}! $name is ${age + 1}"
        def raw = '''single
triple'''
        def multi = """double "triple" ${who}"""
        def slashy = /regex [a-z]+ \/ end/
        def dollar = $/dollar slashy $who /$
        return s + raw + multi + slashy + dollar
    }
}

def list = [1, 2.5G, 3L, 1e3d, -0b101]
def map = [key: 'value', (list): 2]
list.each { println it }
list.collect { it * 2 }.findAll { it > 2 }
def closure = { a, b -> a ?: b }
assert closure(null, 1) == 1
def range = 1..<10
for (i in range) { if (i % 2) continue }
switch (list[0]) {
    case Integer: break
    case ~/\d+/: break
    default: println 'other'
}
try { throw new RuntimeException('x') } catch (Exception e) { } finally { }
def x = person?.name ?: 'unknown'
person*.name
this.&greet
