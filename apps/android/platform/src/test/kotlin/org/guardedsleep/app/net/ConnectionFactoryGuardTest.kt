package org.guardedsleep.app.net

import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * add-offline-lan design "Android cleartext": every socket and HTTP client of the app is created in
 * [GuardedConnections], which applies [PrivateAddressCheck]. This guard fails when any other
 * production Kotlin file constructs one, so the permissive network security config stays safe.
 */
class ConnectionFactoryGuardTest {
    private val factoryFile =
        "platform/src/main/kotlin/org/guardedsleep/app/net/GuardedConnections.kt"

    @Test
    fun onlyTheFactoryConstructsSocketsAndHttpClients() {
        val files = productionSources()
        assertTrue("no production sources found from ${File("").absolutePath}", files.size > 20)
        val offenders =
            files
                .filterNot { relative(it) == factoryFile }
                .flatMap { f -> violations(relative(f), f.readText()) }
        assertEquals(emptyList<String>(), offenders)
    }

    @Test
    fun theScannerFlagsEveryBannedConstruction() {
        val samples =
            listOf(
                "val c = OkHttpClient()",
                "val c = OkHttpClient.Builder().build()",
                "val s = java.net.Socket(host, 80)",
                "val s = ServerSocket(0)",
                "val s = DatagramSocket()",
                "val s = MulticastSocket(5353)",
                "val s = SocketChannel.open()",
                "val u = URL(text).openConnection()",
                "val u = HttpURLConnection(x)",
                "val s = factory.createSocket()",
                "client.newWebSocket(request, listener)",
                "client.newCall(request)",
                "val c = HttpClient.newHttpClient()",
                "val c = HttpClient()",
            )
        samples.forEach { assertEquals(it, 1, violations("x.kt", it).size) }
    }

    @Test
    fun theScannerIgnoresCommentsAndHarmlessNames() {
        val text =
            """
            // OkHttpClient() would be wrong here
            /** Opens a Socket( to the relay. */
             * a WebSocket( callback
            val url = SignalingUrl("wss://x")
            val listener = WebSocketListener()
            """
                .trimIndent()
        assertEquals(emptyList<String>(), violations("x.kt", text))
    }

    private fun violations(name: String, text: String): List<String> =
        text.lines().mapIndexedNotNull { i, line ->
            val code = line.trim()
            val comment = code.startsWith("//") || code.startsWith("/*") || code.startsWith("*")
            if (!comment && banned.any { it.containsMatchIn(code) }) "$name:${i + 1}: $code"
            else null
        }

    private fun relative(file: File): String = file.relativeTo(modulesRoot).path

    /** The `apps/android` directory; unit tests run with the module directory as working dir. */
    private val modulesRoot: File = File("").absoluteFile.parentFile

    private fun productionSources(): List<File> =
        modulesRoot
            .listFiles { f -> f.isDirectory && File(f, "src").isDirectory }
            .orEmpty()
            .flatMap { module ->
                listOf("main", "debug", "release", "sound").map { File(module, "src/$it") }
            }
            .filter { it.isDirectory }
            .flatMap { dir ->
                dir.walkTopDown().filter { it.isFile && it.extension == "kt" }.toList()
            }

    private val banned =
        listOf(
                // Constructors of sockets, channels and HTTP clients, in any package.
                """\b(OkHttpClient|Socket|ServerSocket|DatagramSocket|MulticastSocket|SSLSocket)\s*\(""",
                """\bOkHttpClient\.Builder\b""",
                """\b(HttpURLConnection|HttpsURLConnection|HttpClient|URL)\s*\(""",
                """\b(SocketChannel|ServerSocketChannel|DatagramChannel)\.open\s*\(""",
                // Factories and call sites that open a connection without a visible constructor.
                """\.(openConnection|openStream|newWebSocket|newCall|createSocket|socketFactory)\b""",
                """\bHttpClient\.newHttpClient\b""",
            )
            .map { Regex(it) }
}
