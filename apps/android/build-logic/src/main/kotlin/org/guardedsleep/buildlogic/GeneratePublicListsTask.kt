package org.guardedsleep.buildlogic

import org.gradle.api.file.DirectoryProperty
import org.gradle.api.tasks.CacheableTask
import org.gradle.api.tasks.InputDirectory
import org.gradle.api.tasks.OutputDirectory
import org.gradle.api.tasks.PathSensitive
import org.gradle.api.tasks.PathSensitivity
import org.gradle.api.tasks.TaskAction

/**
 * The curated public relay and STUN lists (the JSON files under `data/`) become a Kotlin object
 * (`PublicLists.kt`) through the Rust `public-lists` generator, which also enforces the build
 * minimums, so a list that is too small fails the build here too.
 */
@CacheableTask
abstract class GeneratePublicListsTask : CargoGeneratorTask() {
    @get:InputDirectory
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val dataDir: DirectoryProperty

    @get:OutputDirectory abstract val outputDir: DirectoryProperty

    @TaskAction
    fun generate() =
        runGenerator("public-lists", "android", "--out", outputDir.get().asFile.absolutePath)
}
