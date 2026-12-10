package org.guardedsleep.app.link

import org.guardedsleep.app.ui.model.Role

/**
 * `device-setup` "Role choice and default role" as one pure function of the stored facts: which
 * roles have a saved pairing, the stored default role and the role used last. No paired role means
 * no role at all (the role choice shows); a paired default stays; otherwise the only paired role,
 * else the role used last if it is paired, else the parent (the one-time migration of "Ask every
 * time" takes the same path: the stored value reads as no default).
 */
internal object StartDecision {
    fun role(paired: Set<Role>, default: Role?, last: Role?): Role? =
        when {
            paired.isEmpty() -> null
            default in paired -> default
            paired.size == 1 -> paired.single()
            last in paired -> last
            else -> Role.PARENT
        }
}
