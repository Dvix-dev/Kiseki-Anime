package com.kiseki.anime

import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.Intent
import android.net.Uri
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.Plugin

/** Argumentos de `play`, en el mismo orden que `AndroidPlayArgs` en Rust. */
@InvokeArg
class ExternalPlayArgs {
  lateinit var url: String
  var title: String? = null
  var subtitleUrl: String? = null
  var startSeconds: Long = 0
}

/**
 * Abre una URL de vídeo en el reproductor externo que elija el usuario.
 *
 * No fija un paquete concreto: el selector del sistema lista cualquier app que
 * pueda reproducir vídeo, como VLC, mpv-android, MX Player o svPlayer. Viajan como
 * extras el título (`title` y `EXTRA_TITLE`), los subtítulos (`subs` y
 * `subs.enable`, que lee MX Player) y la posición inicial en milisegundos
 * (`position`), que los reproductores compatibles aplican al arrancar.
 */
@TauriPlugin
class ExternalPlayerPlugin(private val pluginActivity: Activity) : Plugin(pluginActivity) {
  @Command
  fun play(invoke: Invoke) {
    val args = invoke.parseArgs(ExternalPlayArgs::class.java)
    val url = args.url.trim()

    if (url.isEmpty()) {
      invoke.reject("la URL del medio está vacía")
      return
    }

    val activity = invoke.activity ?: pluginActivity

    activity.runOnUiThread {
      try {
        activity.startActivity(Intent.createChooser(intentFor(args, url), "Reproducir con"))
        invoke.resolve()
      } catch (error: ActivityNotFoundException) {
        invoke.reject("no hay ninguna app instalada que pueda reproducir este vídeo", error)
      } catch (error: SecurityException) {
        invoke.reject("el sistema bloqueó la apertura del reproductor", error)
      }
    }
  }

  private fun intentFor(args: ExternalPlayArgs, url: String): Intent {
    return Intent(Intent.ACTION_VIEW).apply {
      setDataAndType(Uri.parse(url), "video/*")
      addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)

      args.title?.trim()?.takeIf { it.isNotEmpty() }?.let { title ->
        putExtra(Intent.EXTRA_TITLE, title)
        putExtra("title", title)
      }

      args.subtitleUrl?.trim()?.takeIf { it.isNotEmpty() }?.let { subtitle ->
        putExtra("subs", arrayOf(subtitle))
        putExtra("subs.enable", arrayOf(subtitle))
      }

      if (args.startSeconds > 0) {
        putExtra("position", args.startSeconds * 1000)
      }
    }
  }
}
