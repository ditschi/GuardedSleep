package org.guardedsleep.app.link

/**
 * A handler per variant of a sealed core type ([LinkEvent], [LinkAction]), keyed by the variant's
 * class. [handled] lists the variants that have one, so a test can compare it with the variants the
 * core defines: a new variant without a handler then fails the build instead of being ignored.
 */
internal class Dispatch<B : Any, C>(private val table: Map<Class<out B>, (B, C) -> Unit>) {
    val handled: Set<Class<out B>>
        get() = table.keys

    /** Runs the handler of [item]'s variant; false when it has none. */
    fun handle(item: B, context: C): Boolean {
        val handler = table[item.javaClass] ?: return false
        handler(item, context)
        return true
    }
}

internal class DispatchBuilder<B : Any, C> {
    val table = mutableMapOf<Class<out B>, (B, C) -> Unit>()

    /** Registers a variant that is deliberately shown nowhere, so it still counts as handled. */
    inline fun <reified V : B> onIgnored() = on<V> { _, _ -> }

    /** Two ignored variants at once. */
    inline fun <reified V1 : B, reified V2 : B> onIgnoredBoth() {
        onIgnored<V1>()
        onIgnored<V2>()
    }

    inline fun <reified V : B> on(noinline handler: (V, C) -> Unit) {
        table[V::class.java] = { item, context -> handler(item as V, context) }
    }
}

internal fun <B : Any, C> dispatch(build: DispatchBuilder<B, C>.() -> Unit): Dispatch<B, C> =
    Dispatch(DispatchBuilder<B, C>().apply(build).table)
