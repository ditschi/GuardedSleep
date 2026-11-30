package org.guardedsleep.buildlogic

import javax.inject.Inject
import org.gradle.api.DefaultTask
import org.gradle.api.file.ConfigurableFileCollection
import org.gradle.api.file.Directory
import org.gradle.api.file.DirectoryProperty
import org.gradle.api.tasks.InputDirectory
import org.gradle.api.tasks.InputFiles
import org.gradle.api.tasks.Internal
import org.gradle.api.tasks.PathSensitive
import org.gradle.api.tasks.PathSensitivity
import org.gradle.process.ExecOperations

/** A task that runs a generator crate of the workspace (`scripts/cargo.sh run -p <crate>`). */
abstract class CargoGeneratorTask : DefaultTask() {
    @get:InputDirectory
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val generatorDir: DirectoryProperty

    /** A generator dependency bump (Cargo.toml, Cargo.lock) must invalidate the output too. */
    @get:InputFiles
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val generatorManifests: ConfigurableFileCollection

    @get:Internal abstract val repoRoot: DirectoryProperty

    @get:Inject abstract val exec: ExecOperations

    /** Points the inputs at the sources and manifests of [crate] below the repository [root]. */
    fun useCrate(root: Directory, crate: String) {
        repoRoot.set(root)
        generatorDir.set(root.dir("crates/$crate/src"))
        generatorManifests.from(root.file("crates/$crate/Cargo.toml"), root.file("Cargo.lock"))
    }

    /** Runs the generator quietly with [args] after `--`. */
    protected fun runGenerator(crate: String, vararg args: String) {
        exec.exec {
            workingDir = repoRoot.get().asFile
            commandLine("bash", "scripts/cargo.sh", "run", "-q", "-p", crate, "--", *args)
        }
    }
}
