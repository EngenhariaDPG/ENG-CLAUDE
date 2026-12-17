package br.com.dpgengenharia.eng.obras

import android.graphics.Color
import android.os.Bundle
import android.view.View
import androidx.activity.SystemBarStyle
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

/**
 * A janela do JF Obras no Android (17/12, a mesma solução do Eng Campo 1.0.5).
 *
 * O Android 15 desenha o aplicativo por baixo da barra de notificações e da barra de navegação
 * ("edge-to-edge"); o WebView não sabe a altura delas. Aqui o conteúdo ganha um recuo do tamanho das
 * barras (e do teclado, para o campo em que se escreve não ficar escondido): o topo do JF Obras e as
 * abas de baixo ficam visíveis. As barras ficam na cor de fundo do aplicativo, com ícones claros.
 */
class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    // a mesma cor do fundo da janela (apps/obras/src/lib.rs): o JF Obras é escuro
    val fundo = Color.parseColor("#1b1f24")
    enableEdgeToEdge(SystemBarStyle.dark(fundo), SystemBarStyle.dark(fundo))
    super.onCreate(savedInstanceState)
    window.decorView.setBackgroundColor(fundo)
    val conteudo = findViewById<View>(android.R.id.content)
    ViewCompat.setOnApplyWindowInsetsListener(conteudo) { v, insets ->
      val barras = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout())
      val teclado = insets.getInsets(WindowInsetsCompat.Type.ime())
      v.setPadding(barras.left, barras.top, barras.right, maxOf(barras.bottom, teclado.bottom))
      WindowInsetsCompat.CONSUMED
    }
  }
}
