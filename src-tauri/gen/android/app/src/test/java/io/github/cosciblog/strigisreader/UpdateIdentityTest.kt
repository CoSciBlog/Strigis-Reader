package io.github.cosciblog.strigisreader

import org.junit.Assert.*
import org.junit.Test

class UpdateIdentityTest {
    private val current = UpdateIdentity("reader", "1.0", 10, setOf("signer"))
    private val next = current.copy(version = "1.1", code = 11)

    @Test fun requiresTheExpectedUpgrade() {
        assertTrue(current.accepts(next, "1.1"))
        assertFalse(current.accepts(next, "1.2"))
        assertFalse(current.accepts(next.copy(name = "other"), "1.1"))
        assertFalse(current.accepts(next.copy(code = 10), "1.1"))
        assertFalse(current.accepts(next.copy(code = 9), "1.1"))
    }

    @Test fun requiresIdenticalNonemptySigners() {
        assertFalse(current.accepts(next.copy(signers = setOf("other")), "1.1"))
        assertFalse(current.accepts(next.copy(signers = setOf("signer", "other")), "1.1"))
        assertFalse(current.copy(signers = emptySet()).accepts(next.copy(signers = emptySet()), "1.1"))
    }
}
