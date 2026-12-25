package vip.nyxz.sidespan

import android.annotation.SuppressLint
import android.app.Activity
import android.content.pm.ActivityInfo
import android.os.Build
import android.os.Bundle
import android.view.Surface
import android.view.SurfaceHolder
import android.view.SurfaceView
import android.view.View
import android.view.WindowInsets
import android.view.WindowInsetsController
import android.view.WindowManager
import android.widget.CheckBox
import android.widget.FrameLayout
import android.widget.TextView
import android.widget.Toast

/** A única tela: aberta pelo PC, pergunta se pode, vira o monitor dele e fecha quando ele termina. */
class TelaActivity : Activity(), Cano.Ouvinte, SurfaceHolder.Callback {
    private lateinit var video: SurfaceView
    private lateinit var espera: View
    private lateinit var menu: View
    private var cano: Cano? = null

    /** Guarda decodificador, superfície e configuração, que são mexidos por mais de um fio. */
    private val trava = Any()
    private var superficie: Surface? = null
    private var config: Protocolo.Config? = null
    private var decodificador: Decodificador? = null
    @Volatile private var primeiroQuadro = false
    @Volatile private var conectado = false

    @SuppressLint("ClickableViewAccessibility")
    override fun onCreate(estado: Bundle?) {
        super.onCreate(estado)
        setContentView(R.layout.tela)
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        video = findViewById(R.id.video)
        espera = findViewById(R.id.espera)
        menu = findViewById(R.id.menu)
        video.holder.addCallback(this)
        video.setOnTouchListener { v, e ->
            if (config?.toque == true) {
                if (e.actionMasked == android.view.MotionEvent.ACTION_DOWN) v.requestUnbufferedDispatch(e)
                cano?.enviar(Protocolo.montar(Protocolo.TOQUE, corpo = Dedos.de(e, v.width, v.height)))
            }
            true
        }
        findViewById<View>(R.id.raiz).addOnLayoutChangeListener { _, _, _, _, _, _, _, _, _ -> encaixar() }
        menu.setOnClickListener { abrirMenu(false) }
        findViewById<View>(R.id.continuar).setOnClickListener { abrirMenu(false) }
        findViewById<View>(R.id.encerrar).setOnClickListener {
            abrirMenu(false)
            cano?.desligar()
        }
        if (Build.VERSION.SDK_INT >= 33) onBackInvokedDispatcher.registerOnBackInvokedCallback(0) { voltar() }
        cano = Cano(::ola, this)
        // Aberta sem nenhum PC falando do outro lado: não fica acesa à toa.
        espera.postDelayed({ if (!conectado) finish() }, 20_000)
    }

    override fun onDestroy() {
        cano?.fechar()
        cano = null
        synchronized(trava) { largarVideo() }
        super.onDestroy()
    }

    override fun onWindowFocusChanged(foco: Boolean) {
        super.onWindowFocusChanged(foco)
        if (foco) telaCheia(espera.visibility != View.VISIBLE)
    }

    @Deprecated("Usado apenas antes do Android 13")
    override fun onBackPressed() = voltar()

    private fun voltar() {
        when {
            menu.visibility == View.VISIBLE -> abrirMenu(false)
            espera.visibility == View.VISIBLE -> {
                cano?.desligar()
                finish()
            }
            else -> abrirMenu(true)
        }
    }

    // ---- PC ----

    private fun ola(): ByteArray {
        val modo = tela().supportedModes.maxBy { it.physicalWidth.toLong() * it.physicalHeight * 1000 + it.refreshRate.toInt() }
        return Protocolo.ola(modo.physicalWidth, modo.physicalHeight, Math.round(modo.refreshRate), Decodificador.temH265())
    }

    @Suppress("DEPRECATION")
    private fun tela() = if (Build.VERSION.SDK_INT >= 30) display!! else windowManager.defaultDisplay

    override fun conectou() {
        conectado = true
    }

    /** Um PC lembrado entra direto; qualquer outro depende da resposta da pessoa. */
    private fun perguntar(p: Protocolo.Pedido) {
        val memoria = getPreferences(MODE_PRIVATE)
        val lembrados = memoria.getStringSet(PERMITIDOS, emptySet()).orEmpty()
        if (p.pc in lembrados) {
            responder(true)
            return
        }
        runOnUiThread {
            findViewById<TextView>(R.id.espera_titulo).setText(R.string.pergunta_titulo)
            findViewById<TextView>(R.id.espera_texto).text = getString(R.string.pergunta_texto, p.nome)
            val sempre = findViewById<CheckBox>(R.id.sempre).apply { isChecked = false }
            findViewById<View>(R.id.pergunta).visibility = View.VISIBLE
            findViewById<View>(R.id.permitir).setOnClickListener {
                if (sempre.isChecked) memoria.edit().putStringSet(PERMITIDOS, lembrados + p.pc).apply()
                mostrarEspera(R.string.conectando_titulo, R.string.conectando_texto)
                responder(true)
            }
            findViewById<View>(R.id.recusar).setOnClickListener { responder(false) }
        }
    }

    private fun responder(sim: Boolean) {
        cano?.enviar(Protocolo.montar(Protocolo.RESPOSTA, corpo = byteArrayOf(if (sim) 1 else 0)))
    }

    override fun recebeu(p: Protocolo.Pacote) {
        when (p.tipo) {
            Protocolo.PEDIDO -> Protocolo.pedido(p.corpo)?.let(::perguntar)
            Protocolo.CONFIG -> {
                val c = Protocolo.config(p.corpo) ?: return
                synchronized(trava) {
                    config = c
                    montarVideo()
                }
                runOnUiThread { preparar(c) }
            }
            Protocolo.VIDEO -> synchronized(trava) { decodificador?.receber(p) }
        }
    }

    override fun caiu() {
        synchronized(trava) {
            config = null
            largarVideo()
        }
        runOnUiThread { finish() }
    }

    // ---- Vídeo ----

    override fun surfaceCreated(h: SurfaceHolder) = synchronized(trava) {
        superficie = h.surface
        montarVideo()
    }

    override fun surfaceChanged(h: SurfaceHolder, formato: Int, w: Int, a: Int) = Unit

    override fun surfaceDestroyed(h: SurfaceHolder) = synchronized(trava) {
        superficie = null
        largarVideo()
    }

    private fun montarVideo() {
        largarVideo()
        val s = superficie ?: return
        val c = config ?: return
        primeiroQuadro = false
        if (Build.VERSION.SDK_INT >= 30) runCatching { s.setFrameRate(c.fps.toFloat(), Surface.FRAME_RATE_COMPATIBILITY_FIXED_SOURCE) }
        decodificador = try {
            Decodificador(c, s, ::mostrou, ::pedirChave, ::videoFalhou)
        } catch (_: IllegalStateException) {
            videoFalhou()
            null
        }
        pedirChave()
    }

    private fun largarVideo() {
        decodificador?.fechar()
        decodificador = null
    }

    private fun pedirChave() {
        cano?.enviar(Protocolo.montar(Protocolo.PEDE_CHAVE))
    }

    private fun mostrou(tempo: Long) {
        cano?.enviar(Protocolo.montar(Protocolo.MOSTRADO, tempo))
        if (!primeiroQuadro) {
            primeiroQuadro = true
            runOnUiThread { mostrarVideo() }
        }
    }

    private fun videoFalhou() = runOnUiThread { mostrarEspera(R.string.sem_video_titulo, R.string.sem_video_texto) }

    // ---- Aparência ----

    private fun preparar(c: Protocolo.Config) {
        requestedOrientation = if (c.largura >= c.altura) ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE else ActivityInfo.SCREEN_ORIENTATION_SENSOR_PORTRAIT
        // Escolhe o ritmo do painel: 120 Hz só quando o PC manda 120, para poupar bateria no resto.
        val modos = tela().supportedModes
        val atual = tela().mode
        val alvo = modos.filter { it.physicalWidth == atual.physicalWidth && it.refreshRate + 1 >= c.fps }.minByOrNull { it.refreshRate }
        window.attributes = window.attributes.apply { preferredDisplayModeId = alvo?.modeId ?: 0 }
        findViewById<TextView>(R.id.menu_medidas).text = getString(R.string.medidas, c.largura, c.altura, c.fps)
        encaixar()
    }

    /** Mantém a proporção do PC; na resolução exata a imagem ocupa a tela pixel a pixel. */
    private fun encaixar() {
        val c = config ?: return
        val raiz = findViewById<View>(R.id.raiz)
        if (raiz.width == 0 || raiz.height == 0) return
        var w = raiz.width
        var h = Math.round(w.toFloat() * c.altura / c.largura)
        if (h > raiz.height) {
            h = raiz.height
            w = Math.round(h.toFloat() * c.largura / c.altura)
        }
        val p = video.layoutParams as FrameLayout.LayoutParams
        if (p.width != w || p.height != h) {
            p.width = w
            p.height = h
            video.post { video.layoutParams = p }
        }
    }

    private fun mostrarVideo() {
        if (espera.visibility != View.VISIBLE) return
        espera.visibility = View.GONE
        telaCheia(true)
        val avisos = getPreferences(MODE_PRIVATE)
        if (!avisos.getBoolean("dica", false)) {
            Toast.makeText(this, R.string.dica, Toast.LENGTH_LONG).show()
            avisos.edit().putBoolean("dica", true).apply()
        }
    }

    private fun mostrarEspera(titulo: Int, texto: Int) {
        findViewById<TextView>(R.id.espera_titulo).setText(titulo)
        findViewById<TextView>(R.id.espera_texto).setText(texto)
        findViewById<View>(R.id.pergunta).visibility = View.GONE
        espera.visibility = View.VISIBLE
    }

    private fun abrirMenu(sim: Boolean) {
        menu.visibility = if (sim) View.VISIBLE else View.GONE
        if (sim) findViewById<View>(R.id.continuar).requestFocus() else telaCheia(espera.visibility != View.VISIBLE)
    }

    @Suppress("DEPRECATION")
    private fun telaCheia(sim: Boolean) {
        if (Build.VERSION.SDK_INT >= 30) {
            window.setDecorFitsSystemWindows(false)
            val c = window.insetsController ?: return
            c.systemBarsBehavior = WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
            if (sim) c.hide(WindowInsets.Type.systemBars()) else c.show(WindowInsets.Type.systemBars())
        } else {
            window.decorView.systemUiVisibility = if (sim) View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY or View.SYSTEM_UI_FLAG_FULLSCREEN or View.SYSTEM_UI_FLAG_HIDE_NAVIGATION else 0
        }
    }

    private companion object {
        const val PERMITIDOS = "permitidos"
    }
}
