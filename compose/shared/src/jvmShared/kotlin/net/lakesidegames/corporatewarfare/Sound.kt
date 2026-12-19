package net.lakesidegames.corporatewarfare

/**
 * The procedural sound and haptic layer. Settings decide what is on; each platform installs a
 * [Host] (desktop clips, Android SoundPool, or the Apple audio engine). With no host installed
 * (tests, headless machines, a missing audio device) every call is a quiet no-op.
 */
object Sound {
    interface Host {
        fun play(name: String)
        fun setAmbience(on: Boolean)
        fun haptic(kind: String)
    }

    @Volatile
    var host: Host? = null

    @Volatile
    private var settings: AppSettings? = null

    @Volatile
    private var backgrounded = false

    @Volatile
    private var ambienceOn = false

    fun attach(value: AppSettings) {
        settings = value
        apply()
    }

    fun refresh() {
        apply()
    }

    fun background(on: Boolean) {
        backgrounded = on
        apply()
    }

    fun effectsOn(): Boolean = master() && !mutedByBackground() && (settings?.soundEffects ?: true)

    private fun master(): Boolean = settings?.soundMaster ?: true

    private fun mutedByBackground(): Boolean = backgrounded && (settings?.muteOnBackground ?: true)

    private fun ambienceDesired(): Boolean = master() && !mutedByBackground() && (settings?.soundAmbience ?: false)

    private fun apply() {
        val want = ambienceDesired()
        if (want != ambienceOn) {
            ambienceOn = want
            runCatching { host?.setAmbience(want) }
        }
    }

    fun sfx(name: String) {
        if (effectsOn()) runCatching { host?.play(name) }
    }

    fun haptic(kind: String) {
        if (effectsOn()) runCatching { host?.haptic(kind) }
    }

    fun feedback(name: String, hapticKind: String = "light") {
        if (!effectsOn()) return
        sfx(name)
        haptic(hapticKind)
    }

    /** The sound for an accepted engine command, or null for one with no special cue. */
    fun cueFor(command: String): String? = when (command) {
        "BuildFacility", "ExpandFacility", "RetoolFacility", "ReopenFacility" -> "build"
        "PlaceShareOrder", "IssueShares", "RepurchaseShares", "PayDividend", "RequestLoan",
        "IssueBond", "StartDiligence", "AcceptPlantBid", "BidForPlant", "ListPlant",
        "BuyToStore", "SellFromStore", "RecoverCompany" -> "cash"
        else -> null
    }

    fun command(json: String, hapticKind: String = "light") {
        val name = json.substringAfter("{\"").substringBefore("\"")
        val cue = cueFor(name) ?: return
        feedback(cue, if (cue == "build") "medium" else hapticKind)
    }
}

/** The command name at the front of an action JSON object, for tutorial and sound feedback. */
internal fun commandName(json: String): String = json.substringAfter("{\"").substringBefore("\"")
