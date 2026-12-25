package vip.nyxz.sidespan

import android.media.MediaCodec
import android.media.MediaCodecInfo
import android.media.MediaCodecList
import android.media.MediaFormat
import android.os.Build
import android.os.Process
import android.view.Surface
import java.util.concurrent.LinkedBlockingQueue
import kotlin.concurrent.thread

/** Entrega o vídeo ao chip decodificador e põe cada quadro na tela assim que fica pronto. */
class Decodificador(
    private val config: Protocolo.Config,
    superficie: Surface,
    private val mostrou: (Long) -> Unit,
    private val pedeChave: () -> Unit,
    private val falhou: () -> Unit,
) {
    private val fila = LinkedBlockingQueue<Protocolo.Pacote>()
    @Volatile private var ativo = true
    private val codec = abrir(superficie)
    private val entrada = thread(name = "video-entrada") { cuidar { alimentar() } }
    private val saida = thread(name = "video-saida") { cuidar { mostrar() } }

    fun receber(p: Protocolo.Pacote) {
        fila.offer(p)
    }

    fun fechar() {
        ativo = false
        entrada.interrupt()
        entrada.join(500)
        saida.join(500)
        runCatching { codec.stop() }
        codec.release()
    }

    private fun cuidar(tarefa: () -> Unit) {
        runCatching { Process.setThreadPriority(Process.THREAD_PRIORITY_URGENT_DISPLAY) }
        try {
            tarefa()
        } catch (_: InterruptedException) {
        } catch (_: IllegalStateException) {
            // O decodificador parou por conta própria; se não fomos nós que fechamos, avisa.
            if (ativo) falhou()
        }
    }

    private fun alimentar() {
        var esperandoChave = true
        while (ativo) {
            val p = fila.take()
            val chave = p.marca and Protocolo.MARCA_CHAVE != 0
            if (esperandoChave && !chave) continue
            esperandoChave = false
            var i = -1
            while (ativo && i < 0) i = codec.dequeueInputBuffer(20_000)
            if (i < 0) return
            val b = codec.getInputBuffer(i) ?: continue
            if (p.corpo.size > b.capacity()) {
                codec.queueInputBuffer(i, 0, 0, 0, 0)
                esperandoChave = true
                pedeChave()
                continue
            }
            b.clear()
            b.put(p.corpo)
            codec.queueInputBuffer(i, 0, p.corpo.size, p.tempo / 10, if (chave) MediaCodec.BUFFER_FLAG_KEY_FRAME else 0)
        }
    }

    private fun mostrar() {
        val info = MediaCodec.BufferInfo()
        while (ativo) {
            val i = codec.dequeueOutputBuffer(info, 20_000)
            if (i < 0) continue
            codec.releaseOutputBuffer(i, true)
            // O decodificador trabalha em microssegundos; o PC, em 100 ns. O +9 cobre o arredondamento.
            mostrou(info.presentationTimeUs * 10 + 9)
        }
    }

    private fun abrir(superficie: Surface): MediaCodec {
        val nomes = candidatos(config)
        // Do mais rápido ao mais compatível: nem todo chip aceita os ajustes extras.
        for (extras in listOf(true, false)) for (nome in nomes) {
            val c = runCatching { MediaCodec.createByCodecName(nome) }.getOrNull() ?: continue
            try {
                c.configure(formato(extras), superficie, null, 0)
                c.setVideoScalingMode(MediaCodec.VIDEO_SCALING_MODE_SCALE_TO_FIT)
                c.start()
                return c
            } catch (_: Exception) {
                c.release()
            }
        }
        throw IllegalStateException("nenhum decodificador aceitou o vídeo")
    }

    private fun formato(extras: Boolean) = MediaFormat.createVideoFormat(mime(config.h265), config.largura, config.altura).apply {
        setInteger(MediaFormat.KEY_PRIORITY, 0)
        setInteger(MediaFormat.KEY_MAX_INPUT_SIZE, 4 * 1024 * 1024)
        setInteger(MediaFormat.KEY_COLOR_STANDARD, MediaFormat.COLOR_STANDARD_BT709)
        setInteger(MediaFormat.KEY_COLOR_RANGE, MediaFormat.COLOR_RANGE_LIMITED)
        setInteger(MediaFormat.KEY_COLOR_TRANSFER, MediaFormat.COLOR_TRANSFER_SDR_VIDEO)
        if (extras) {
            if (Build.VERSION.SDK_INT >= 30) setInteger(MediaFormat.KEY_LOW_LATENCY, 1)
            // Pede o relógio máximo do chip: cada quadro sai antes, mesmo a 60 por segundo.
            setInteger(MediaFormat.KEY_OPERATING_RATE, Short.MAX_VALUE.toInt())
            setInteger("vendor.qti-ext-dec-low-latency.enable", 1)
            setInteger("vendor.qti-ext-dec-picture-order.enable", 1)
        }
    }

    companion object {
        fun mime(h265: Boolean) = if (h265) MediaFormat.MIMETYPE_VIDEO_HEVC else MediaFormat.MIMETYPE_VIDEO_AVC

        fun temH265() = candidatosDe(MediaFormat.MIMETYPE_VIDEO_HEVC).isNotEmpty()

        private fun candidatos(c: Protocolo.Config) = candidatosDe(mime(c.h265))

        /** Só decodificadores do chip, com os de baixa latência na frente. */
        private fun candidatosDe(mime: String): List<String> =
            MediaCodecList(MediaCodecList.ALL_CODECS).codecInfos
                .filter { !it.isEncoder && it.supportedTypes.any { t -> t.equals(mime, true) } }
                .filter { !it.name.contains("secure") && !it.name.startsWith("c2.android") && !it.name.startsWith("OMX.google") }
                .sortedByDescending { nota(it, mime) }
                .map { it.name }

        private fun nota(i: MediaCodecInfo, mime: String): Int {
            var n = 0
            if (i.name.contains("low_latency")) n += 2
            if (Build.VERSION.SDK_INT >= 30 && i.getCapabilitiesForType(mime).isFeatureSupported(MediaCodecInfo.CodecCapabilities.FEATURE_LowLatency)) n += 2
            if (i.name.startsWith("c2.")) n += 1
            return n
        }
    }
}
