package org.guardedsleep.buildlogic

import org.gradle.api.file.DirectoryProperty
import org.gradle.api.file.RegularFileProperty
import org.gradle.api.tasks.CacheableTask
import org.gradle.api.tasks.InputDirectory
import org.gradle.api.tasks.OutputFile
import org.gradle.api.tasks.PathSensitive
import org.gradle.api.tasks.PathSensitivity
import org.gradle.api.tasks.TaskAction

/**
 * Writes the locales the catalogue ships (one BCP 47 tag per line) so the app's
 * `androidResources.localeFilters` lists exactly the generated languages and no hand-kept list can
 * drift from `locales/`. A locale that misses a critical key is not shipped, so it is not listed.
 */
@CacheableTask
abstract class ShippedLocalesTask : CargoGeneratorTask() {
    @get:InputDirectory
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val localesDir: DirectoryProperty

    @get:OutputFile abstract val outputFile: RegularFileProperty

    @TaskAction
    fun generate() =
        runGenerator("i18n-gen", "locales", "--out", outputFile.get().asFile.absolutePath)
}
