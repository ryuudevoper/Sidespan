package vip.nyxz.sidespan

import java.io.DataInputStream
import java.io.IOException
import java.io.InputStream
import java.nio.ByteBuffer
import java.nio.ByteOrder

/** Conversa com o PC. Espelha `pc/src/protocolo.rs`; os dois mudam juntos. */
object Protocolo {
    const val VERSAO = 2
    const val CABECALHO = 16

    const val CONFIG = 1
    const val VIDEO = 2
    const val PEDIDO = 3
    const val OLA = 10
    const val MOSTRADO = 11
    const val PEDE_CHAVE = 12
    const val FECHAR = 13
    const val TOQUE = 14
    const val RESPOSTA = 15

    const val MARCA_CHAVE = 1
    private const val MAIOR = 16 * 1024 * 1024

    class Pacote(val tipo: Int, val marca: Int, val tempo: Long, val corpo: ByteArray)

    data class Config(val h265: Boolean, val toque: Boolean, val largura: Int, val altura: Int, val fps: Int)

    /** Quem está pedindo: identificador do PC em hexadecimal e o nome mostrado na pergunta. */
    data class Pedido(val pc: String, val nome: String)

    fun pedido(corpo: ByteArray): Pedido? {
        if (corpo.size < 16) return null
        val nome = String(corpo, 16, corpo.size - 16).filter { !it.isISOControl() }.take(40)
        return Pedido(corpo.take(16).joinToString("") { "%02x".format(it) }, nome.ifBlank { "Windows" })
    }

    fun montar(tipo: Int, tempo: Long = 0, corpo: ByteArray = ByteArray(0)): ByteArray =
        ByteBuffer.allocate(CABECALHO + corpo.size).order(ByteOrder.LITTLE_ENDIAN)
            .put(tipo.toByte()).put(0).putShort(0).putInt(corpo.size).putLong(tempo).put(corpo).array()

    fun ler(e: InputStream): Pacote {
        val d = DataInputStream(e)
        val c = ByteArray(CABECALHO)
        d.readFully(c)
        val b = ByteBuffer.wrap(c).order(ByteOrder.LITTLE_ENDIAN)
        val tamanho = b.getInt(4)
        if (tamanho < 0 || tamanho > MAIOR) throw IOException("pacote inválido")
        val corpo = ByteArray(tamanho)
        d.readFully(corpo)
        return Pacote(c[0].toInt(), c[1].toInt(), b.getLong(8), corpo)
    }

    fun ola(largura: Int, altura: Int, hz: Int, h265: Boolean): ByteArray =
        montar(OLA, corpo = ByteBuffer.allocate(9).order(ByteOrder.LITTLE_ENDIAN)
            .putShort(VERSAO.toShort()).putShort(largura.toShort()).putShort(altura.toShort()).putShort(hz.toShort())
            .put(if (h265) 1 else 0).array())

    fun config(corpo: ByteArray): Config? {
        if (corpo.size < 8) return null
        val b = ByteBuffer.wrap(corpo).order(ByteOrder.LITTLE_ENDIAN)
        fun u(i: Int) = b.getShort(i).toInt() and 0xffff
        return Config(corpo[0].toInt() != 0, corpo[1].toInt() != 0, u(2), u(4), u(6)).takeIf { it.largura > 0 && it.altura > 0 && it.fps > 0 }
    }
}
