package vip.nyxz.sidespan

import android.view.MotionEvent
import java.nio.ByteBuffer
import java.nio.ByteOrder

/** Converte um toque no formato do protocolo: 6 bytes por dedo, com posição de 0 a 65535 dentro da imagem. */
object Dedos {
    private const val DESCEU = 0
    private const val MOVEU = 1
    private const val SUBIU = 2
    private const val CANCELOU = 3

    fun de(e: MotionEvent, largura: Int, altura: Int): ByteArray {
        val b = ByteBuffer.allocate(e.pointerCount * 6).order(ByteOrder.LITTLE_ENDIAN)
        for (i in 0 until e.pointerCount) {
            val fase = when (e.actionMasked) {
                MotionEvent.ACTION_DOWN -> DESCEU
                MotionEvent.ACTION_UP -> SUBIU
                MotionEvent.ACTION_CANCEL -> CANCELOU
                MotionEvent.ACTION_POINTER_DOWN -> if (i == e.actionIndex) DESCEU else MOVEU
                MotionEvent.ACTION_POINTER_UP -> if (i == e.actionIndex) SUBIU else MOVEU
                else -> MOVEU
            }
            b.put(e.getPointerId(i).toByte()).put(fase.toByte()).putShort(escala(e.getX(i), largura)).putShort(escala(e.getY(i), altura))
        }
        return b.array()
    }

    fun escala(v: Float, total: Int): Short = (v / total.coerceAtLeast(1) * 65535f).toInt().coerceIn(0, 65535).toShort()
}
