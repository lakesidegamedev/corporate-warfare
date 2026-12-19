package net.lakesidegames.corporatewarfare

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import uniffi.cw_ffi.TakeoverDefenseDto
import uniffi.cw_ffi.WhiteKnightAllyDto

/**
 * The takeover defense dashboard inside Raids: voting control, defender cash headroom, the
 * break-even takeover price, the poison pill state and a disclosed hostile stake or tender.
 * Eligible white knights show their terms, and the ones who refuse say why. Nothing is sent
 * until the player confirms.
 */
@Composable
internal fun TakeoverDefensePanel(store: GameStore, modifier: Modifier = Modifier) {
    val d = store.defense ?: return
    var adopt by remember { mutableStateOf(false) }
    var soliciting by remember { mutableStateOf<WhiteKnightAllyDto?>(null) }
    val cur = store.selectedFirmDto?.currency.orEmpty()
    Panel(modifier) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            PixelIcon("target", size = 14.dp, tint = Palette.gold)
            Spacer(Modifier.width(8.dp))
            Eyebrow("Takeover defence")
            Spacer(Modifier.weight(1f))
            Text(if (d.threat != null) "THREAT" else "CLEAR", color = if (d.threat != null) Palette.warning else Palette.positive, fontFamily = Pixel.font, fontSize = 10.sp)
        }
        val threat = d.threat
        if (threat == null) {
            Text("No raider has disclosed a 5 percent stake or opened a hostile bid against ${d.firmName}.", color = Palette.secondary, fontSize = 12.sp)
        } else {
            Text(
                "${threat.holder} holds ${"%.1f".format(threat.bps / 100.0)} percent of the votes" +
                    (if (threat.kind == "tender") " and has opened a hostile bid." else " without board approval."),
                color = Palette.warning, fontSize = 12.sp, fontWeight = FontWeight.SemiBold,
            )
        }
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            DefenseFigure(
                "Your voting control", "%.1f%%".format(d.votingControlBps / 100.0),
                "How much of the company's voting power you control through shares and board support. Over half means you control it.",
                Modifier.weight(1f),
            )
            DefenseFigure(
                "Break-even takeover price", Format.price(d.breakEvenTakeoverCents, Format.numeraire),
                "A raider would need to offer at least this much per share to take control: the higher of the market price and fair value plus a twenty percent control premium.",
                Modifier.weight(1f),
            )
        }
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            DefenseFigure(
                "Defender cash", Format.compact(d.defenderCashCents, cur),
                "The company's cash in the bank right now, before any takeover costs.",
                Modifier.weight(1f),
            )
            DefenseFigure(
                "Cash headroom", Format.compact(d.cashHeadroomCents, cur),
                "Cash left after covering four weeks of mandatory payroll and debt service. This is what a defence can spend without running short.",
                Modifier.weight(1f),
            )
        }
        // Poison pill state.
        val pill = d.pill
        Column(Modifier.fillMaxWidth().clip(Pixel.shape).background(Palette.panelRaised).border(1.dp, Palette.stroke, Pixel.shape).padding(10.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
            Text("POISON PILL", color = Palette.gold, fontFamily = Pixel.font, fontSize = 10.sp)
            when {
                pill == null || pill.triggeredWeek != null || !pill.active -> {
                    val status = when {
                        pill?.triggeredWeek != null -> "The plan adopted in week ${pill.adoptedWeek} triggered in week ${pill.triggeredWeek} against ${pill.triggerHolder}."
                        pill != null && !pill.active -> "The plan adopted in week ${pill.adoptedWeek} ran out."
                        else -> "No shareholder rights plan is in force."
                    }
                    Text(status, color = Palette.primaryText, fontSize = 12.sp)
                    Text(
                        "Adopting a plan for one year costs a $2,500 legal fee and some reputation. A holder outside control who reaches 10 percent of the votes is diluted by 15 percent through new shares issued to every other holder; the plan is then spent.",
                        color = Palette.secondary, fontSize = 11.sp,
                    )
                    GoldButton("Adopt poison pill", enabled = !store.busy && (pill == null || pill.triggeredWeek != null || !pill.active)) { adopt = true }
                }
                else -> {
                    Text(
                        "Active since week ${pill.adoptedWeek}, ${pill.weeksLeft} weeks left. Triggers at ${"%.0f".format(pill.thresholdBps / 100.0)} percent of the votes and dilutes that holder by ${"%.0f".format(pill.dilutionBps / 100.0)} percent. Needs three board seats and a $2,500 fee.",
                        color = Palette.primaryText, fontSize = 12.sp,
                    )
                }
            }
        }
        // Eligible allies: willing first, then refusals with their plain reason.
        val allies = d.allies.take(4)
        if (allies.isNotEmpty()) {
            Text("WHITE KNIGHTS", color = Palette.gold, fontFamily = Pixel.font, fontSize = 10.sp)
            allies.forEach { ally ->
                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                    Column(Modifier.weight(1f)) {
                        Text(ally.name, color = if (ally.willing) Palette.primaryText else Palette.secondary, fontWeight = FontWeight.SemiBold, fontSize = 12.sp, maxLines = 1)
                        Text(
                            if (ally.willing) "Headroom ${Format.compact(ally.headroomCents, cur)}, will buy ${ally.qty} shares at up to ${Format.price(ally.limitCents, Format.numeraire)} for ${Format.compact(ally.costCents, cur)}, lifting its stake to ${"%.1f".format(ally.stakeAfterBps / 100.0)} percent."
                            else ally.reason,
                            color = if (ally.willing) Palette.secondary else Palette.secondary.copy(alpha = 0.85f), fontSize = 10.sp,
                        )
                    }
                    if (ally.willing) {
                        Spacer(Modifier.width(6.dp))
                        GoldButton("Ask", enabled = !store.busy) { soliciting = ally }
                    }
                }
            }
        } else {
            Text("No other company is eligible to step in.", color = Palette.secondary, fontSize = 11.sp)
        }
    }
    if (adopt) {
        AlertDialog(
            onDismissRequest = { adopt = false },
            containerColor = Palette.panel,
            title = { Text("Adopt a poison pill") },
            text = {
                Column(Modifier.dialogScroll(), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    Text("${d.firmName} pays a $2,500 legal fee and loses reputation. For one year, a holder outside control who reaches 10 percent of the votes triggers new shares equal to 15 percent of the votes, issued to every other holder, diluting that holder. One plan at a time.", color = Palette.secondary, fontSize = 12.sp)
                    Text("Current cash: ${Format.compact(d.defenderCashCents, cur)}. Cash headroom: ${Format.compact(d.cashHeadroomCents, cur)}.", color = Palette.primaryText, fontSize = 12.sp)
                }
            },
            confirmButton = {
                GoldButton("Adopt", enabled = !store.busy) {
                    store.submit(CommandJson.command("AdoptPoisonPill", "firm" to d.firm), "Poison pill adopted.")
                    adopt = false
                }
            },
            dismissButton = { TextButton(onClick = { adopt = false }) { Text("Not now") } },
        )
    }
    soliciting?.let { ally ->
        AlertDialog(
            onDismissRequest = { soliciting = null },
            containerColor = Palette.panel,
            title = { Text("Ask ${ally.name} to step in") },
            text = {
                Column(Modifier.dialogScroll(), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    Text("${ally.name} will buy ${ally.qty} shares of ${d.firmName} on the exchange at up to ${Format.price(ally.limitCents, Format.numeraire)} each, about ${Format.compact(ally.costCents, cur)} in all, lifting its stake to ${"%.1f".format(ally.stakeAfterBps / 100.0)} percent. It pays from its own cash, not yours.", color = Palette.secondary, fontSize = 12.sp)
                }
            },
            confirmButton = {
                GoldButton("Ask", enabled = !store.busy) {
                    store.submit(CommandJson.command("SolicitWhiteKnight", "firm" to d.firm, "ally" to ally.firm), "${ally.name} was asked to step in.")
                    soliciting = null
                }
            },
            dismissButton = { TextButton(onClick = { soliciting = null }) { Text("Not now") } },
        )
    }
}

@Composable
private fun DefenseFigure(label: String, value: String, explanation: String, modifier: Modifier = Modifier) {
    Explain(explanation, modifier) {
        Column {
            Text(label.uppercase(), color = Palette.secondary, fontSize = 9.sp, fontWeight = FontWeight.SemiBold, letterSpacing = 0.5.sp, maxLines = 1)
            Text(value, color = Palette.primaryText, style = GridFigures, fontSize = 13.sp, fontWeight = FontWeight.SemiBold, maxLines = 1)
        }
    }
}
