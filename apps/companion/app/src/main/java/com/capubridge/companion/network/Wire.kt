package com.capubridge.companion.network

import java.net.InetAddress
import java.net.UnknownHostException
import org.json.JSONException
import org.json.JSONObject

/** One thing in an offer. A text travels whole in [preview] and is never uploaded. */
data class OfferedItem(
    val id: String,
    val name: String,
    val size: Long,
    val mime: String,
    val preview: String? = null,
)

/** The JSON Capubridge understands, which is that of the LocalSend protocol v2.2. */
internal object Wire {
    const val STANDARD_PORT = 53317
    const val PREPARE_PATH = "/api/localsend/v2/prepare-upload"
    const val UPLOAD_PATH = "/api/localsend/v2/upload"
    const val CANCEL_PATH = "/api/localsend/v2/cancel"
    const val REGISTER_PATH = "/api/localsend/v2/register"
    const val INFO_PATH = "/api/localsend/v2/info"

    private const val VERSION = "2.2"
    private const val COMPUTER_MODEL = "Capubridge"
    private const val MAX_NAME_LENGTH = 60
    private val FINGERPRINT = Regex("[0-9A-F]{64}")
    private val IPV4 = Regex("\\d{1,3}(\\.\\d{1,3}){3}")

    fun question(phone: ThisPhone): ByteArray =
        describe(phone).put("announce", true).toString().toByteArray()

    /** The computer that sent this answer, or `null` when it is anything else. */
    fun readAnswer(datagram: String, from: InetAddress): Computer? {
        val answer = parse(datagram) ?: return null
        if (answer.optBoolean("announce") || answer.optString("deviceModel") != COMPUTER_MODEL) {
            return null
        }
        val name = answer.optString("alias").filterNot(Char::isISOControl).trim()
        val port = answer.optInt("port")
        val fingerprint = answer.optString("fingerprint").uppercase()
        val usable = name.isNotEmpty() && port in 1..65535 && FINGERPRINT.matches(fingerprint)
        return if (usable) Computer(name.take(MAX_NAME_LENGTH), from, port, fingerprint) else null
    }

    /** Where a computer says it can be reached, as far as those are addresses of a local network. */
    fun readAddresses(introduction: String): List<InetAddress> {
        val addresses = parse(introduction)?.optJSONArray("addresses") ?: return emptyList()
        return List(addresses.length()) { addresses.optString(it) }
            .filter(IPV4::matches)
            .mapNotNull(::addressOf)
            .filter(::isLocal)
    }

    private fun addressOf(numbers: String): InetAddress? =
        try {
            InetAddress.getByName(numbers)
        } catch (_: UnknownHostException) {
            null
        }

    fun offer(phone: ThisPhone, items: List<OfferedItem>): ByteArray {
        val files = JSONObject()
        for (item in items) {
            files.put(
                item.id,
                JSONObject()
                    .put("id", item.id)
                    .put("fileName", item.name)
                    .put("size", item.size)
                    .put("fileType", item.mime)
                    .putOpt("preview", item.preview),
            )
        }
        return JSONObject()
            .put("info", describe(phone))
            .put("files", files)
            .toString()
            .toByteArray()
    }

    fun readAccepted(body: String): Answer.Accepted? {
        val accepted = parse(body) ?: return null
        val session = accepted.optString("sessionId").ifEmpty { return null }
        val files = accepted.optJSONObject("files") ?: return null
        return Answer.Accepted(session, files.keys().asSequence().associateWith(files::getString))
    }

    /** What a computer offers to put on this phone, or `null` when it makes no sense. */
    fun readOffer(body: String): List<OfferedItem>? {
        val files = parse(body)?.optJSONObject("files") ?: return null
        val items = ArrayList<OfferedItem>(files.length())
        for (id in files.keys()) {
            val file = files.optJSONObject(id) ?: return null
            val size = file.optLong("size", -1)
            if (size < 0) return null
            val preview = if (file.isNull("preview")) null else file.optString("preview")
            val mime = file.optString("fileType")
            items += OfferedItem(id, file.optString("fileName"), size, mime, preview)
        }
        return items
    }

    fun acceptance(session: String, tokens: Map<String, String>): JSONObject =
        JSONObject().put("sessionId", session).put("files", JSONObject(tokens))

    /** [ThisPhone.receivesAt] travels as `receives`, which other LocalSend devices ignore. */
    fun describe(phone: ThisPhone): JSONObject =
        JSONObject()
            .put("alias", phone.name)
            .put("version", VERSION)
            .put("deviceModel", phone.model)
            .put("deviceType", "mobile")
            .put("fingerprint", phone.fingerprint)
            .put("port", phone.receivesAt ?: STANDARD_PORT)
            .put("receives", phone.receivesAt != null)
            .put("protocol", "https")
            .put("download", false)

    private fun parse(text: String): JSONObject? =
        try {
            JSONObject(text)
        } catch (_: JSONException) {
            null
        }
}
