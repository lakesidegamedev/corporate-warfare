package net.lakesidegames.corporatewarfare

import javax.sound.sampled.AudioSystem
import javax.sound.sampled.Clip
import javax.sound.sampled.FloatControl
import java.io.BufferedInputStream

/**
 * Desktop sound: tiny preloaded WAV clips through javax.sound.sampled. Missing audio devices or
 * headless sessions fail silently so the game still runs normally.
 */
internal object DesktopSoundHost : Sound.Host {
    private val clips = mutableMapOf<String, Clip>()
    private var ambient: Clip? = null
    private var disabled = false

    private fun load(name: String): Clip? {
        if (disabled) return null
        clips[name]?.let { return it }
        return runCatching {
            val stream = DesktopSoundHost::class.java.getResourceAsStream("/sounds/$name.wav")
                ?: return@runCatching null
            val audio = AudioSystem.getAudioInputStream(BufferedInputStream(stream))
            AudioSystem.getClip().also { clip ->
                clip.open(audio)
                setGain(clip, if (name == "ambient") -18f else -9f)
                clips[name] = clip
            }
        }.getOrNull() ?: run {
            if (clips.isEmpty()) disabled = true
            null
        }
    }

    private fun setGain(clip: Clip, decibels: Float) {
        runCatching {
            val control = clip.getControl(FloatControl.Type.MASTER_GAIN) as FloatControl
            control.value = decibels.coerceIn(control.minimum, control.maximum)
        }
    }

    override fun play(name: String) {
        runCatching {
            val clip = load(name) ?: return
            clip.stop()
            clip.framePosition = 0
            clip.start()
        }
    }

    override fun setAmbience(on: Boolean) {
        runCatching {
            val clip = load("ambient") ?: return
            if (on) {
                if (!clip.isRunning) {
                    clip.framePosition = 0
                    clip.loop(Clip.LOOP_CONTINUOUSLY)
                }
            } else {
                clip.stop()
                clip.framePosition = 0
            }
        }
    }

    override fun haptic(kind: String) = Unit
}
