package com.capubridge.companion.receive

import com.capubridge.companion.network.AllowedComputers
import com.capubridge.companion.network.Computer
import java.util.concurrent.CopyOnWriteArrayList

class MemoryAllowedComputers(vararg computers: Computer) : AllowedComputers {
    private val kept = CopyOnWriteArrayList(computers.toList())

    override fun all(): List<Computer> = kept.toList()

    override fun keep(computer: Computer) {
        kept.removeIf { it.fingerprint == computer.fingerprint }
        kept.add(0, computer)
    }

    override fun clear() = kept.clear()
}
