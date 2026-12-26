package com.capubridge.companion.receive

/** Where a file goes inside the inbox. The computer's wish is only followed as far as it is safe. */
internal data class IncomingPath(val folders: List<String>, val name: String) {
    companion object {
        private const val MAX_FOLDERS = 20
        private const val MAX_NAME_BYTES = 200
        private const val MAX_ENDING = 20
        private val FORBIDDEN = Regex("[\\p{Cntrl}:*?\"<>|]")

        fun of(wish: String): IncomingPath {
            val parts = wish.split('/', '\\').map(::clean).filter(String::isNotEmpty)
            val name = parts.lastOrNull() ?: "file"
            return IncomingPath(parts.dropLast(1).take(MAX_FOLDERS), name)
        }

        private fun clean(part: String): String {
            val safe = part.replace(FORBIDDEN, "_").trim().trimEnd('.', ' ')
            return shorten(if (safe.startsWith('.')) "_$safe" else safe)
        }

        /** File systems count bytes, not letters. The ending says what a file is, so it stays. */
        private fun shorten(name: String): String {
            if (name.encodeToByteArray().size <= MAX_NAME_BYTES) return name
            val dot = name.lastIndexOf('.')
            val ending = if (dot > 0 && name.length - dot <= MAX_ENDING) name.substring(dot) else ""
            var stem = name.removeSuffix(ending)
            while ((stem + ending).encodeToByteArray().size > MAX_NAME_BYTES) {
                val end = if (stem.last().isLowSurrogate()) 2 else 1
                stem = stem.dropLast(end)
            }
            return stem + ending
        }
    }
}
