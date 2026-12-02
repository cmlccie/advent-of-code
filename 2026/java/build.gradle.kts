/*-------------------------------------------------------------------------------------------------
  Advent of Code 2026 - Java
-------------------------------------------------------------------------------------------------*/

plugins {
    application
    id("me.champeau.jmh") version "0.7.3"
}

group = "aoc26"
version = "0.1.0"

java {
    toolchain {
        languageVersion = JavaLanguageVersion.of(27)
    }
}

repositories {
    mavenCentral()
}

dependencies {
    testImplementation(platform("org.junit:junit-bom:5.11.3"))
    testImplementation("org.junit.jupiter:junit-jupiter")
    testRuntimeOnly("org.junit.platform:junit-platform-launcher")
}

application {
    mainClass = "aoc26.Main"
}

/*--------------------------------------------------------------------------------------
  Tests
--------------------------------------------------------------------------------------*/

// Tests tagged @Tag("slow") are excluded by default; run them with `gradle testSlow`.
tasks.test {
    useJUnitPlatform { excludeTags("slow") }
    testLogging { events("passed", "skipped", "failed") }
}

tasks.register<Test>("testSlow") {
    description = "Runs all tests, including those tagged slow."
    group = "verification"
    testClassesDirs = sourceSets.test.get().output.classesDirs
    classpath = sourceSets.test.get().runtimeClasspath
    useJUnitPlatform()
    testLogging { events("passed", "skipped", "failed") }
}

/*--------------------------------------------------------------------------------------
  Benchmarks
--------------------------------------------------------------------------------------*/

// Benchmarks every solution part whose puzzle input exists (`../data/day<n>/input.txt`).
val dataDir = rootDir.resolve("../data").canonicalFile
val benchDays = (1..12).filter { dataDir.resolve("day$it/input.txt").exists() }.map { "$it" }

jmh {
    benchmarkParameters.put("day", objects.listProperty<String>().value(benchDays))
    jvmArgsAppend.add("-Daoc.data=$dataDir")
}
