package com.kiseki.anime

import android.content.Intent
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(manifest = Config.NONE, sdk = [34])
class ExternalPlayerIntentTest {
  private val url = "https://example.test/episode.mp4"

  @Test
  fun `entrega la url como video con permiso de lectura`() {
    val intent = ExternalPlayerIntent.build(url, null, null, 0)

    assertEquals(Intent.ACTION_VIEW, intent.action)
    assertEquals(ExternalPlayerIntent.VIDEO_MIME_TYPE, intent.type)
    assertEquals(url, intent.dataString)
    assertTrue(intent.flags and Intent.FLAG_GRANT_READ_URI_PERMISSION != 0)
  }

  @Test
  fun `copia titulo, subtitulos y posicion en milisegundos`() {
    val subtitle = "https://example.test/episode.es.vtt"
    val intent = ExternalPlayerIntent.build(
      url,
      "  Frieren · Episodio 12  ",
      "  $subtitle  ",
      95,
    )

    assertEquals("Frieren · Episodio 12", intent.getStringExtra(Intent.EXTRA_TITLE))
    assertEquals("Frieren · Episodio 12", intent.getStringExtra(ExternalPlayerIntent.TITLE_EXTRA))
    assertArrayEquals(
      arrayOf(subtitle),
      intent.getStringArrayExtra(ExternalPlayerIntent.SUBTITLES_EXTRA),
    )
    assertArrayEquals(
      arrayOf(subtitle),
      intent.getStringArrayExtra(ExternalPlayerIntent.ENABLED_SUBTITLES_EXTRA),
    )
    assertEquals(95_000L, intent.getLongExtra(ExternalPlayerIntent.POSITION_EXTRA, -1))
  }

  @Test
  fun `omite extras vacios y la posicion cero`() {
    val intent = ExternalPlayerIntent.build(url, "   ", "", 0)

    assertFalse(intent.hasExtra(Intent.EXTRA_TITLE))
    assertFalse(intent.hasExtra(ExternalPlayerIntent.TITLE_EXTRA))
    assertFalse(intent.hasExtra(ExternalPlayerIntent.SUBTITLES_EXTRA))
    assertFalse(intent.hasExtra(ExternalPlayerIntent.ENABLED_SUBTITLES_EXTRA))
    assertFalse(intent.hasExtra(ExternalPlayerIntent.POSITION_EXTRA))
    assertNull(intent.getStringExtra(ExternalPlayerIntent.TITLE_EXTRA))
  }
}
