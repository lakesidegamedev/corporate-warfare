package net.lakesidegames.corporatewarfare

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import uniffi.cw_ffi.NextActionCardDto
import uniffi.cw_ffi.StatementDto

/** A short label for a card's priority. */
internal fun priorityLabel(priority: String): String = when (priority) {
    "urgent" -> "Urgent"
    "fix_leak" -> "Fix leak"
    "grow" -> "Grow"
    "compete" -> "Compete"
    else -> priority.replaceFirstChar { it.uppercase() }
}

internal fun priorityTint(priority: String): Color = when (priority) {
    "urgent", "fix_leak" -> Palette.warning
    "grow" -> Palette.positive
    else -> Palette.gold
}

/** How many cards are urgent, for the "What now?" pill badge. */
internal fun advisorUrgentCount(store: GameStore): Int =
    store.nextActions?.cards?.count { it.priority == "urgent" } ?: 0

/** The headline of the #1 card, or the quiet reassurance, for the "What now?" pill. */
internal fun advisorHeadline(store: GameStore): String? {
    val actions = store.nextActions ?: return null
    return actions.cards.firstOrNull()?.headline ?: if (actions.quiet) "On track" else null
}

private fun impactText(card: NextActionCardDto, currency: String): String = when {
    card.impactKind == "week" && card.impactCents > 0 -> "About ${Format.compact(card.impactCents, currency)} a week"
    card.impactKind == "at_stake" && card.impactCents > 0 -> "${Format.compact(card.impactCents, currency)} at stake"
    else -> ""
}

/**
 * The always-visible Next Move strip at the top of Overview: at most three ranked cards, or
 * the quiet reassurance with Advance and View Openings. Expanded by default.
 */
@Composable
internal fun NextMoveStrip(store: GameStore, onOpen: (Place) -> Unit, modifier: Modifier = Modifier) {
    val actions = store.nextActions ?: return
    DisposableEffect(store) {
        store.nextActionsOpen = true
        store.refreshNextActions()
        onDispose { store.nextActionsOpen = false }
    }
    var review by remember { mutableStateOf<NextActionCardDto?>(null) }
    val currency = store.selectedFirmDto?.currency.orEmpty()
    Panel(modifier) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            PixelIcon("flag", size = 14.dp, tint = Palette.gold)
            Spacer(Modifier.width(8.dp))
            Eyebrow("What to do now")
            Spacer(Modifier.weight(1f))
            Text(
                if (actions.quiet) "ON TRACK" else "${actions.cards.size} ${if (actions.cards.size == 1) "MOVE" else "MOVES"}",
                color = if (actions.quiet) Palette.positive else Palette.gold, fontFamily = Pixel.font, fontSize = 10.sp,
            )
        }
        if (actions.quiet) {
            Text(actions.quietText, color = Palette.primaryText, fontSize = 13.sp)
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                GoldButton("Advance ${actions.advanceWeeks} weeks", enabled = !store.busy && !store.running) {
                    store.advanceWeeks(actions.advanceWeeks.toInt())
                }
                OutlinedButton(onClick = { placeForTutorialPage(actions.growthPage)?.let(onOpen) }) {
                    Text("View Openings", color = Palette.primaryText)
                }
            }
        } else {
            actions.cards.forEach { card ->
                NextMoveCard(store, card, currency, onOpen = onOpen, onReview = { review = card })
            }
        }
    }
    review?.let { card ->
        BriefReviewTarget(store, card.target, card.headline, card.why, card.actionLabel, card.commands) { review = null }
    }
}

/**
 * The 3-card advisor sheet opened from the "What now?" pill in the desktop top strip and the
 * phone top strip, without leaving the map. Never sends a command on its own.
 */
@Composable
internal fun NextMoveSheet(store: GameStore, onOpenPlace: (Place) -> Unit, onClose: () -> Unit) {
    DisposableEffect(store) {
        store.nextActionsOpen = true
        store.refreshNextActions()
        onDispose { store.nextActionsOpen = false }
    }
    var review by remember { mutableStateOf<NextActionCardDto?>(null) }
    val actions = store.nextActions
    val currency = store.selectedFirmDto?.currency.orEmpty()
    AlertDialog(
        onDismissRequest = onClose,
        containerColor = Palette.panel,
        title = { Text("What to do now", color = Palette.primaryText) },
        text = {
            Column(Modifier.widthIn(min = 280.dp, max = 540.dp).dialogScroll(), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                if (actions == null) {
                    Text("Reading the company...", color = Palette.secondary, fontSize = 12.sp)
                } else if (actions.quiet) {
                    Text(actions.quietText, color = Palette.primaryText, fontSize = 13.sp)
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        GoldButton("Advance ${actions.advanceWeeks} weeks", enabled = !store.busy && !store.running) {
                            store.advanceWeeks(actions.advanceWeeks.toInt())
                            onClose()
                        }
                        OutlinedButton(onClick = {
                            onClose()
                            placeForTutorialPage(actions.growthPage)?.let(onOpenPlace)
                        }) { Text("View Openings", color = Palette.primaryText) }
                    }
                } else {
                    actions.cards.forEach { card ->
                        NextMoveCard(
                            store, card, currency,
                            onOpen = { place ->
                                onClose()
                                onOpenPlace(place)
                            },
                            onReview = { review = card },
                        )
                    }
                }
            }
        },
        confirmButton = { TextButton(onClick = onClose) { Text("Close", color = Palette.secondary) } },
    )
    review?.let { card ->
        BriefReviewTarget(store, card.target, card.headline, card.why, card.actionLabel, card.commands) { review = null }
    }
}

@Composable
private fun NextMoveCard(
    store: GameStore,
    card: NextActionCardDto,
    currency: String,
    onOpen: (Place) -> Unit,
    onReview: (NextActionCardDto) -> Unit,
) {
    val tint = priorityTint(card.priority)
    Column(
        Modifier.fillMaxWidth().clip(Pixel.shape).background(Palette.panelRaised)
            .border(1.dp, tint.copy(alpha = 0.4f), Pixel.shape).padding(10.dp),
        verticalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(
                priorityLabel(card.priority).uppercase(), color = Palette.ink, fontFamily = Pixel.font,
                fontSize = 9.sp, fontWeight = FontWeight.Bold,
                modifier = Modifier.background(tint).padding(horizontal = 6.dp, vertical = 2.dp),
            )
            Spacer(Modifier.width(8.dp))
            Text(card.headline, color = Palette.primaryText, fontWeight = FontWeight.SemiBold, fontSize = 14.sp, modifier = Modifier.weight(1f))
        }
        Text(card.why, color = Palette.secondary, fontSize = 12.sp)
        val impact = impactText(card, currency)
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            if (impact.isNotEmpty()) Text(impact, color = Palette.positive, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
            Spacer(Modifier.weight(1f))
            GoldButton(card.actionLabel, enabled = !store.busy) {
                if (card.target.dialog.isNotBlank()) onReview(card)
                else placeForTutorialPage(card.page)?.let(onOpen)
            }
        }
    }
}

private class BridgeStep(val label: String, val value: Long, val tone: Color, val signed: Boolean = true)

/**
 * A compact, scannable Cash Bridge: opening cash -> operating -> investing -> financing -> tax
 * -> closing cash for the latest quarter, so a player can see at a glance why cash moved even
 * when the company was profitable. Every step has the plain-English explanation on tap or hover.
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun CashBridgePanel(store: GameStore, currency: String, modifier: Modifier = Modifier) {
    val firm = store.selectedFirm ?: return
    val statement: StatementDto? = rememberEngine(store, firm, "cash-bridge", store.overview?.tick) { h ->
        h.statements(firm, "quarter").lastOrNull()
    }
    if (statement == null || statement.weeks == 0u) return
    val moved = statement.cashClosingCents - statement.cashOpeningCents
    fun signed(cents: Long): String = (if (cents > 0) "+" else "") + Format.compact(cents, currency)
    val steps = listOf(
        BridgeStep("Opening cash", statement.cashOpeningCents, Palette.primaryText, signed = false),
        BridgeStep("Operating", statement.cashOperatingCents, if (statement.cashOperatingCents >= 0) Palette.positive else Palette.negative),
        BridgeStep("Investing", statement.cashInvestingCents, if (statement.cashInvestingCents >= 0) Palette.positive else Palette.negative),
        BridgeStep("Financing", statement.cashFinancingCents, if (statement.cashFinancingCents >= 0) Palette.positive else Palette.negative),
        BridgeStep("Tax", statement.cashTaxCents, if (statement.cashTaxCents >= 0) Palette.positive else Palette.negative),
        BridgeStep("Closing cash", statement.cashClosingCents, Palette.gold, signed = false),
    )
    Panel(modifier) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Eyebrow("Cash bridge, ${statement.label}")
            Spacer(Modifier.weight(1f))
            Text(
                "Profit ${Format.compact(statement.netIncomeCents, currency)}, cash ${if (moved >= 0) "up" else "down"} ${Format.compact(kotlin.math.abs(moved), currency)}",
                color = if (moved >= 0) Palette.positive else Palette.negative, fontSize = 11.sp, fontWeight = FontWeight.SemiBold,
            )
        }
        FlowRow(horizontalArrangement = Arrangement.spacedBy(14.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            steps.forEach { step ->
                Explain(Words.about(step.label)) {
                    Column {
                        Text(step.label.uppercase(), color = Palette.secondary, fontSize = 9.sp, fontWeight = FontWeight.SemiBold, letterSpacing = 0.5.sp, maxLines = 1)
                        Text(if (step.signed) signed(step.value) else Format.compact(step.value, currency), color = step.tone, style = GridFigures, fontSize = 13.sp, fontWeight = FontWeight.SemiBold, maxLines = 1)
                    }
                }
            }
        }
    }
}

/** Small tappable "?" chip: opens the plain-English explanation on phones as well as desktops. */
@Composable
internal fun ExplainChip(text: String?, modifier: Modifier = Modifier) {
    if (text.isNullOrBlank()) return
    var open by remember { mutableStateOf(false) }
    Box(modifier) {
        Text(
            "?", color = Palette.gold, fontFamily = Pixel.font, fontSize = 10.sp, fontWeight = FontWeight.Bold,
            modifier = Modifier.described("Explain this figure", androidx.compose.ui.semantics.Role.Button)
                .size(22.dp).clip(Pixel.small).border(1.dp, Palette.gold.copy(alpha = 0.6f), Pixel.small)
                .clickable { open = !open }.padding(5.dp),
        )
        if (open) {
            androidx.compose.ui.window.Popup(
                alignment = Alignment.TopStart,
                offset = androidx.compose.ui.unit.IntOffset(0, 26),
                properties = androidx.compose.ui.window.PopupProperties(focusable = false),
            ) {
                Text(
                    text, color = Palette.primaryText, fontSize = 12.sp, lineHeight = 16.sp,
                    modifier = Modifier.widthIn(max = 280.dp).clip(Pixel.shape).background(Palette.panelRaised)
                        .border(1.dp, Palette.gold.copy(alpha = 0.5f), Pixel.shape).padding(horizontal = 10.dp, vertical = 8.dp),
                )
            }
        }
    }
}
