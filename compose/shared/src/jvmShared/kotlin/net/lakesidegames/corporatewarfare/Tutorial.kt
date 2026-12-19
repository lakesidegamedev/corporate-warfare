package net.lakesidegames.corporatewarfare

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.sizeIn
import androidx.compose.foundation.layout.width
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/** One tutorial step: what to do, why it matters, where it happens, and how it is recognised. */
data class TutorialStep(
    val id: String,
    val title: String,
    val what: String,
    val why: String,
    /** The screen "Show me" opens. */
    val page: String,
    /** Done when the player opens this page, or sends one of these commands, or plays a week. */
    val visit: String? = null,
    val commands: Set<String> = emptySet(),
    val playWeek: Boolean = false,
    /** Only shown in the 2.0 layout, whose screens the step names (Career, Raids). */
    val newLayoutOnly: Boolean = false,
)

/**
 * The guided tutorial: six outcome-based milestones in the 2.0 layout (four in the classic
 * layout and on phones) that tick off when the player actually does them. Screens report
 * visits with [visited]; the store reports every command it submits with [sent]; shells open
 * the page a step asks for through [requestedPage].
 */
object Tutorial {
    val steps = listOf(
        TutorialStep(
            "company", "Read your company",
            "Read Overview: your cash, your weekly profit and your #1 bottleneck.",
            "Cash is what you have in the bank; profit is what the week earned. The What to do now strip at the top names your #1 bottleneck and the next move.",
            page = "office", visit = "office",
        ),
        TutorialStep(
            "week", "Run your first weeks",
            "Press Next week and watch cash change with profit.",
            "Everything happens a week at a time: plants produce, buyers buy, wages and loans get paid. If cash and profit move differently, that is stock, plants or bills tying money up.",
            page = "office", playWeek = true,
        ),
        TutorialStep(
            "margin", "Fix one margin lever",
            "Open a product on Overview and change its price, or pause a losing expense.",
            "A small price or expense change is the quickest way to steady a company. The preview shows the before and after before you confirm.",
            page = "office", commands = setOf("SetPricePosture", "SetPrice", "SetResearchBudget", "SetMarketingBudget", "SetTrainingBudget", "SetAutoProduction"),
        ),
        TutorialStep(
            "goal", "Pick your goal",
            "Open Career to see your ambition and your first medal target.",
            "Your ambition sets what you are playing for and the medal you need to reach. A game started without one is a sandbox with no ending.",
            page = "career", visit = "career", newLayoutOnly = true,
        ),
        TutorialStep(
            "expand", "Expand into demand",
            "Open Openings, pick the build that pays back soonest and review its quote.",
            "Openings lists where demand outruns what is built, with the weeks a plant there would take to pay back. Rivals read the same list, so the best ones go fast. A new plant takes a few weeks to open and its price is fixed when you order it.",
            page = "openings", commands = setOf("BuildFacility", "ExpandFacility"),
        ),
        TutorialStep(
            "rival", "Spot a rival and defend",
            "Open Raids to inspect a warning and see how defence works.",
            "A raid is decided four weeks after it is announced, against the marketing you have on that day. Raising your weekly marketing in the meantime cuts the raider's chance; the alert says what it costs and what it buys.",
            page = "raids", visit = "raids", newLayoutOnly = true,
        ),
    )

    /** The steps on screen: the 2.0 layout adds the ones that name its screens. */
    val active: List<TutorialStep> get() = steps.filter { !it.newLayoutOnly || newLayout }

    var settings: AppSettings? = null
    var done by mutableStateOf(setOf<String>())
        private set
    var hidden by mutableStateOf(false)
    var requestedPage by mutableStateOf<String?>(null)

    /** True while the 2.0 desktop layout is on screen: the steps then name its places, not the 1.x pages. */
    var newLayout by mutableStateOf(false)

    private val newLayoutWhat = mapOf(
        "company" to "Read Overview: your cash, weekly profit and your #1 bottleneck.",
        "week" to "Press Next week in the top strip and watch cash move with profit.",
        "margin" to "On Overview open a product line to change its price, or pause a losing budget.",
        "expand" to "Open Openings, pick the one that pays back soonest and press Build here.",
        "rival" to "Open Raids to inspect a raid warning and how defence works.",
    )

    private val newLayoutWhy = mapOf(
        "company" to "Cash is what you have; profit is what the week earned. The What to do now strip above names your #1 bottleneck and the next move.",
        "expand" to "Openings lists where demand outruns what is built, with the weeks a plant there would take to pay back. Rivals read the same list, so the best ones go fast. A new plant takes a few weeks to open and its price is fixed when you order it.",
    )

    /** What the step asks the player to do, in the words of the layout on screen. */
    fun what(step: TutorialStep): String = if (newLayout) newLayoutWhat[step.id] ?: step.what else step.what

    /** Why the step matters, in the words of the layout on screen. */
    fun why(step: TutorialStep): String = if (newLayout) newLayoutWhy[step.id] ?: step.why else step.why
    private var startTick: UInt? = null

    /** Old 1.x and early 2.0 ids mapped onto the six milestones so existing players are not re-tutored. */
    private val migratedFrom = mapOf(
        "company" to listOf("office", "actions", "stats"),
        "week" to listOf("week", "economy"),
        "margin" to listOf("price", "research"),
        "goal" to listOf("goal"),
        "expand" to listOf("build"),
        "rival" to listOf("raids"),
    )

    fun load(settings: AppSettings) {
        this.settings = settings
        done = migrate(settings.tutorialDone)
        hidden = settings.tutorialHidden
    }

    /** A weekly research budget sized to the company: about 1 in 2,000 of its cash, in steps of 500, never under 500. */
    fun suggestedResearchCents(cashCents: Long): Long = maxOf(50_000L, (cashCents / 2_000 + 25_000) / 50_000 * 50_000)

    /** The research step's live advice: the suggested budget, what it costs a week and what the next level buys. */
    fun researchHint(cashCents: Long, research: uniffi.cw_ffi.ResearchDto): String {
        if (research.level >= research.maxLevel) return "Your company is at the top technology level."
        val budget = suggestedResearchCents(cashCents)
        val remaining = (research.nextThresholdCents - research.progressCents).coerceAtLeast(0)
        val weeks = (remaining + budget - 1) / budget
        return "Try ${Format.money(budget)} a week (about $weeks weeks to level ${research.level.toInt() + 1}). " +
            "That level takes inputs and labour per unit from ${research.intensityBps / 100}% to ${research.nextIntensityBps / 100}% of baseline " +
            "and quality from ${research.qualityBps / 100} to ${research.nextQualityBps / 100}."
    }

    val current: TutorialStep? get() = active.firstOrNull { it.id !in done }
    val finished: Boolean get() = current == null

    private fun complete(step: TutorialStep) {
        if (step.id in done) return
        done = done + step.id
        settings?.chooseTutorial(done, hidden)
    }

    /** Completion ids with old tutorial ids folded into the current six milestones. */
    private fun migrate(saved: Set<String>): Set<String> {
        val current = saved.filter { id -> steps.any { it.id == id } }.toSet()
        val result = current.toMutableSet()
        for ((id, olds) in migratedFrom) {
            if (result.contains(id)) continue
            if (saved.any { it in olds }) result.add(id)
        }
        return result
    }

    fun visited(page: String) {
        steps.filter { it.visit == page }.forEach(::complete)
    }

    fun sent(command: String) {
        steps.filter { command in it.commands }.forEach(::complete)
    }

    fun week(tick: UInt) {
        val start = startTick
        if (start == null) {
            startTick = tick
        } else if (tick > start) {
            steps.filter { it.playWeek }.forEach(::complete)
        }
    }

    fun hide() {
        hidden = true
        settings?.chooseTutorial(done, true)
    }

    fun restart() {
        done = emptySet()
        hidden = false
        startTick = null
        settings?.chooseTutorial(done, false)
    }
}

/** The current step: docked in a corner on desktop, a single slim row on phones. */
@Composable
fun TutorialPanel(compact: Boolean, modifier: Modifier = Modifier, researchHint: String? = null) {
    val step = Tutorial.current ?: return
    if (Tutorial.hidden) return
    val number = Tutorial.active.indexOf(step) + 1
    if (compact) {
        Row(
            modifier.background(Palette.panelRaised).padding(start = 12.dp, end = 4.dp, top = 6.dp, bottom = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            // Grows with large text instead of clipping the number.
            Box(Modifier.sizeIn(minWidth = 20.dp, minHeight = 20.dp).clip(Pixel.small).background(Palette.gold).padding(horizontal = 4.dp), contentAlignment = Alignment.Center) {
                Text("$number", color = Palette.ink, fontWeight = FontWeight.Bold, fontSize = 11.sp, maxLines = 1)
            }
            Spacer(Modifier.width(8.dp))
            Column(Modifier.weight(1f)) {
                Text(step.title, color = Palette.primaryText, fontWeight = FontWeight.Bold, fontSize = 13.sp, maxLines = 1)
                Text(Tutorial.what(step), color = Palette.secondary, fontSize = 11.sp, maxLines = 1, overflow = androidx.compose.ui.text.style.TextOverflow.Ellipsis)
            }
            Text(
                "Show me", color = Palette.ink, fontWeight = FontWeight.Bold, fontSize = 12.sp,
                modifier = Modifier.clip(Pixel.shape).background(Palette.gold)
                    .clickable { Tutorial.requestedPage = step.page }.padding(horizontal = 10.dp, vertical = 5.dp),
            )
            TextButton(onClick = { Tutorial.hide() }) { Text("✕", color = Palette.secondary, fontSize = 13.sp) }
        }
        return
    }
    val shape = Pixel.shape
    Column(
        modifier.clip(shape).background(Palette.panelRaised).border(1.dp, Palette.gold.copy(alpha = 0.6f), shape)
            .padding(horizontal = 14.dp, vertical = 12.dp),
        verticalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.size(22.dp).clip(Pixel.small).background(Palette.gold), contentAlignment = Alignment.Center) {
                Text("$number", color = Palette.ink, fontWeight = FontWeight.Bold, fontSize = 12.sp)
            }
            Spacer(Modifier.width(8.dp))
            Text(step.title, color = Palette.primaryText, fontWeight = FontWeight.Bold, fontSize = 14.sp, modifier = Modifier.weight(1f))
            Text("$number of ${Tutorial.active.size}", color = Palette.secondary, fontSize = 11.sp)
        }
        Text(Tutorial.what(step), color = Palette.primaryText, fontSize = 13.sp)
        Text(Tutorial.why(step), color = Palette.secondary, fontSize = 12.sp)
        if (step.id == "research" && researchHint != null) Text(researchHint, color = Palette.gold, fontSize = 12.sp)
        Row(verticalAlignment = Alignment.CenterVertically) {
            Tutorial.active.forEach { s ->
                Box(
                    Modifier.padding(end = 4.dp).size(7.dp).clip(Pixel.small)
                        .background(if (s.id in Tutorial.done) Palette.positive else if (s == step) Palette.gold else Palette.stroke),
                )
            }
            Spacer(Modifier.weight(1f))
            TextButton(onClick = { Tutorial.hide() }) { Text("Hide", color = Palette.secondary, fontSize = 12.sp) }
            Text(
                "Show me", color = Palette.ink, fontWeight = FontWeight.Bold, fontSize = 13.sp,
                modifier = Modifier.clip(Pixel.shape).background(Palette.gold)
                    .clickable { Tutorial.requestedPage = step.page }.padding(horizontal = 12.dp, vertical = 6.dp),
            )
        }
    }
}
