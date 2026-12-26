package com.capubridge.companion.share

import com.capubridge.companion.network.Computer

/** The computer that accepted last. It gets the next share without being picked again. */
interface ComputerMemory {
    fun last(): Computer?

    fun keep(computer: Computer)
}
