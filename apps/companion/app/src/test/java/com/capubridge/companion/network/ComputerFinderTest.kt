package com.capubridge.companion.network

import java.net.DatagramPacket
import java.net.DatagramSocket
import java.net.InetAddress
import kotlin.concurrent.thread
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class ComputerFinderTest {
    private val phone = ThisPhone("Test phone", "Pixel", "AB".repeat(32))
    private val loopback = InetAddress.getLoopbackAddress()

    @Test(timeout = 10_000)
    fun `finds a computer at its last address without any group message`() {
        DatagramSocket(0, loopback).use { computer ->
            thread(isDaemon = true) {
                val question = DatagramPacket(ByteArray(4096), 4096)
                computer.receive(question)
                val asked = JSONObject(String(question.data, 0, question.length))
                assertTrue(asked.getBoolean("announce"))
                val answer =
                    JSONObject()
                        .put("alias", "Desk")
                        .put("deviceModel", "Capubridge")
                        .put("fingerprint", "0F".repeat(32))
                        .put("port", 4000)
                        .toString()
                        .toByteArray()
                computer.send(DatagramPacket(answer, answer.size, question.socketAddress))
            }
            val found = mutableListOf<Computer>()
            ComputerFinder(phone, computer.localPort) { emptyList() }
                .run(listOf(loopback), keepLooking = { found.isEmpty() }, onFound = found::add)
            assertEquals(listOf(Computer("Desk", loopback, 4000, "0F".repeat(32))), found)
        }
    }
}
