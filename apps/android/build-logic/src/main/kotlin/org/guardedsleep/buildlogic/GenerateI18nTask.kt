package org.guardedsleep.buildlogic

import org.gradle.api.file.DirectoryProperty
import org.gradle.api.tasks.CacheableTask
import org.gradle.api.tasks.InputDirectory
import org.gradle.api.tasks.OutputDirectory
import org.gradle.api.tasks.PathSensitive
import org.gradle.api.tasks.PathSensitivity
import org.gradle.api.tasks.TaskAction

/**
 * Android string resources are generated from the platform-neutral catalogue (the files under
 * locales/).
 */
@CacheableTask
abstract class GenerateI18nTask : CargoGeneratorTask() {
    @get:InputDirectory
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val localesDir: DirectoryProperty

    @get:OutputDirectory abstract val outputDir: DirectoryProperty

    @TaskAction
    fun generate() =
        runGenerator("i18n-gen", "android", "--out", outputDir.get().asFile.absolutePath)
}
