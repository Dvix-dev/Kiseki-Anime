package com.kiseki.anime

import android.content.Intent
import android.net.Uri

/**
 * Construye el intent con el que se entrega un episodio al reproductor externo.
 *
 * Vive fuera del plugin para poder probarlo sin instanciar la actividad. Los
 * extras son los que leen MX Player (`title`, `subs`, `subs.enable` y
 * `position` en milisegundos) y VLC (`title` y `EXTRA_TITLE`); el resto de
 * reproductores los ignoran sin fallar.
 */
object ExternalPlayerIntent {
  /** Tipo MIME que filtra el selector a aplicaciones de vídeo. */
  const val VIDEO_MIME_TYPE: String = "video/*"

  /** Clave del título visible en los controles del reproductor. */
  const val TITLE_EXTRA: String = "title"

  /** Clave de MX Player con las pistas de subtítulos externos. */
  const val SUBTITLES_EXTRA: String = "subs"

  /** Clave de MX Player que habilita esas pistas al arrancar. */
  const val ENABLED_SUBTITLES_EXTRA: String = "subs.enable"

  /** Clave de MX Player con la posición inicial en milisegundos. */
  const val POSITION_EXTRA: String = "position"

  /**
   * Arma el intent de reproducción.
   *
   * Un título o un subtítulo en blanco se omiten para no enviar extras vacíos,
   * y una posición inicial de cero no añade el extra.
   */
  fun build(url: String, title: String?, subtitleUrl: String?, startSeconds: Long): Intent {
    return Intent(Intent.ACTION_VIEW).apply {
      setDataAndType(Uri.parse(url), VIDEO_MIME_TYPE)
      addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)

      title?.trim()?.takeIf { it.isNotEmpty() }?.let { value ->
        putExtra(Intent.EXTRA_TITLE, value)
        putExtra(TITLE_EXTRA, value)
      }

      subtitleUrl?.trim()?.takeIf { it.isNotEmpty() }?.let { subtitle ->
        putExtra(SUBTITLES_EXTRA, arrayOf(subtitle))
        putExtra(ENABLED_SUBTITLES_EXTRA, arrayOf(subtitle))
      }

      if (startSeconds > 0) {
        putExtra(POSITION_EXTRA, startSeconds * 1000)
      }
    }
  }
}
