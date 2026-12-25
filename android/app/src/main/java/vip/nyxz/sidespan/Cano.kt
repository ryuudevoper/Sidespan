package vip.nyxz.sidespan

import android.net.LocalServerSocket
import android.net.LocalSocket
import java.io.IOException
import java.util.concurrent.Executors
import java.util.concurrent.RejectedExecutionException
import kotlin.concurrent.thread

/** Espera o PC pelo cabo. O endereço é interno do Android: nada fica exposto na rede. */
class Cano(private val ola: () -> ByteArray, private val ouvinte: Ouvinte) {
    interface Ouvinte {
        fun conectou()
        fun recebeu(p: Protocolo.Pacote)
        fun caiu()
    }

    @Volatile private var servidor: LocalServerSocket? = null
    private val escrita = Executors.newSingleThreadExecutor()
    @Volatile private var atual: LocalSocket? = null
    @Volatile private var aberto = true

    init {
        thread(name = "cano") {
            servidor = escutar() ?: return@thread
            while (aberto) atender()
        }
    }

    /** Uma tela anterior pode ainda estar soltando o endereço; insiste por um instante. */
    private fun escutar(): LocalServerSocket? {
        repeat(30) {
            if (!aberto) return null
            try {
                return LocalServerSocket(NOME)
            } catch (_: IOException) {
                Thread.sleep(100)
            }
        }
        return null
    }

    private fun atender() {
        val s = try {
            (servidor ?: return).accept()
        } catch (_: IOException) {
            return
        }
        // Só o ADB (shell) ou o root podem falar aqui; outro app do celular é recusado.
        if (runCatching { s.peerCredentials.uid }.getOrDefault(-1) !in listOf(0, 2000)) {
            runCatching { s.close() }
            return
        }
        atual = s
        try {
            s.sendBufferSize = 64 * 1024
            enviar(ola())
            ouvinte.conectou()
            val entrada = s.inputStream.buffered(256 * 1024)
            while (aberto) ouvinte.recebeu(Protocolo.ler(entrada))
        } catch (_: IOException) {
        } finally {
            atual = null
            runCatching { s.close() }
            ouvinte.caiu()
        }
    }

    fun enviar(b: ByteArray) {
        val s = atual ?: return
        try {
            escrita.execute { runCatching { s.outputStream.write(b) } }
        } catch (_: RejectedExecutionException) {
        }
    }

    fun desligar() {
        enviar(Protocolo.montar(Protocolo.FECHAR))
    }

    fun fechar() {
        aberto = false
        desligar()
        escrita.shutdown()
        runCatching { atual?.shutdownInput() }
        runCatching { android.system.Os.shutdown(servidor?.fileDescriptor, android.system.OsConstants.SHUT_RDWR) }
        runCatching { servidor?.close() }
    }

    companion object {
        const val NOME = "vip.nyxz.sidespan"
    }
}
