package net.lakesidegames.corporatewarfare

import android.app.Activity
import android.media.AudioAttributes
import android.media.MediaPlayer
import android.media.SoundPool
import android.view.HapticFeedbackConstants

/** Android sound and haptics: low-latency SoundPool effects, a quiet looping MediaPlayer bed, and system haptics. */
internal class AndroidSoundHost(private val activity: Activity) : Sound.Host {
    private val pool: SoundPool = SoundPool.Builder()
        .setMaxStreams(4)
        .setAudioAttributes(
            AudioAttributes.Builder()
                .setUsage(AudioAttributes.USAGE_GAME)
                .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
                .build(),
        )
        .build()
    private val sounds = mutableMapOf<String, Int>()
    private val names = listOf("week_tick", "build", "cash", "paper", "alert", "medal")
    private var ambient: MediaPlayer? = null
    private var ambientReady = false

    init {
        for (name in names) {
            val res = activity.resources.getIdentifier(name, "raw", activity.packageName)
            if (res != 0) runCatching { sounds[name] = pool.load(activity, res, 1) }
        }
        runCatching {
            val res = activity.resources.getIdentifier("ambient", "raw", activity.packageName)
            if (res != 0) {
                val player = MediaPlayer.create(activity, res) ?: return@runCatching
                player.isLooping = true
                player.setVolume(0.12f, 0.12f)
                ambient = player
                ambientReady = true
            }
        }
    }

    override fun play(name: String) {
        val id = sounds[name] ?: return
        runCatching { pool.play(id, 0.35f, 0.35f, 1, 0, 1.0f) }
    }

    override fun setAmbience(on: Boolean) {
        val player = ambient ?: return
        if (!ambientReady) return
        runCatching {
            if (on) {
                if (!player.isPlaying) {
                    player.seekTo(0)
                    player.start()
                }
            } else if (player.isPlaying) {
                player.pause()
            }
        }
    }

    override fun haptic(kind: String) {
        val constant = when (kind) {
            "heavy" -> HapticFeedbackConstants.LONG_PRESS
            "medium" -> HapticFeedbackConstants.VIRTUAL_KEY
            else -> HapticFeedbackConstants.KEYBOARD_TAP
        }
        runCatching { activity.window.decorView.performHapticFeedback(constant) }
    }
}
