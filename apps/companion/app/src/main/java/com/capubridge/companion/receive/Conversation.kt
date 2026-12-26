package com.capubridge.companion.receive

import com.capubridge.companion.arrivals.Arrival
import com.capubridge.companion.network.Computer
import com.capubridge.companion.network.OfferedItem
import com.capubridge.companion.network.ThisPhone
import com.capubridge.companion.network.Wire
import java.io.Closeable
import java.util.concurrent.atomic.AtomicBoolean
import java.util.logging.Level
import java.util.logging.Logger

/**
 * What one allowed computer does on one connection. Hanging up ends its share: whatever arrived
 * whole is kept.
 */
internal class Conversation(
    private val computer: Computer,
    private val phone: ThisPhone,
    private val inbox: Inbox,
    private val desk: ReceivingDesk,
    private val busy: AtomicBoolean,
) : Closeable {
    private var share: IncomingShare? = null

    fun answer(request: HttpRequest): Reply =
        when (request.method to request.path) {
            "GET" to Wire.INFO_PATH -> Reply(200, Wire.describe(phone).toString())
            "POST" to Wire.PREPARE_PATH -> prepare(request)
            "POST" to Wire.UPLOAD_PATH -> upload(request)
            else -> Reply(404)
        }

    private fun prepare(request: HttpRequest): Reply {
        val offered = Wire.readOffer(request.body.text(MAX_OFFER_BYTES)) ?: return Reply(400)
        if (offered.isEmpty() || offered.size > MAX_FILES) return Reply(400)
        messageIn(offered)?.let { text ->
            desk.text(Arrival(computer.name, text = text))
            return Reply(204)
        }
        if (offered.sumOf(OfferedItem::size) > inbox.freeBytes() - SPARE_BYTES) return Reply(507)
        conclude()
        if (!busy.compareAndSet(false, true)) return Reply(409)
        val accepted = IncomingShare(computer.name, offered, inbox, desk)
        share = accepted
        desk.started(computer.name, accepted::stop)
        return Reply(200, Wire.acceptance(accepted.session, accepted.tokens).toString())
    }

    private fun upload(request: HttpRequest): Reply {
        val receiving = share?.takeIf { it.session == request.query["sessionId"] }
        val item =
            receiving?.claim(request.query["fileId"].orEmpty(), request.query["token"].orEmpty())
                ?: return Reply(403)
        val saved =
            try {
                receiving.save(item, request.body)
            } catch (cause: StorageException) {
                log.log(Level.WARNING, "a file could not be kept", cause)
                request.body.skipRest()
                null
            }
        if (receiving.isComplete) conclude()
        return Reply(
            when (saved) {
                true -> 200
                false -> 400
                null -> 500
            }
        )
    }

    private fun messageIn(offered: List<OfferedItem>): String? =
        offered.singleOrNull()?.takeIf { it.mime.startsWith("text") }?.preview

    private fun conclude() {
        val ended = share ?: return
        share = null
        busy.set(false)
        desk.finished(ended.arrival())
    }

    override fun close() = conclude()

    private companion object {
        const val MAX_OFFER_BYTES = 8 * 1024 * 1024
        const val MAX_FILES = 10_000
        const val SPARE_BYTES = 64L * 1024 * 1024
        val log: Logger = Logger.getLogger("Capubridge")
    }
}
