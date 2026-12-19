package net.lakesidegames.corporatewarfare

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.focusable
import androidx.compose.foundation.hoverable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.key
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.isCtrlPressed
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.input.pointer.PointerIcon
import androidx.compose.ui.input.pointer.pointerHoverIcon
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import uniffi.cw_ffi.CommodityDto
import uniffi.cw_ffi.DivisionDto
import uniffi.cw_ffi.DivisionSeriesDto
import uniffi.cw_ffi.GoodSeriesDto
import uniffi.cw_ffi.HeadToHeadDto
import uniffi.cw_ffi.PeriodDto
import uniffi.cw_ffi.ProductLineDto
import uniffi.cw_ffi.RivalMoveFeedDto
import uniffi.cw_ffi.RivalRowDto

/**
 * The primary places of the 2.0 desktop shell, grouped round what the player runs. Secondary
 * tools sit behind a "More" shelf so a first-run player sees a clean core loop: Map, Overview,
 * Plants, Goods, Rivals, Finance and Career. The legacy 1.x duplicates (Office room, Old
 * markets page) are retired; their names still resolve in Find (Ctrl K).
 */
enum class Place(val title: String, val group: String, val key: String, val converted: Boolean, val secondary: Boolean = false) {
    Overview("Overview", "Company", "F2", true),
    Finance("Finance", "Company", "F4", true),
    Research("Research", "Company", "F3", true),
    People("People", "Company", "", true, secondary = true),
    Plants("Plants", "Company", "", true),
    Goods("Goods", "Markets", "F5", true),
    Openings("Openings", "Markets", "", true),
    Regions("Regions", "Markets", "", true, secondary = true),
    Freight("Freight and lanes", "Markets", "", true, secondary = true),
    Auctions("Auctions, listings", "Markets", "", true, secondary = true),
    Map("Map", "Markets", "F1", false),
    League("League table", "Rivals", "F6", true),
    Raids("Raids", "Rivals", "", true),
    Activity("Activity", "Rivals", "", true, secondary = true),
    Deals("Deals and stakes", "Rivals", "", true),
    Economy("Economy", "World", "", true),
    Politics("Politics and laws", "World", "", true, secondary = true),
    Timeline("Timeline", "World", "", true, secondary = true),
    Paper("The paper", "World", "F8", false),
    Inbox("Letters", "World", "", true),
    Portfolio("Portfolio", "You", "F7", true),
    Career("Career", "You", "", true),
    Hall("Hall of Careers", "You", "F9", true, secondary = true),
}

/** Retired place names that still resolve for Ctrl K and old saved deep links. */
internal val retiredPlaceAliases: List<Pair<String, Place>> = listOf(
    "Office room" to Place.Overview,
    "Old markets page" to Place.Goods,
    "Map, freight" to Place.Map,
)

/**
 * The 2.0 layout is the desktop default. A player can switch to the classic layout in Settings; CW_UI=1.0 in the
 * environment or -Dcw.ui=1.0 forces the classic layout for a session, and CW_UI=2.0 forces the new one.
 */
object NewShell {
    private val forced: Boolean? by lazy {
        val v = System.getenv("CW_UI") ?: System.getProperty("cw.ui")
        when (v) { "2.0" -> true; "1.0" -> false; else -> null }
    }

    fun enabled(settings: AppSettings?): Boolean = forced ?: !(settings?.classicLayout ?: false)
}

/**
 * The 2.0 desktop shell: a persistent top strip with the numbers that matter, grouped places on
 * the left, the place in the middle (with the map dockable beside it), and an alert rail on the
 * right with only what the player can act on. Ctrl K opens the command palette over anything.
 */
@Composable
fun TycoonShell(store: GameStore, onSettings: () -> Unit, onMenu: () -> Unit = {}, start: Place = Place.Overview, startPick: ULong? = null) {
    var place by remember { mutableStateOf(start) }
    var palette by remember { mutableStateOf(false) }
    var leaguePick by remember { mutableStateOf(startPick) }
    var docked by remember { mutableStateOf(false) }
    var dockShare by remember { mutableStateOf(DOCK_DEFAULT) }
    var dockLayer by remember { mutableStateOf(MapLayer.Presence) }
    var dockSelected by remember { mutableStateOf<String?>(null) }
    var goodsPick by remember { mutableStateOf<UInt?>(null) }
    // An action opened from a screen (bid for this site, defend this market) with its fields filled in.
    var action by remember { mutableStateOf<Pair<String, Map<String, String>>?>(null) }
    var allActions by remember { mutableStateOf(false) }
    var advisor by remember { mutableStateOf(false) }
    val focus = remember { FocusRequester() }
    LaunchedEffect(Unit) { runCatching { focus.requestFocus() } }
    fun open(p: Place) { place = p; palette = false; action = null; Tutorial.visited(tutorialPage(p)) }
    fun openPalette() { palette = true; Tutorial.visited("actions") }
    DisposableEffect(Unit) { Tutorial.newLayout = true; onDispose { Tutorial.newLayout = false } }
    LaunchedEffect(place) { Tutorial.visited(tutorialPage(place)) }
    // "Show me" in the tutorial opens the place its step needs.
    LaunchedEffect(Tutorial.requestedPage) {
        val wanted = Tutorial.requestedPage ?: return@LaunchedEffect
        if (wanted == "actions") openPalette()
        else placeForTutorialPage(wanted)?.let(::open)
        Tutorial.requestedPage = null
    }
    fun openRival(firm: ULong) { leaguePick = firm; open(Place.League) }
    fun openGood(product: UInt) { goodsPick = product; open(Place.Goods) }
    fun closePalette() { palette = false; action = null; allActions = false }
    Box(
        Modifier.fillMaxSize().background(Palette.ink).focusRequester(focus).focusable()
            .onPreviewKeyEvent { e ->
                // Ctrl held turns a click on a figure into "open beside" and a click on a row into "mark".
                Keys.ctrl = e.isCtrlPressed
                if (e.type != KeyEventType.KeyDown) return@onPreviewKeyEvent false
                when {
                    e.isCtrlPressed && e.key == Key.K -> { if (palette) closePalette() else openPalette(); true }
                    e.isCtrlPressed && e.key == Key.M -> { docked = !docked; true }
                    e.key == Key.Escape && palette -> { closePalette(); true }
                    else -> placeForKey(e.key)?.let { open(it); true } ?: false
                }
            },
    ) {
        DivisionDetailHost(store)
        Column(Modifier.fillMaxSize()) {
            TopStrip(store, onOpen = ::open, onPalette = { openPalette() }, onAdvisor = { advisor = true })
            Box(Modifier.fillMaxWidth().height(1.dp).background(Palette.stroke))
            Row(Modifier.fillMaxWidth().weight(1f)) {
                PlaceNav(place, store.inboxBadge, ::open, onSettings, onMenu, docked) { docked = !docked }
                Box(Modifier.width(1.dp).fillMaxHeight().background(Palette.stroke))
                Box(Modifier.weight(1f).fillMaxHeight()) {
                    val content: @Composable () -> Unit = {
                        androidx.compose.runtime.CompositionLocalProvider(LocalActions provides { cmd, preset -> action = cmd to preset; palette = true }) {
                            PlaceContent(store, place, leaguePick, { leaguePick = it }, ::open, ::openRival, goodsPick)
                        }
                    }
                    if (docked && place != Place.Map) {
                        DockedSplit(dockShare, { dockShare = it }, map = {
                            DockedMap(store, dockLayer, { dockLayer = it }, dockSelected, { dockSelected = it }) { open(Place.Map) }
                        }, page = content)
                    } else content()
                }
                // The side pane: figures opened beside the screen, one above the other to compare.
                if (SidePanes.items.isNotEmpty()) {
                    Box(Modifier.width(1.dp).fillMaxHeight().background(Palette.stroke))
                    SidePaneColumn(Modifier.width(330.dp).fillMaxHeight())
                }
                Box(Modifier.width(1.dp).fillMaxHeight().background(Palette.stroke))
                AlertRail(store, Modifier.width(if (GridPrefs.railFolded) 38.dp else 250.dp).fillMaxHeight(), ::open, ::openRival, ::openGood)
            }
        }
        TutorialPanel(compact = false, modifier = Modifier.align(Alignment.BottomEnd).padding(end = if (GridPrefs.railFolded) 54.dp else 266.dp, bottom = 16.dp).width(360.dp), researchHint = store.research?.let { r -> store.selectedFirmDto?.let { Tutorial.researchHint(it.cashCents, r) } })
        if (advisor) NextMoveSheet(store, onOpenPlace = { p -> advisor = false; open(p) }, onClose = { advisor = false })
        if (palette || GridDemo.find != null) {
            Box(Modifier.fillMaxSize().background(Palette.ink.copy(alpha = 0.7f)).clickable { closePalette() }, contentAlignment = Alignment.TopCenter) {
                Box(Modifier.padding(top = 60.dp).width(900.dp).height(640.dp).border(2.dp, Palette.gold).background(Palette.panel).clickable(enabled = false) {}) {
                    val a = action
                    when {
                        a != null -> CommandCenterScreen(store, onClose = ::closePalette, initialCommand = a.first, preset = a.second)
                        allActions -> CommandCenterScreen(store, onClose = ::closePalette)
                        // Ctrl K finds first: places, goods, companies, divisions, saved views and actions in one list.
                        else -> FindPalette(
                            store, GridDemo.find.orEmpty(), onPlace = ::open, onGood = ::openGood, onRival = ::openRival,
                            onAction = { cmd -> action = cmd to emptyMap() }, onAllActions = { allActions = true }, onClose = ::closePalette,
                        )
                    }
                }
            }
        }
    }
}

/** The tutorial's page id (the 1.x name its steps are written against) for a place of the 2.0 layout. */
internal fun tutorialPage(p: Place): String = when (p) {
    Place.Overview -> "office"
    Place.Research -> "research"
    Place.Economy, Place.Goods -> "markets"
    Place.Regions, Place.Map -> "map"
    Place.Finance -> "stats"
    else -> p.name.lowercase()
}

/** The place a tutorial or advisor page id opens. Handles every id the steps and cards use. */
internal fun placeForTutorialPage(page: String): Place? = when (page) {
    "office", "overview", "company", "divisions" -> Place.Overview
    "research" -> Place.Research
    "markets", "economy", "goods" -> Place.Economy
    "map", "regions" -> Place.Regions
    "openings" -> Place.Openings
    "stats", "finance" -> Place.Finance
    "career" -> Place.Career
    "raids" -> Place.Raids
    "freight", "lane" -> Place.Freight
    "people" -> Place.People
    "plants" -> Place.Plants
    "inbox", "letters" -> Place.Inbox
    "paper" -> Place.Paper
    "hall" -> Place.Hall
    "portfolio" -> Place.Portfolio
    else -> null
}

/** The place a bound key opens, or null when the key is not bound to a place. */
private fun placeForKey(k: Key): Place? {
    val action = KeyBindings.nameOf(k)?.let(KeyBindings::actionFor) ?: return null
    return Place.entries.firstOrNull { "place.${it.name}" == action }
        ?: when (action) {
            "place.Office" -> Place.Overview
            "place.Exchange" -> Place.Goods
            else -> null
        }
}

@Composable
internal fun PlaceContent(store: GameStore, place: Place, leaguePick: ULong?, onLeaguePick: (ULong) -> Unit, open: (Place) -> Unit, openRival: (ULong) -> Unit, goodsPick: UInt? = null) {
    when (place) {
        Place.Overview -> CompanyOverviewScreen(store, onOpen = open)
        Place.Goods -> key(goodsPick) { GoodsScreen(store, goodsPick) }
        Place.Openings -> OpeningsScreen(store)
        Place.Auctions -> AuctionsScreen(store)
        Place.League -> LeagueScreen(store, leaguePick, onLeaguePick)
        Place.Raids -> RaidsScreen(store, openRival)
        Place.Finance -> FinanceScreen(store)
        Place.Research -> ResearchGridScreen(store)
        Place.People -> PeopleScreen(store)
        Place.Plants -> PlantsScreen(store)
        Place.Career -> CareerScreen(store)
        Place.Regions -> RegionsScreen(store)
        Place.Freight -> FreightScreen(store)
        Place.Activity -> ActivityScreen(store, openRival)
        Place.Deals -> DealsScreen(store, openRival)
        Place.Economy -> EconomyScreen(store)
        Place.Politics -> PoliticsScreen(store)
        Place.Map -> DesktopMap(store)
        Place.Timeline -> TimelineScreen(store) { week -> store.paperWeek = week; open(Place.Paper) }
        Place.Paper -> PaperScreen(store)
        Place.Inbox -> LettersScreen(store)
        Place.Portfolio -> PortfolioScreen(store)
        Place.Hall -> HallGridScreen(store)
    }
}

// MARK: Top strip

/** Cash, profit, share price, league rank, net worth, the date and time controls, always in view. Each figure opens its breakdown. */
@Composable
fun TopStrip(store: GameStore, onOpen: (Place) -> Unit, onPalette: () -> Unit, onAdvisor: () -> Unit = {}) {
    val o = store.overview
    val firm = store.selectedFirmDto
    val stock = firm?.let { f -> store.stocks.firstOrNull { it.firm == f.handle } }
    val ranked = store.stocks.sortedByDescending { it.marketCapCents }
    val rank = firm?.let { f -> ranked.indexOfFirst { it.firm == f.handle } + 1 } ?: 0
    val cur = o?.primaryCurrency.orEmpty()
    Row(
        Modifier.fillMaxWidth().height(44.dp).background(Palette.panel).padding(horizontal = 10.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(2.dp),
    ) {
        firm?.let { SectorBadge(it.industry, 22) }
        Spacer(Modifier.width(6.dp))
        Text((firm?.name ?: "No company").uppercase(), color = Palette.gold, fontFamily = Pixel.font, fontSize = 12.sp, maxLines = 1, modifier = Modifier.width(210.dp), overflow = TextOverflow.Ellipsis)
        val profit = o?.quarterNetIncomeCents ?: 0
        val weeks = o?.quarterWeeks?.toInt() ?: 0
        StripFigure("Cash", Format.compact(o?.firmCashCents ?: 0, cur)) { onOpen(Place.Finance) }
        StripFigure(if (weeks >= 13) "Profit, quarter" else "Profit, $weeks wk", Format.compact(profit, cur), if (profit >= 0) Palette.positive else Palette.negative) { onOpen(Place.Finance) }
        StripFigure("Cash in 4 wk", Format.compact(o?.forecastFourWeekCents ?: 0, cur), if ((o?.forecastFourWeekCents ?: 0) >= (o?.firmCashCents ?: 0)) Palette.primaryText else Palette.negative) { onOpen(Place.Finance) }
        stock?.let { s ->
            StripFigure("Share price", Format.price(s.priceCents) + " " + changeText(s.changeWeekBps), changeTint(s.changeWeekBps)) { onOpen(Place.League) }
        }
        if (rank > 0) StripFigure("League, by value", "#$rank of ${ranked.size}", if (rank <= 3) Palette.gold else Palette.primaryText) { onOpen(Place.League) }
        StripFigure("Net worth", Format.compact(o?.investorNetWorthCents ?: 0)) { onOpen(Place.Portfolio) }
        store.economy?.let { e -> StripFigure("Economy", "${e.phase.replaceFirstChar { it.uppercase() }} ${"%.2f%%".format(e.policyRateBps / 100.0)}", economyPhaseTint(e.phase)) { onOpen(Place.Economy) } }
        Spacer(Modifier.weight(1f))
        FocusChip()
        TimeframeStrip()
        Spacer(Modifier.width(10.dp))
        // One tap opens the ranked 3-card advisor without leaving the map.
        Explain("Your single prioritized next move, and two fallbacks: what to do now in plain words.") {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                modifier = Modifier.clip(Pixel.shape).background(Palette.panelRaised).border(1.dp, if (advisorUrgentCount(store) > 0) Palette.warning else Palette.gold, Pixel.shape)
                    .clickable(onClick = onAdvisor).padding(horizontal = 8.dp, vertical = 4.dp),
            ) {
                PixelIcon("flag", size = 12.dp, tint = if (advisorUrgentCount(store) > 0) Palette.warning else Palette.gold)
                Spacer(Modifier.width(4.dp))
                Text(if (advisorUrgentCount(store) > 0) "WHAT NOW? ${advisorUrgentCount(store)}" else "WHAT NOW?", color = Palette.primaryText, fontFamily = Pixel.font, fontSize = 10.sp, maxLines = 1)
            }
        }
        Spacer(Modifier.width(10.dp))
        GridButton("Ctrl K  Actions", false, 10.sp, onPalette)
        Spacer(Modifier.width(10.dp))
        Text(o?.weekLabel.orEmpty(), color = Palette.primaryText, style = GridFigures, fontSize = 14.sp, fontWeight = FontWeight.Bold, maxLines = 1)
        Spacer(Modifier.width(10.dp))
        SpeedControl(store)
        Spacer(Modifier.width(8.dp))
        GoldButton("Next week", enabled = !store.busy && !store.running) { store.advance() }
    }
}

/** The game's one timeframe: every change, trend and bar on every grid follows it unless a grid overrides it. Remembered between sessions. */
@Composable
fun TimeframeStrip() {
    val prefs = LocalAppSettings.current
    androidx.compose.runtime.remember(prefs) { prefs?.let(GridPrefs::load); 0 }
    Explain("How far back every change, trend and bar on the grids looks. A grid can keep its own in its timeframe button.") {
        Row(horizontalArrangement = Arrangement.spacedBy(2.dp), verticalAlignment = Alignment.CenterVertically) {
            Timeframe.entries.forEach { t -> GridButton(t.label, GridPrefs.timeframe == t, 10.sp) { GridPrefs.chooseTimeframe(t, prefs) } }
        }
    }
}

/** The pinned focus every grid follows where it applies (a sector, a region, your own). Its cross unpins it. */
@Composable
fun FocusChip() {
    val prefs = LocalAppSettings.current
    if (GridPrefs.focus == null) return
    Explain("Every grid that can show ${GridPrefs.focusLabel.lowercase()} shows only that. Pin or unpin a focus from any grid's Scope menu.") {
        Row(Modifier.padding(end = 10.dp).border(1.dp, Palette.gold).background(Palette.ink).padding(start = 6.dp), verticalAlignment = Alignment.CenterVertically) {
            Text("FOCUS: " + GridPrefs.focusLabel.uppercase(), color = Palette.gold, fontFamily = Pixel.font, fontSize = 10.sp, maxLines = 1)
            val cross = Modifier.pointerHoverIcon(PointerIcon.Hand).clickable { GridPrefs.chooseFocus(null, "", prefs) }.padding(horizontal = 6.dp, vertical = 3.dp)
            Text("x", color = Palette.gold, fontFamily = Pixel.font, fontSize = 10.sp, modifier = cross)
        }
    }
}

@Composable
private fun StripFigure(label: String, value: String, tone: Color = Palette.primaryText, onClick: () -> Unit) {
    val hover = remember { MutableInteractionSource() }
    val hovered by hover.collectIsHoveredAsState()
    Explain(Words.about(label)) {
        Column(
            Modifier.background(if (hovered) Palette.panelRaised else Color.Transparent).hoverable(hover).pointerHoverIcon(PointerIcon.Hand)
                .clickable(onClick = onClick).padding(horizontal = 8.dp, vertical = 3.dp),
        ) {
            Text(label.uppercase(), color = Palette.secondary, fontSize = 9.sp, fontWeight = FontWeight.SemiBold, letterSpacing = 0.5.sp, maxLines = 1)
            Text(value, color = tone, style = GridFigures, fontSize = 14.sp, fontWeight = FontWeight.SemiBold, maxLines = 1)
        }
    }
}

// MARK: Navigation

@Composable
private fun PlaceNav(place: Place, inbox: Int, onOpen: (Place) -> Unit, onSettings: () -> Unit, onMenu: () -> Unit, docked: Boolean, onDock: () -> Unit) {
    var more by remember { mutableStateOf(false) }
    Column(Modifier.width(168.dp).fillMaxHeight().background(Palette.panel).padding(vertical = 6.dp)) {
        Column(Modifier.weight(1f).verticalScroll(rememberScrollState())) {
            var group = ""
            Place.entries.filter { !it.secondary }.forEach { p ->
                if (p.group != group) {
                    group = p.group
                    Text(group.uppercase(), color = Palette.gold, fontFamily = Pixel.font, fontSize = 10.sp, modifier = Modifier.padding(start = 12.dp, top = 10.dp, bottom = 2.dp))
                }
                NavItem(p.title, KeyBindings.placeKey(p), p == place, if (p == Place.Inbox) inbox else 0) { onOpen(p) }
            }
            if (Place.entries.any { it.secondary }) {
                NavItem(if (more) "Fewer tools" else "More tools", "", false, 0) { more = !more }
                if (more) {
                    Text("TOOLS", color = Palette.gold, fontFamily = Pixel.font, fontSize = 10.sp, modifier = Modifier.padding(start = 12.dp, top = 10.dp, bottom = 2.dp))
                    Place.entries.filter { it.secondary }.forEach { p ->
                        NavItem(p.title, KeyBindings.placeKey(p), p == place, 0) { onOpen(p) }
                    }
                }
            }
        }
        Box(Modifier.fillMaxWidth().height(1.dp).background(Palette.stroke))
        if (place != Place.Map) NavItem(if (docked) "Undock map" else "Dock map", "Ctrl M", docked, 0, onDock)
        NavItem("Settings", "", false, 0, onSettings)
        NavItem("Game menu", "Esc", false, 0, onMenu)
    }
}

@Composable
private fun NavItem(title: String, key: String, selected: Boolean, badge: Int, onClick: () -> Unit) {
    val hover = remember { MutableInteractionSource() }
    val hovered by hover.collectIsHoveredAsState()
    Row(
        Modifier.fillMaxWidth().height(24.dp).background(if (selected) Palette.panelRaised else if (hovered) Palette.panelRaised.copy(alpha = 0.5f) else Color.Transparent)
            .hoverable(hover).pointerHoverIcon(PointerIcon.Hand).clickable(onClick = onClick),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(Modifier.width(3.dp).fillMaxHeight().background(if (selected) Palette.gold else Color.Transparent))
        Spacer(Modifier.width(10.dp))
        Text(title, color = if (selected) Palette.primaryText else Palette.secondary, fontSize = 12.sp, fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal, maxLines = 1, modifier = Modifier.weight(1f))
        if (badge > 0) Text("$badge", color = Palette.ink, style = GridFigures, fontSize = 10.sp, fontWeight = FontWeight.Bold, modifier = Modifier.background(Palette.warning).padding(horizontal = 4.dp))
        else if (key.isNotEmpty()) Text(key, color = Palette.secondary.copy(alpha = 0.6f), fontSize = 10.sp)
        Spacer(Modifier.width(8.dp))
    }
}

// MARK: Alert rail

/** How far back the alert rail looks for raids and rival moves. */
private const val RAIL_WEEKS = 13L

/** The rail's open tab, kept while the player moves between places. */
object RailState {
    var tab by mutableStateOf("Needs you")
}

/**
 * What needs the player, newest first, each line a link to where they act on it. Empty sections
 * are not shown. Folded, the rail is a column of three counts that open their tab.
 */
@Composable
fun AlertRail(store: GameStore, modifier: Modifier, onOpen: (Place) -> Unit, onRival: (ULong) -> Unit, onGood: (UInt) -> Unit = { onOpen(Place.Goods) }, sheet: Boolean = false) {
    val o = store.overview
    val decisions = store.events.filter { it.mandatory }
    // Only what the player can act on: raids and rival moves from the last 13 weeks. Older ones live in the dossier.
    val now = o?.tick?.toLong() ?: 0L
    val recent = { week: UInt -> now - week.toLong() <= RAIL_WEEKS }
    val raids = store.recentRaids.filter { (it.playerDefender || it.playerAttacker) && recent(it.week) }.take(5)
    val mine = store.selectedFirmDto?.name.orEmpty()
    // The moves that touch the player's company come first, then the rest, newest first.
    val moves = store.rivalFeed.filter { recent(it.week) }
        .sortedWith(compareByDescending<RivalMoveFeedDto> { mine.isNotEmpty() && it.text.contains(mine) }.thenByDescending { it.week })
        .take(8)
    val prefs = LocalAppSettings.current
    remember(prefs) { prefs?.let(Watchlist::load); prefs?.let(GridPrefs::load); 0 }
    // A decision already shows under Needs you; do not list it twice.
    val alerts = o?.alerts.orEmpty().filter { a -> decisions.none { d -> a.contains(d.title) } }
    val fired = firedWatchAlerts(store)
    val needs = decisions.size + alerts.size + store.unreadLetters + fired.size + if (o?.pauseInfo != null) 1 else 0
    GridDemo.railTab?.let { RailState.tab = it }
    val tabs = listOf(Triple("Needs you", "!", needs), Triple("Watch", "*", Watchlist.items.size), Triple("Feed", "~", raids.size + moves.size))
    if (GridPrefs.railFolded && !sheet) {
        // Folded: a mark and a count per tab; a click opens the rail on that tab.
        Column(modifier.background(Palette.panel).padding(vertical = 4.dp), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(6.dp)) {
            GridButton("<", false, 9.sp) { GridPrefs.foldRail(false, prefs) }
            tabs.forEach { (name, mark, n) ->
                Explain(name) {
                    Column(
                        Modifier.width(30.dp).border(1.dp, if (name == "Needs you" && n > 0) Palette.warning else Palette.stroke).pointerHoverIcon(PointerIcon.Hand)
                            .clickable { RailState.tab = name; GridPrefs.foldRail(false, prefs) }.padding(vertical = 3.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                    ) {
                        Text(mark, color = if (name == "Needs you" && n > 0) Palette.warning else Palette.gold, fontFamily = Pixel.font, fontSize = 12.sp)
                        Text("$n", color = Palette.primaryText, style = GridFigures, fontSize = 10.sp)
                    }
                }
            }
        }
        return
    }
    Column(modifier.background(Palette.panel)) {
        // Three tabs: what needs you, what you watch, and what rivals did; the last button folds the rail.
        Row(Modifier.fillMaxWidth().background(Palette.ink).padding(horizontal = 4.dp, vertical = 4.dp), horizontalArrangement = Arrangement.spacedBy(3.dp)) {
            tabs.forEach { (name, _, n) -> GridButton(if (n > 0) "$name $n" else name, RailState.tab == name, 9.sp) { RailState.tab = name } }
            Spacer(Modifier.weight(1f))
            if (!sheet) GridButton(">", false, 9.sp) { GridPrefs.foldRail(true, prefs) }
        }
        Column(Modifier.fillMaxWidth().weight(1f).verticalScroll(rememberScrollState()).padding(vertical = 6.dp)) {
            when (RailState.tab) {
                "Watch" -> WatchTab(store, onOpen, onRival, onGood)
                "Feed" -> FeedTab(store, raids, moves, onOpen, onRival)
                else -> NeedsTab(store, decisions, alerts, fired, onOpen)
            }
        }
    }
}

/** A starred item's current figure for its alert: a good's price or a company's share price, in cents. */
private fun watchFigure(store: GameStore, id: String): Pair<String, Long>? = when {
    id.startsWith("good:") -> store.commodities.firstOrNull { "good:" + it.productId == id }?.let { it.name to it.priceCents }
    id.startsWith("firm:") -> store.stocks.firstOrNull { "firm:" + it.name == id }?.let { it.name to it.priceCents }
    else -> null
}

/** The watch alerts that have fired this week, as lines for Needs you. */
internal fun firedWatchAlerts(store: GameStore): List<String> = Watchlist.alerts.mapNotNull { (id, a) ->
    val (name, value) = watchFigure(store, id) ?: return@mapNotNull null
    if (!a.fired(value)) null else "$name is ${if (a.above) "above" else "below"} ${Format.money(a.level)}: now ${Format.money(value)}"
}

@Composable
private fun NeedsTab(store: GameStore, decisions: List<uniffi.cw_ffi.EventDto>, alerts: List<String>, fired: List<String>, onOpen: (Place) -> Unit) {
    val o = store.overview
    run {
        if (fired.isNotEmpty()) {
            RailHeading("Your alerts", fired.size)
            fired.forEach { f -> RailLine(f, "Starred", Palette.warning) { RailState.tab = "Watch" } }
        }
        if (decisions.isNotEmpty() || o?.pauseInfo != null) {
            RailHeading("Needs you", decisions.size)
            o?.pauseInfo?.let { RailLine(it.title, it.detail, Palette.warning) { onOpen(Place.Inbox) } }
            decisions.forEach { e -> RailLine(e.title, if (e.deadline > 0u) "Decide by ${ResultBuckets.weekLabel(e.deadline.toInt())}" else "Decision", Palette.warning) { onOpen(Place.Inbox) } }
        }
        if (alerts.isNotEmpty()) {
            RailHeading("Company", alerts.size)
            alerts.forEach { a -> RailLine(a, null, Palette.gold) { onOpen(Place.Overview) } }
        }
        if (store.unreadLetters > 0) {
            RailHeading("Letters", store.unreadLetters)
            store.letters.filter { !it.read }.take(4).forEach { l -> RailLine(l.summary.ifEmpty { l.salutation }, l.sender.name, Palette.primaryText) { onOpen(Place.Inbox) } }
        }
        if (decisions.isEmpty() && alerts.isEmpty() && fired.isEmpty() && store.unreadLetters == 0 && o?.pauseInfo == null) {
            Text("Nothing needs you this week.", color = Palette.secondary, fontSize = 11.sp, modifier = Modifier.padding(10.dp))
        }
    }
}

/**
 * Starred goods and companies with this week's figure and its change over the game's timeframe,
 * from the five-year closes. Each opens its screen; each can carry one alert (above or below a price).
 */
@Composable
private fun WatchTab(store: GameStore, onOpen: (Place) -> Unit, onRival: (ULong) -> Unit, onGood: (UInt) -> Unit) {
    val tf = GridPrefs.timeframe
    val goods = store.commodities.filter { Watchlist.has("good:" + it.productId) }
    val firms = store.stocks.filter { Watchlist.has("firm:" + it.name) }
    if (goods.isEmpty() && firms.isEmpty()) {
        Text("Star a good or a company in its table (the star shows under the pointer) to keep it here.", color = Palette.secondary, fontSize = 11.sp, lineHeight = 14.sp, modifier = Modifier.padding(10.dp))
        return
    }
    val goodCloses = rememberEngine(store, store.overview?.tick) { h -> h.goodsPriceSeries().associate { it.id.toUInt() to it.values } }.orEmpty()
    val shareCloses = rememberEngine(store, store.overview?.tick) { h -> h.sharePriceSeries().associate { it.id to it.values } }.orEmpty()
    var editing by remember { mutableStateOf<String?>(GridDemo.alertEdit) }
    if (goods.isNotEmpty()) {
        RailHeading("Goods, ${tf.label}", goods.size)
        goods.forEach { g ->
            val id = "good:" + g.productId
            val bps = seriesChangeBps(goodCloses[g.product] ?: g.historyCents, tf)
            WatchLine(g.name, Format.money(g.priceCents), bps, Watchlist.alerts[id], g.priceCents, { editing = if (editing == id) null else id }) { onGood(g.product) }
            if (editing == id) AlertEditor(id, g.priceCents) { editing = null }
        }
    }
    if (firms.isNotEmpty()) {
        RailHeading("Companies, ${tf.label}", firms.size)
        firms.forEach { s ->
            val id = "firm:" + s.name
            val bps = seriesChangeBps(shareCloses[s.firm] ?: s.historyCents, tf)
            WatchLine(s.name, Format.price(s.priceCents), bps, Watchlist.alerts[id], s.priceCents, { editing = if (editing == id) null else id }) { onRival(s.firm) }
            if (editing == id) AlertEditor(id, s.priceCents) { editing = null }
        }
    }
}

/** One alert for one starred item: above or below a price, set or cleared in place. */
@Composable
private fun AlertEditor(id: String, now: Long, onDone: () -> Unit) {
    val current = Watchlist.alerts[id]
    var above by remember { mutableStateOf(current?.above ?: true) }
    var text by remember { mutableStateOf(current?.let { "%.2f".format(it.level / 100.0) } ?: "%.2f".format(now / 100.0)) }
    Column(Modifier.fillMaxWidth().background(Palette.ink).padding(horizontal = 10.dp, vertical = 5.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Row(horizontalArrangement = Arrangement.spacedBy(3.dp), verticalAlignment = Alignment.CenterVertically) {
            Text("Tell me when the price is", color = Palette.secondary, fontSize = 10.sp)
        }
        Row(horizontalArrangement = Arrangement.spacedBy(3.dp), verticalAlignment = Alignment.CenterVertically) {
            GridButton("Above", above, 9.sp) { above = true }
            GridButton("Below", !above, 9.sp) { above = false }
            GridSearch(text, "price", 70.dp, {}, { text = it }, {})
        }
        Row(horizontalArrangement = Arrangement.spacedBy(3.dp)) {
            GridButton("Set", false, 9.sp) {
                text.replace(",", "").replace("$", "").trim().toDoubleOrNull()?.let { Watchlist.setAlert(id, WatchAlert(above, kotlin.math.round(it * 100).toLong())) }
                onDone()
            }
            if (current != null) GridButton("Clear", false, 9.sp) { Watchlist.setAlert(id, null); onDone() }
        }
    }
}

@Composable
private fun WatchLine(name: String, value: String, bps: Long?, alert: WatchAlert?, now: Long, onAlert: () -> Unit, onClick: () -> Unit) {
    val hover = remember { MutableInteractionSource() }
    val hovered by hover.collectIsHoveredAsState()
    val fired = alert?.fired(now) == true
    Row(
        Modifier.fillMaxWidth().background(if (hovered) Palette.panelRaised else Color.Transparent).hoverable(hover)
            .pointerHoverIcon(PointerIcon.Hand).clickable(onClick = onClick).padding(horizontal = 10.dp, vertical = 3.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text("*", color = Palette.gold, fontFamily = Pixel.font, fontSize = 11.sp)
        Spacer(Modifier.width(6.dp))
        Text(name, color = if (fired) Palette.warning else Palette.primaryText, fontSize = 11.sp, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f))
        Text(value, color = Palette.primaryText, style = GridFigures, fontSize = 11.sp)
        Text(bps?.let(::changeText) ?: DASH, color = bps?.let(::changeTint) ?: Palette.secondary, style = GridFigures, fontSize = 11.sp, textAlign = androidx.compose.ui.text.style.TextAlign.End, modifier = Modifier.width(54.dp))
        // The alert mark: the level when one is set, a quiet "!" under the pointer when not.
        Text(
            alert?.let { (if (it.above) ">" else "<") + Format.money(it.level) } ?: "!",
            color = if (fired) Palette.warning else if (alert != null) Palette.gold else if (hovered) Palette.secondary else Color.Transparent,
            style = GridFigures, fontSize = 10.sp, maxLines = 1,
            modifier = Modifier.padding(start = 4.dp).clickable(onClick = onAlert),
        )
    }
}

@Composable
private fun FeedTab(store: GameStore, raids: List<uniffi.cw_ffi.RaidRecordDto>, moves: List<RivalMoveFeedDto>, onOpen: (Place) -> Unit, onRival: (ULong) -> Unit) {
    run {
        if (raids.isEmpty() && moves.isEmpty()) Text("No raids or rival moves in the last 13 weeks.", color = Palette.secondary, fontSize = 11.sp, modifier = Modifier.padding(10.dp))
        if (raids.isNotEmpty()) {
            RailHeading("Raids on you", raids.size)
            raids.forEach { r ->
                val tone = if (r.playerDefender && r.success) Palette.negative else if (r.playerAttacker && r.success) Palette.positive else Palette.secondary
                val other = if (r.playerDefender) r.attacker else r.defender
                val firm = store.stocks.firstOrNull { it.name == other }?.firm
                RailLine(if (r.success) "${r.attacker} took ${r.blocks} ${if (r.blocks == 1u) "plant" else "plants"} from ${r.defender}" else "${r.attacker}'s raid on ${r.defender} failed", "${ResultBuckets.weekLabel(r.week.toInt())} · ${Sectors.name(r.industry)}", tone) { firm?.let(onRival) ?: onOpen(Place.League) }
            }
        }
        if (moves.isNotEmpty()) {
            RailHeading("Rival moves", moves.size)
            moves.forEach { m -> RailLine("${m.firmName}: ${m.text}", ResultBuckets.weekLabel(m.week.toInt()), Palette.primaryText) { onRival(m.firm) } }
        }
    }
}

@Composable
private fun RailHeading(title: String, count: Int) {
    Row(Modifier.fillMaxWidth().padding(start = 10.dp, end = 10.dp, top = 8.dp, bottom = 3.dp), verticalAlignment = Alignment.CenterVertically) {
        Text(title.uppercase(), color = Palette.gold, fontFamily = Pixel.font, fontSize = 10.sp, modifier = Modifier.weight(1f))
        Text("$count", color = Palette.secondary, style = GridFigures, fontSize = 10.sp)
    }
}

@Composable
private fun RailLine(text: String, note: String?, tone: Color, onClick: () -> Unit) {
    val hover = remember { MutableInteractionSource() }
    val hovered by hover.collectIsHoveredAsState()
    Row(
        Modifier.fillMaxWidth().background(if (hovered) Palette.panelRaised else Color.Transparent).hoverable(hover)
            .pointerHoverIcon(PointerIcon.Hand).clickable(onClick = onClick).padding(horizontal = 10.dp, vertical = 3.dp),
    ) {
        Box(Modifier.padding(top = 4.dp).width(4.dp).height(4.dp).background(tone))
        Spacer(Modifier.width(6.dp))
        Column(Modifier.weight(1f)) {
            Text(text, color = Palette.primaryText, fontSize = 11.sp, maxLines = 2, overflow = TextOverflow.Ellipsis, lineHeight = 13.sp)
            if (!note.isNullOrEmpty()) Text(note, color = Palette.secondary, fontSize = 10.sp, maxLines = 1)
        }
    }
}

// MARK: Pieces shared by the screens

/** A row of headline figures above a screen: label over value, tabular, no cards. */
@Composable
@OptIn(androidx.compose.foundation.layout.ExperimentalLayoutApi::class)
fun FigureLine(vararg figures: Triple<String, String, Color>) {
    // The figures wrap onto more lines when the width runs out (a phone), and stay on one line when they fit.
    androidx.compose.foundation.layout.FlowRow(Modifier.fillMaxWidth().background(Palette.panel).border(1.dp, Palette.stroke).padding(horizontal = 6.dp, vertical = 4.dp), horizontalArrangement = Arrangement.spacedBy(18.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
        figures.forEach { (label, value, tone) ->
            Explain(Words.about(label)) {
                Column(Modifier.padding(horizontal = 4.dp)) {
                    Text(label.uppercase(), color = Palette.secondary, fontSize = 9.sp, fontWeight = FontWeight.SemiBold, letterSpacing = 0.5.sp, maxLines = 1)
                    Text(value, color = tone, style = GridFigures, fontSize = 13.sp, fontWeight = FontWeight.SemiBold, maxLines = 1)
                }
            }
        }
    }
}

/**
 * A titled side pane that scrolls on its own: the detail half of a split. On a phone it is not drawn beside the grid:
 * it waits in [PhonePanes] and the phone shell opens it as a page when a row is tapped.
 */
@Composable
fun DetailPane(title: String, modifier: Modifier, content: @Composable ColumnScope.() -> Unit) {
    val host = LocalPhonePanes.current
    if (host != null && !LocalStackedPane.current) { PhonePaneEntry(host, title, content); return }
    DetailPaneBody(title, modifier, content)
}

@Composable
internal fun DetailPaneBody(title: String, modifier: Modifier, content: @Composable ColumnScope.() -> Unit) {
    Column(modifier.border(1.dp, Palette.stroke).background(Palette.panel)) {
        Text(
            title.uppercase(), color = Palette.primaryText, fontFamily = Pixel.font, fontSize = 11.sp, maxLines = 1, overflow = TextOverflow.Ellipsis,
            modifier = Modifier.fillMaxWidth().background(Palette.panelRaised).padding(horizontal = 8.dp, vertical = 5.dp),
        )
        Column(Modifier.fillMaxWidth().weight(1f).verticalScroll(rememberScrollState()).padding(10.dp), verticalArrangement = Arrangement.spacedBy(8.dp), content = content)
    }
}


private fun gridPct(bps: Long): String = "%.1f%%".format(bps / 100.0)
private fun tint(v: Long): Color = if (v > 0) Palette.positive else if (v < 0) Palette.negative else Palette.secondary

// MARK: Company overview

/**
 * The boardroom: headline figures, every division and product line as sortable grids on the left,
 * results by period and the selected division's operations on the right.
 */
@Composable
fun CompanyOverviewScreen(store: GameStore, divisionRows: List<DivisionDto> = store.divisions, lineRows: List<ProductLineDto> = store.productLines, onOpen: (Place) -> Unit = {}) {
    val firm = store.selectedFirmDto ?: run { Box(Modifier.fillMaxSize().padding(16.dp)) { FoundCompanyPanel(store) }; return }
    var division by remember { mutableStateOf(divisionRows.firstOrNull()?.let { it.region + "/" + it.industry }) }
    var editing by remember { mutableStateOf<ProductLineDto?>(null) }
    val cur = firm.currency
    val last = store.history.lastOrNull()
    // On a phone the page scrolls and the three tables take a fixed height each; the division's detail is a page of its own.
    val phone = LocalPhonePanes.current != null
    Column(if (phone) Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(8.dp) else Modifier.fillMaxSize().padding(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        NextMoveStrip(store, onOpen)
        CashBridgePanel(store, cur)
        FigureLine(
            Triple("Company cash", Format.compact(firm.cashCents, cur), Palette.primaryText),
            Triple("Equity", Format.compact(firm.equityCents, cur), Palette.primaryText),
            Triple("Fair value", Format.compact(firm.fairValueCents, Format.numeraire), Palette.primaryText),
            Triple("Share price", Format.price(firm.markCents, Format.numeraire), Palette.primaryText),
            Triple("Your votes", "%.1f%%".format(firm.investorVotesBps / 100.0), Palette.gold),
            Triple("Credit", firm.grade, Palette.primaryText),
            Triple("Plants", "${firm.facilities}", Palette.primaryText),
            Triple("Divisions", "${divisionRows.size}", Palette.primaryText),
            Triple("Revenue, last period", Format.compact(last?.revenueCents ?: 0, cur), Palette.primaryText),
            Triple("Net income, last period", Format.compact(last?.netIncomeCents ?: 0, cur), tint(last?.netIncomeCents ?: 0)),
        )
        Row(if (phone) Modifier.fillMaxWidth().height(1000.dp) else Modifier.fillMaxWidth().weight(1f), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            // Left: the tables. A table is as tall as its rows, up to 38 percent of the page, and the
            // room it does not use goes to the results table below, which scrolls when it is long.
            BoxWithConstraints(Modifier.weight(1.3f).fillMaxHeight()) {
                val cap = maxHeight * 0.38f
                val divHeight = minOf(gridNaturalHeight(divisionRows.size) + 30.dp, cap)
                val lineHeight = minOf(gridNaturalHeight(lineRows.size), cap)
                Column(Modifier.fillMaxSize(), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    val opsAll = rememberEngine(store, store.overview?.tick, divisionRows.size) { h -> divisionRows.associate { d -> (d.region + "/" + d.industry) to h.divisionOps(firm.handle, d.region, d.industry) } }.orEmpty()
                    // Each division week by week for five years: share, revenue and costs, made and sold.
                    val weekly = rememberEngine(store, store.overview?.tick, firm.handle) { h -> h.divisionSeries(firm.handle).associateBy { it.region + "/" + it.industry } }.orEmpty()
                    DataGrid(
                        "Divisions", divisionRows, divisionColumns(opsAll, cur, weekly), key = { it.region + "/" + it.industry },
                        views = GridViews("divisions", DivisionViews, scopes = divisionScopes(divisionRows)),
                        modifier = Modifier.fillMaxWidth().height(divHeight),
                        filterText = { "${Sectors.name(it.industry)} ${it.regionName} ${it.strategyName}" },
                        selected = division, onSelect = { division = it.region + "/" + it.industry }, onOpen = { store.showDivision(it) },
                        breakdown = { d -> "${Sectors.name(d.industry)} in ${d.regionName}: ${d.blocks} plants, ${gridPct(d.shareBps.toLong())} of the market, ${d.strategyName}, " +
                            (if (d.stockWeeks > 0) "${d.stockWeeks} weeks of stock held" else "the company's usual ${d.stockWeeksDefault} weeks of stock") + ", " +
                            (if (d.serves.isEmpty()) "ships wherever the best lane is" else "serves ${d.serves.size} regions") },
                        initialSort = "share",
                    )
                    val lineCloses = rememberEngine(store, store.overview?.tick) { h -> h.goodsPriceSeries().associate { it.id.toUInt() to it.values } }.orEmpty()
                    DataGrid(
                        "Product lines", lineRows, productColumns(lineCloses), key = { it.product },
                        views = GridViews("lines", LineViews, mine = { true }),
                        modifier = Modifier.fillMaxWidth().height(lineHeight + 30.dp),
                        filterText = { it.name }, onSelect = { editing = it }, onOpen = { editing = it },
                        breakdown = { l -> "${l.name}: price ${Format.money(l.priceCents)}, market ${Format.money(l.marketCents)}, normal ${Format.money(l.referenceCents)}, cost ${Format.money(l.unitCostCents)}; made ${Format.count(l.madeLastWeekLots)}, sold ${Format.count(l.soldLastWeekLots)}, in stock ${Format.count(l.stockLots)} lots" },
                        initialSort = "made",
                    )
                    // The results grid shows the periods inside the game's timeframe (All: every period kept).
                    val now = store.overview?.tick?.toLong() ?: 0L
                    val periods = GridPrefs.timeframe.weeks?.let { w -> store.history.filter { it.firstWeek.toLong() + w > now } } ?: store.history
                    DataGrid(
                        "Results by period", periods, periodColumns(cur), key = { it.firstWeek },
                        views = GridViews("results", ResultViews),
                        modifier = Modifier.fillMaxWidth().weight(1f),
                        filterText = { ResultBuckets.weekLabel(it.firstWeek.toInt()) },
                        breakdown = { p -> "From ${ResultBuckets.weekLabel(p.firstWeek.toInt())}, ${p.weeks} weeks: revenue ${Format.compact(p.revenueCents, cur)}, goods ${Format.compact(p.costOfGoodsCents, cur)}, wages ${Format.compact(p.wagesCents, cur)}, running ${Format.compact(p.operatingExpenseCents, cur)}, wear ${Format.compact(p.depreciationCents, cur)}, interest ${Format.compact(p.netInterestCents, cur)}, tax ${Format.compact(p.taxCents, cur)}" },
                        initialSort = "week",
                    )
                }
            }
            // Right: the picked division's operations take the whole column.
            val d = divisionRows.firstOrNull { it.region + "/" + it.industry == division }
            DetailPane(d?.let { "${Sectors.name(it.industry)} · ${it.regionName}" } ?: "Division", Modifier.weight(1f).fillMaxHeight()) {
                if (d == null) Text("Pick a division on the left.", color = Palette.secondary, fontSize = 12.sp)
                else {
                    val me = firm.handle
                    val ops = rememberEngine(store, d.region, d.industry, store.overview?.tick) { h -> h.divisionOps(me, d.region, d.industry) }
                    if (ops != null) DivisionOpsView(ops)
                    GridButton("Open the full division report", false) { store.showDivision(d) }
                }
            }
        }
    }
    editing?.let { line -> PostureDialog(store, line) { editing = null } }
}

private fun divisionColumns(ops: Map<String, uniffi.cw_ffi.DivisionOpsDto?>, cur: String, weekly: Map<String, DivisionSeriesDto> = emptyMap()): List<GridColumn<DivisionDto>> {
    fun o(d: DivisionDto) = ops[d.region + "/" + d.industry]
    fun w(d: DivisionDto) = weekly[d.region + "/" + d.industry]
    // Margin as a percent of revenue and earnings over costs, each week, from the division's own figures.
    fun marginSeries(d: DivisionDto) = w(d)?.let { s -> s.revenueCents.zip(s.costsCents) { r, c -> if (r > 0) (r - c) * 10_000 / r else 0L } }.orEmpty()
    fun earnedSeries(d: DivisionDto) = w(d)?.let { s -> s.revenueCents.zip(s.costsCents) { r, c -> r - c } }.orEmpty()
    return listOf(
        GridColumn("name", "Division", null, numeric = false, text = { "${Sectors.name(it.industry)} · ${it.regionName}" }, bold = true),
        GridColumn("sector", "Sector", 110.dp, numeric = false, text = { Sectors.name(it.industry) }, tone = { Palette.secondary }, topic = "About", dropOrder = 6),
        GridColumn("region", "Region", 110.dp, numeric = false, text = { it.regionName }, tone = { Palette.secondary }, topic = "About", dropOrder = 6),
        GridColumn("strategy", "Strategy", 150.dp, numeric = false, text = { it.strategyName + if (it.retooling) " (retooling)" else "" }, tone = { if (it.retooling) Palette.warning else Palette.secondary }, topic = "About", dropOrder = 2),
        GridColumn("plants", "Plants", 56.dp, text = { "${it.blocks}" }, sort = { it.blocks.toLong() }, total = true, topic = "Operations"),
        GridColumn("share", "Share", 84.dp, text = { gridPct(it.shareBps.toLong()) }, sort = { it.shareBps.toLong() }, bar = { it.shareBps / 10_000f }, tone = { Palette.gold }, scale = 100.0, topic = "Market",
            series = { d -> w(d)?.shareBps.orEmpty() }, fmt = ::gridPct, tip = "The division's share of its market. Its change and trend use the weekly share, five years of it."),
        // The engine reports 0 weeks for "use the company's usual cover" and no regions for "ship wherever the best lane is": neither is a real zero.
        GridColumn("stock", "Stock wks", 70.dp, text = { if (it.stockWeeks > 0) "${it.stockWeeks}" else DASH }, sort = { it.stockWeeks.toLong() }, tone = { if (it.stockWeeks > 0) Palette.primaryText else Palette.secondary }, tip = "Weeks of inputs this division keeps in store. A dash means the company's usual cover.", topic = "Operations"),
        GridColumn("serves", "Serves", 60.dp, text = { if (it.serves.isEmpty()) DASH else "${it.serves.size}" }, sort = { it.serves.size.toLong() }, tone = { if (it.serves.isEmpty()) Palette.secondary else Palette.primaryText }, tip = "Regions this division ships to. A dash means it ships wherever the best lane is.", topic = "Operations"),
        GridColumn("made", "Made", 64.dp, text = { d -> o(d)?.let { Format.count(it.madeMilli / 1000) } ?: DASH }, sort = { d -> o(d)?.madeMilli?.div(1000) ?: Long.MIN_VALUE }, total = true, topic = "Operations", tip = "Lots made last week.",
            series = { d -> w(d)?.madeMilli?.map { it / 1000 }.orEmpty() }),
        GridColumn("sold", "Sold", 64.dp, text = { d -> o(d)?.let { Format.count(it.soldMilli / 1000) } ?: DASH }, sort = { d -> o(d)?.soldMilli?.div(1000) ?: Long.MIN_VALUE }, total = true, topic = "Operations", tip = "Lots sold last week.",
            series = { d -> w(d)?.soldMilli?.map { it / 1000 }.orEmpty() }),
        GridColumn("mpct", "Margin %", 76.dp, text = { d -> marginSeries(d).lastOrNull()?.let(::gridPct) ?: DASH }, sort = { d -> marginSeries(d).lastOrNull() ?: Long.MIN_VALUE }, tone = { d -> tint(marginSeries(d).lastOrNull() ?: 0) },
            series = ::marginSeries, fmt = ::gridPct, scale = 100.0, topic = "Money", tip = "Revenue less costs as a percent of revenue, last week. Its change and trend use the weekly figures."),
        GridColumn("earned", "Earned, week", 92.dp, text = { d -> earnedSeries(d).lastOrNull()?.let { Format.compact(it, cur) } ?: DASH }, sort = { d -> earnedSeries(d).lastOrNull() ?: Long.MIN_VALUE }, tone = { d -> tint(earnedSeries(d).lastOrNull() ?: 0) },
            series = ::earnedSeries, fmt = { Format.compact(it, cur) }, scale = 100.0, total = true, topic = "Money", tip = "Revenue less costs last week, before tax and interest. Its change and trend use the weekly figures."),
        GridColumn("util", "Running", 70.dp, text = { d -> o(d)?.let { gridPct(it.utilisationBps) } ?: DASH }, sort = { d -> o(d)?.utilisationBps ?: Long.MIN_VALUE }, bar = { d -> (o(d)?.utilisationBps ?: 0) / 10_000f }, scale = 100.0, topic = "Operations", tip = "How much of its capacity the division used last week."),
        GridColumn("price", "Price", 80.dp, text = { d -> o(d)?.let { Format.money(it.priceCents) } ?: DASH }, sort = { d -> o(d)?.priceCents ?: Long.MIN_VALUE }, scale = 100.0, topic = "Money"),
        GridColumn("cost", "Unit cost", 80.dp, text = { d -> o(d)?.let { Format.money(it.unitCostCents) } ?: DASH }, sort = { d -> o(d)?.unitCostCents ?: Long.MIN_VALUE }, scale = 100.0, topic = "Money"),
        GridColumn("margin", "Margin", 80.dp, text = { d -> o(d)?.let { Format.signed(it.marginPerLotCents) } ?: DASH }, sort = { d -> o(d)?.marginPerLotCents ?: Long.MIN_VALUE }, tone = { d -> tint(o(d)?.marginPerLotCents ?: 0) }, scale = 100.0, topic = "Money", tip = "Price less unit cost, per lot."),
        GridColumn("weekly", "Margin, week", 92.dp, text = { d -> o(d)?.let { Format.compact(it.marginPerLotCents * it.soldMilli / 1000, cur) } ?: DASH }, sort = { d -> o(d)?.let { it.marginPerLotCents * it.soldMilli / 1000 } ?: Long.MIN_VALUE },
            tone = { d -> tint(o(d)?.marginPerLotCents ?: 0) }, scale = 100.0, total = true, fmt = { Format.compact(it, cur) }, topic = "Money", tip = "Margin per lot times lots sold last week: what the division made over its unit costs."),
    )
}

private fun divisionScopes(rows: List<DivisionDto>): List<ScopeOption<DivisionDto>> =
    rows.map { it.industry }.distinct().sortedBy { Sectors.order.indexOf(it) }.map { ind -> ScopeOption<DivisionDto>("sector:$ind", Sectors.name(ind), "Sector", Sectors.color(ind)) { it.industry == ind } } +
        rows.map { it.region to it.regionName }.distinct().sortedBy { it.second }.map { (id, name) -> ScopeOption<DivisionDto>("region:$id", name, "Region") { it.region == id } }

/** Column keys for a built-in view: "price" shows the figure, "price.Percent" its change in percent over the timeframe. */
internal fun cols(vararg keys: String): List<ColumnSpec> = keys.map { k -> k.split('.').let { ColumnSpec(it[0], if (it.size > 1) ColumnMode.valueOf(it[1]) else ColumnMode.Value) } }

internal val DivisionViews = listOf(
    ViewState("Overview", cols("name", "strategy", "plants", "share", "share.Spark", "util", "weekly"), sort = "share"),
    ViewState("Operations", cols("name", "strategy", "plants", "made", "made.Percent", "sold", "util", "stock", "serves"), sort = "made"),
    ViewState("Money", cols("name", "plants", "price", "cost", "margin", "mpct", "mpct.Change", "earned", "earned.Spark"), sort = "earned"),
)

private fun productColumns(closes: Map<UInt, List<Long>> = emptyMap()): List<GridColumn<ProductLineDto>> = listOf(
    GridColumn("name", "Product", null, numeric = false, text = { it.name }, bold = true),
    GridColumn("price", "Price", 80.dp, text = { Format.money(it.priceCents) }, sort = { it.priceCents }, scale = 100.0, topic = "Price", tip = "Your price this week."),
    GridColumn("market", "Market", 80.dp, text = { Format.money(it.marketCents) }, sort = { it.marketCents }, tone = { Palette.secondary }, scale = 100.0, topic = "Price",
        series = { closes[it.product].orEmpty() }, fmt = { Format.money(it) }, tip = "The market price of a lot. Its change and trend use the weekly closing prices, five years of them."),
    GridColumn("cost", "Cost", 80.dp, text = { if (it.unitCostCents > 0) Format.money(it.unitCostCents) else "n/a" }, sort = { it.unitCostCents }, scale = 100.0, topic = "Money"),
    GridColumn("margin", "Margin", 80.dp, text = { if (it.unitCostCents > 0) Format.signed(it.priceCents - it.unitCostCents) else "" }, sort = { it.priceCents - it.unitCostCents }, tone = { tint(it.priceCents - it.unitCostCents) }, scale = 100.0, topic = "Money"),
    GridColumn("made", "Made", 64.dp, text = { Format.count(it.madeLastWeekLots) }, sort = { it.madeLastWeekLots }, total = true, topic = "Output"),
    GridColumn("sold", "Sold", 70.dp, text = { if (it.madeLastWeekLots > 0) "${it.soldLastWeekLots * 100 / it.madeLastWeekLots}%" else "" }, sort = { if (it.madeLastWeekLots > 0) it.soldLastWeekLots * 100 / it.madeLastWeekLots else -1 },
        bar = { if (it.madeLastWeekLots > 0) it.soldLastWeekLots.toFloat() / it.madeLastWeekLots else 0f }, tip = "The share of last week's output that sold.", topic = "Output"),
    GridColumn("stock", "Stock", 64.dp, text = { Format.count(it.stockLots) }, sort = { it.stockLots }, total = true, topic = "Output"),
    GridColumn("posture", "Posture", 110.dp, numeric = false, text = { postureLabel(it) }, tone = { Palette.secondary }, topic = "About"),
)

internal val LineViews = listOf(
    ViewState("Overview", cols("name", "price", "market", "cost", "margin", "made", "sold", "stock", "posture"), sort = "made"),
    ViewState("Prices", cols("name", "price", "market", "market.Percent", "market.Spark", "cost", "margin"), sort = "margin"),
    ViewState("Stock", cols("name", "made", "sold", "stock", "stock.Bar", "posture"), sort = "stock"),
)

internal val ResultViews = listOf(
    ViewState("Income", cols("week", "revenue", "goods", "wages", "net", "nm"), sort = "week"),
    ViewState("Balance", cols("week", "cash", "equity", "net", "net.Bar"), sort = "week"),
    ViewState("Best periods", cols("week", "revenue", "net", "net.Rank", "nm"), sort = "net"),
)

private fun periodColumns(cur: String): List<GridColumn<PeriodDto>> = listOf(
    GridColumn("week", "Period", null, numeric = false, text = { ResultBuckets.weekLabel(it.firstWeek.toInt()) }, sort = { it.firstWeek.toLong() }, bold = true),
    GridColumn("revenue", "Revenue", 82.dp, text = { Format.compact(it.revenueCents, cur) }, sort = { it.revenueCents }),
    GridColumn("goods", "Goods", 76.dp, text = { Format.compact(it.costOfGoodsCents, cur) }, sort = { it.costOfGoodsCents }, tone = { Palette.secondary }),
    GridColumn("wages", "Wages", 76.dp, text = { Format.compact(it.wagesCents, cur) }, sort = { it.wagesCents }, tone = { Palette.secondary }),
    GridColumn("net", "Net income", 84.dp, text = { Format.compact(it.netIncomeCents, cur) }, sort = { it.netIncomeCents }, tone = { tint(it.netIncomeCents) }),
    GridColumn("cash", "Cash", 80.dp, text = { Format.compact(it.cashCents, cur) }, sort = { it.cashCents }),
    GridColumn("equity", "Equity", 80.dp, text = { Format.compact(it.equityCents, cur) }, sort = { it.equityCents }, shown = true),
    GridColumn("nm", "Net margin", 80.dp, text = { if (it.revenueCents > 0) gridPct(it.netIncomeCents * 10_000 / it.revenueCents) else DASH }, sort = { if (it.revenueCents > 0) it.netIncomeCents * 10_000 / it.revenueCents else Long.MIN_VALUE },
        tone = { tint(it.netIncomeCents) }, scale = 100.0, tip = "Net income as a percent of revenue in the period."),
)

// MARK: Markets: goods

/** Every good in one grid, with the selected good's depth (sellers, buyers, drivers) beside it. */
@Composable
fun GoodsScreen(store: GameStore, startPick: UInt? = null) {
    val goods = store.commodities
    var pick by remember { mutableStateOf(startPick ?: goods.maxByOrNull { it.soldLots }?.product) }
    val shares = rememberEngine(store, store.overview?.tick, goods.size) { h -> goods.associate { g -> g.product to (h.goodDepth(g.product)?.yourShareBps ?: 0L) } }.orEmpty()
    // Five years of weekly figures per good and of closing prices, read once a week for the whole grid.
    val flows = rememberEngine(store, store.overview?.tick) { h -> h.goodsSeries().associateBy { it.product } }.orEmpty()
    val closes = rememberEngine(store, store.overview?.tick) { h -> h.goodsPriceSeries().associate { it.id.toUInt() to it.values } }.orEmpty()
    BoxWithConstraints(Modifier.fillMaxSize().padding(8.dp)) {
        val wide = maxWidth >= 900.dp || LocalPhonePanes.current != null
        Row(Modifier.fillMaxSize(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            DataGrid(
                "Goods", goods, goodsColumns(shares, flows, closes), key = { it.product },
                watchKey = { "good:" + it.productId },
                views = GridViews("goods", GoodsViews, mine = { it.yours || (shares[it.product] ?: 0L) > 0 }, scopes = goodsScopes(goods)),
                modifier = Modifier.weight(1f).fillMaxHeight(),
                filterText = { "${it.name} ${Sectors.name(it.sector)}" },
                selected = pick, onSelect = { pick = it.product }, onOpen = if (wide) null else { g: CommodityDto -> pick = g.product },
                breakdown = { g ->
                    "${g.name}: ${Format.money(g.priceCents)} a lot, normal ${Format.money(g.referenceCents)}. Made ${Format.count(g.madeLots)}, sold ${Format.count(g.soldLots)}, " +
                        "imported ${Format.count(g.importedLots)}, exported ${Format.count(g.exportedLots)}, in stock ${Format.count(g.stockLots)}. Your share ${gridPct(shares[g.product] ?: 0)}"
                },
                initialSort = "sold",
            )
            if (wide) {
                val g = goods.firstOrNull { it.product == pick }
                DetailPane(g?.name ?: "Good", Modifier.width(460.dp).fillMaxHeight()) {
                    if (g == null) Text("Pick a good on the left.", color = Palette.secondary, fontSize = 12.sp) else GoodDepthSection(store, g.product)
                }
            }
        }
    }
}

private fun goodsColumns(shares: Map<UInt, Long>, flows: Map<UInt, GoodSeriesDto>, closes: Map<UInt, List<Long>>): List<GridColumn<CommodityDto>> = listOf(
    GridColumn("name", "Good", null, minWidth = 190.dp, numeric = false, text = { it.name + if (it.yours) " *" else "" }, tone = { if (it.yours) Palette.gold else Palette.primaryText }, bold = true),
    GridColumn("sector", "Sector", 120.dp, numeric = false, text = { if (it.sector == "other") DASH else Sectors.name(it.sector) }, tone = { Palette.secondary }, topic = "About"),
    GridColumn("price", "Price", 84.dp, text = { Format.money(it.priceCents) }, sort = { it.priceCents }, series = { closes[it.product] ?: it.historyCents }, fmt = { Format.money(it) }, scale = 100.0, topic = "Price",
        tip = "The price of a lot this week. Its change, percent and trend use the weekly closing prices, five years of them."),
    GridColumn("vsnormal", "Vs normal", 76.dp, text = { if (it.referenceCents > 0) changeText((it.priceCents - it.referenceCents) * 10_000 / it.referenceCents) else "" },
        sort = { if (it.referenceCents > 0) (it.priceCents - it.referenceCents) * 10_000 / it.referenceCents else 0 }, tone = { tint(it.priceCents - it.referenceCents) }, tip = "The price now against the good's normal price.", dropOrder = 1, scale = 100.0, topic = "Price"),
    GridColumn("week", "Week", 62.dp, text = { changeText(it.changeWeekBps) }, sort = { it.changeWeekBps }, tone = { changeTint(it.changeWeekBps) }, dropOrder = 2, scale = 100.0, topic = "Price", tip = "The price change over the last week, whatever the timeframe."),
    GridColumn("made", "Made", 72.dp, text = { Format.count(it.madeLots) }, sort = { it.madeLots }, series = { flows[it.product]?.made.orEmpty() }, total = true, topic = "Supply", tip = "Lots made last week. Its change and trend use the weekly figures, five years of them."),
    GridColumn("sold", "Sold", 72.dp, text = { Format.count(it.soldLots) }, sort = { it.soldLots }, series = { flows[it.product]?.sold.orEmpty() }, total = true, topic = "Supply", tip = "Lots sold last week. Its change and trend use the weekly figures, five years of them."),
    GridColumn("through", "Sell-through", 84.dp, text = { if (it.madeLots > 0) "${it.soldLots * 100 / it.madeLots}%" else "" }, sort = { if (it.madeLots > 0) it.soldLots * 100 / it.madeLots else -1 },
        bar = { if (it.madeLots > 0) (it.soldLots.toFloat() / it.madeLots) else 0f }, tip = "Sold as a share of what was made.", topic = "Supply"),
    GridColumn("stock", "Stock", 70.dp, text = { Format.count(it.stockLots) }, sort = { it.stockLots }, series = { flows[it.product]?.stock.orEmpty() }, total = true, topic = "Supply"),
    GridColumn("imported", "Imported", 72.dp, text = { if (it.importedLots > 0) Format.count(it.importedLots) else "" }, sort = { it.importedLots }, series = { flows[it.product]?.imported.orEmpty() }, tone = { Palette.positive }, dropOrder = 4, total = true, topic = "Trade"),
    GridColumn("exported", "Exported", 72.dp, text = { if (it.exportedLots > 0) Format.count(it.exportedLots) else "" }, sort = { it.exportedLots }, series = { flows[it.product]?.exported.orEmpty() }, tone = { Palette.secondary }, dropOrder = 4, total = true, topic = "Trade"),
    GridColumn("yours", "Your share", 80.dp, text = { (shares[it.product] ?: 0L).let { s -> if (s > 0) gridPct(s) else "" } }, sort = { shares[it.product] ?: 0L },
        series = { g -> flows[g.product]?.let { f -> f.yourSold.zip(f.sold) { y, t -> if (t > 0) y * 10_000 / t else 0L } }.orEmpty() }, fmt = ::gridPct,
        bar = { (shares[it.product] ?: 0L) / 10_000f }, tone = { Palette.gold }, tip = "Your share of what was sold of this good. Its change and trend use your weekly sales against everyone's.", scale = 100.0, topic = "You"),
)

private fun goodsScopes(goods: List<CommodityDto>): List<ScopeOption<CommodityDto>> =
    goods.map { it.sector }.filter { it != "other" }.distinct().sortedBy { Sectors.order.indexOf(it) }.map { sec -> ScopeOption<CommodityDto>("sector:$sec", Sectors.name(sec), "Sector", Sectors.color(sec)) { it.sector == sec } }

internal val GoodsViews = listOf(
    ViewState("Overview", cols("name", "sector", "price", "price.Percent", "price.Spark", "made", "sold", "sold.Percent", "through", "stock", "yours"), sort = "sold"),
    ViewState("Prices", cols("name", "sector", "price", "vsnormal", "week", "price.Change", "price.Percent", "price.Spark"), sort = "price.Percent"),
    ViewState("Supply", cols("name", "sector", "made", "made.Percent", "sold", "sold.Percent", "through", "stock", "stock.Spark"), sort = "made"),
    ViewState("My business", cols("name", "sector", "price", "price.Percent", "yours", "yours.Change", "yours.Spark", "sold", "stock"), sort = "yours", filters = listOf(Filter(FilterOp.Mine))),
    ViewState("Trade", cols("name", "sector", "price", "price.Percent", "imported", "imported.Change", "exported", "exported.Change", "made"), sort = "imported"),
)

// MARK: Rivals: league table

/** Every company ranked, with the picked company's dossier and your head to head beside it. */
@Composable
fun LeagueScreen(store: GameStore, pick: ULong?, onPick: (ULong) -> Unit) {
    val rows = rememberEngine(store, store.overview?.tick) { it.rivalsBoard() }.orEmpty()
    val me = store.selectedFirm
    val ranked = rows.sortedByDescending { it.marketCapCents }
    val rank = ranked.mapIndexed { i, r -> r.firm to (i + 1) }.toMap()
    val maxCap = ranked.firstOrNull()?.marketCapCents?.coerceAtLeast(1) ?: 1
    val stocks = store.stocks.associateBy { it.firm }
    val chosen = pick ?: ranked.firstOrNull { !it.yours }?.firm
    // Four-week results for every company (up to five years) and, for the Against me view, the goods each shares with you.
    val periods = rememberEngine(store, store.overview?.tick, rows.size) { h -> rows.associate { it.firm to h.history(it.firm) } }.orEmpty()
    val contest = rememberEngine(store, store.overview?.tick, rows.size, me) { h -> if (me == null) emptyMap<ULong, List<HeadToHeadDto>>() else rows.filter { !it.yours }.associate { it.firm to h.headToHead(me, it.firm) } }.orEmpty()
    val raidsOnYou = store.recentRaids.filter { it.playerDefender }.groupingBy { it.attacker }.eachCount()
    // Five years of share closes, and debt by week for a year and by quarter for the career.
    val shareCloses = rememberEngine(store, store.overview?.tick) { h -> h.sharePriceSeries().associate { it.id to it.values } }.orEmpty()
    val debtWeeks = rememberEngine(store, store.overview?.tick) { h -> h.debtSeries("week").associate { it.id to it.values } }.orEmpty()
    val debtQuarters = rememberEngine(store, store.overview?.tick) { h -> h.debtSeries("quarter").associate { it.id to it.values } }.orEmpty()
    Row(Modifier.fillMaxSize().padding(8.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        DataGrid(
            "League table", rows, leagueColumns(rank, maxCap, stocks, periods, contest, raidsOnYou, LeagueHistory(shareCloses, debtWeeks, debtQuarters)), key = { it.firm },
            watchKey = { "firm:" + it.name },
            views = GridViews("league", LeagueViews, mine = { it.yours }, scopes = leagueScopes(rows)),
            modifier = Modifier.weight(1f).fillMaxHeight(),
            filterText = { "${it.name} ${Sectors.name(it.industry)}" },
            selected = chosen, onSelect = { onPick(it.firm) },
            breakdown = { r ->
                "${r.name}: revenue ${Format.compact(r.revenueCents)}, profit ${Format.compact(r.profitCents)}, cash ${Format.compact(r.cashCents)}, debt ${Format.compact(r.debtCents)}, " +
                    "value ${Format.compact(r.marketCapCents)}, ${r.divisions} divisions" + (stocks[r.firm]?.takeIf { it.yourShares > 0 }?.let { ", you hold ${Format.count(it.yourShares)} shares" } ?: "")
            },
            initialSort = "cap",
        )
        val them = rows.firstOrNull { it.firm == chosen }
        DetailPane(them?.let { "Dossier: ${it.name}" } ?: "Dossier", Modifier.width(560.dp).fillMaxHeight()) {
            if (them == null || chosen == null) {
                Text("Pick a company on the left.", color = Palette.secondary, fontSize = 12.sp)
                return@DetailPane
            }
            if (me != null && !them.yours) {
                val h2h = rememberEngine(store, chosen, me, store.overview?.tick) { h -> h.headToHead(me, chosen) }.orEmpty()
                if (h2h.isNotEmpty()) {
                    DataGrid(
                        "Head to head", h2h, headToHeadColumns(), key = { it.product },
                        modifier = Modifier.fillMaxWidth().height((70 + 24 * h2h.size.coerceAtMost(8)).dp),
                        filterText = { it.name }, initialSort = "theirs",
                    )
                }
            }
            // The exchange lives here: buy and sell this company's shares from its dossier.
            var trading by remember { mutableStateOf(false) }
            val line = stocks[chosen]
            if (line != null && !them.yours) {
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    GoldButton("Buy shares") { trading = true }
                    if (line.yourShares > 0) GridButton("Sell", false) { trading = true }
                }
                if (trading) StockDialog(store, line, showPage = false) { trading = false }
            }
            val page = rememberEngine(store, chosen, store.overview?.tick) { h -> h.companyPage(chosen) }
            if (page != null) CompanyPageBody(store, page, onOpenFirm = onPick, onTrade = null)
        }
    }
}

private fun leagueColumns(
    rank: Map<ULong, Int>, maxCap: Long, stocks: Map<ULong, uniffi.cw_ffi.StockDto>, periods: Map<ULong, List<PeriodDto>>,
    contest: Map<ULong, List<HeadToHeadDto>>, raidsOnYou: Map<String, Int>, hist: LeagueHistory = LeagueHistory(),
): List<GridColumn<RivalRowDto>> = listOf(
    // The company's name leads: its rank and sector badge sit in front of it. Your own company is gold.
    GridColumn("name", "Company", null, minWidth = 210.dp, numeric = false, text = { it.name }, tone = { if (it.yours) Palette.gold else Palette.primaryText }, bold = true,
        lead = { r ->
            Text("${rank[r.firm] ?: ""}", color = Palette.secondary, style = GridFigures, textAlign = androidx.compose.ui.text.style.TextAlign.End, modifier = Modifier.width(20.dp), maxLines = 1)
            Spacer(Modifier.width(6.dp))
            SectorBadge(r.industry, 14)
        }),
    GridColumn("sector", "Sector", 118.dp, numeric = false, text = { Sectors.name(it.industry) }, tone = { Palette.secondary }, topic = "About"),
    GridColumn("revenue", "Revenue", 84.dp, text = { Format.compact(it.revenueCents) }, sort = { it.revenueCents }, series = { r -> periods[r.firm].orEmpty().filter { it.weeks >= 4u }.map { it.revenueCents } }, step = 4,
        fmt = { Format.compact(it) }, scale = 100.0, total = true, topic = "Results", tip = "Revenue. Its change, percent and trend compare whole four-week results (the period still running is left out), which the game keeps for five years."),
    GridColumn("profit", "Profit", 80.dp, text = { Format.compact(it.profitCents) }, sort = { it.profitCents }, tone = { tint(it.profitCents) }, series = { r -> periods[r.firm].orEmpty().filter { it.weeks >= 4u }.map { it.netIncomeCents } }, step = 4,
        fmt = { Format.compact(it) }, scale = 100.0, total = true, topic = "Results", tip = "Profit after interest and tax. Its change and trend compare four-week results."),
    GridColumn("margin", "Margin", 62.dp, text = { it.netMarginBps?.let(::gridPct) ?: "" }, sort = { it.netMarginBps ?: Long.MIN_VALUE }, tone = { tint(it.netMarginBps ?: 0) }, dropOrder = 2, scale = 100.0, topic = "Results"),
    GridColumn("cash", "Cash", 78.dp, text = { Format.compact(it.cashCents) }, sort = { it.cashCents }, series = { r -> periods[r.firm].orEmpty().map { it.cashCents } }, step = 4, fmt = { Format.compact(it) }, dropOrder = 3, scale = 100.0, total = true, topic = "Balance sheet"),
    GridColumn("debt", "Debt", 78.dp, text = { Format.compact(it.debtCents) }, sort = { it.debtCents }, tone = { Palette.secondary }, dropOrder = 4, scale = 100.0, total = true, topic = "Balance sheet",
        series = { hist.debtWeeks[it.firm].orEmpty() }, longSeries = { hist.debtQuarters[it.firm].orEmpty() }, longStep = 13, fmt = { Format.compact(it) },
        tip = "Debt at the close. Its change and trend use the weekly balance for a year and the quarterly balance beyond."),
    GridColumn("price", "Share", 72.dp, text = { Format.price(it.sharePriceCents) }, sort = { it.sharePriceCents }, series = { hist.shares[it.firm] ?: stocks[it.firm]?.historyCents.orEmpty() }, fmt = { Format.price(it) }, scale = 100.0, topic = "Shares",
        tip = "The share price. Its change, percent and trend use the weekly closing prices, five years of them."),
    GridColumn("week", "Week", 60.dp, text = { stocks[it.firm]?.let { s -> changeText(s.changeWeekBps) } ?: "" }, sort = { stocks[it.firm]?.changeWeekBps ?: 0 }, tone = { changeTint(stocks[it.firm]?.changeWeekBps ?: 0) }, scale = 100.0, topic = "Shares"),
    GridColumn("quarter", "Quarter", 64.dp, text = { stocks[it.firm]?.let { s -> changeText(s.changeQuarterBps) } ?: "" }, sort = { stocks[it.firm]?.changeQuarterBps ?: 0 }, tone = { changeTint(stocks[it.firm]?.changeQuarterBps ?: 0) }, scale = 100.0, topic = "Shares"),
    GridColumn("cap", "Value", 96.dp, text = { Format.compact(it.marketCapCents) }, sort = { it.marketCapCents }, bar = { it.marketCapCents.toFloat() / maxCap }, fmt = { Format.compact(it) }, scale = 100.0, total = true, topic = "Shares",
        tip = "Market value: share price times shares issued."),
    GridColumn("fair", "Fair price", 76.dp, text = { stocks[it.firm]?.let { s -> Format.price(s.fairCents) } ?: DASH }, sort = { stocks[it.firm]?.fairCents ?: Long.MIN_VALUE }, scale = 100.0, topic = "Shares", tip = "What the market's own valuation says a share is worth."),
    GridColumn("float", "Float", 62.dp, text = { stocks[it.firm]?.let { s -> gridPct(s.floatBps) } ?: DASH }, sort = { stocks[it.firm]?.floatBps ?: Long.MIN_VALUE }, scale = 100.0, topic = "Shares", tip = "The share of the company held by outside investors, which anyone can buy."),
    GridColumn("divisions", "Divs", 44.dp, text = { "${it.divisions}" }, sort = { it.divisions.toLong() }, dropOrder = 5, total = true, topic = "About"),
    GridColumn("held", "You hold", 72.dp, text = { stocks[it.firm]?.yourShares?.takeIf { s -> s > 0 }?.let { s -> Format.count(s) } ?: "" }, sort = { stocks[it.firm]?.yourShares ?: 0 }, tone = { Palette.gold }, dropOrder = 6, topic = "You"),
    GridColumn("overlap", "Shared goods", 92.dp, text = { r -> contest[r.firm]?.size?.takeIf { it > 0 }?.toString() ?: "" }, sort = { r -> contest[r.firm]?.size?.toLong() ?: 0 }, topic = "Against you", tip = "Goods both of you sold last week."),
    GridColumn("theirlots", "Their lots", 80.dp, text = { r -> contest[r.firm]?.sumOf { it.theirLots }?.takeIf { it > 0 }?.let(Format::count) ?: "" }, sort = { r -> contest[r.firm]?.sumOf { it.theirLots } ?: 0 }, total = true, topic = "Against you", tip = "What they sold last week of the goods you also sell."),
    GridColumn("raids", "Raids on you", 92.dp, text = { r -> raidsOnYou[r.name]?.toString() ?: "" }, sort = { r -> raidsOnYou[r.name]?.toLong() ?: 0 }, tone = { Palette.negative }, total = true, topic = "Against you", tip = "Their raids on your businesses in the raid log."),
)

/** The league's long histories, read once a week for the whole table. */
internal class LeagueHistory(
    val shares: Map<ULong, List<Long>> = emptyMap(),
    val debtWeeks: Map<ULong, List<Long>> = emptyMap(),
    val debtQuarters: Map<ULong, List<Long>> = emptyMap(),
)

private fun leagueScopes(rows: List<RivalRowDto>): List<ScopeOption<RivalRowDto>> =
    rows.map { it.industry }.distinct().sortedBy { Sectors.order.indexOf(it) }.map { ind -> ScopeOption<RivalRowDto>("sector:$ind", Sectors.name(ind), "Sector", Sectors.color(ind)) { it.industry == ind } }

internal val LeagueViews = listOf(
    ViewState("Overview", cols("name", "sector", "revenue", "profit", "margin", "price", "price.Spark", "cap"), sort = "cap"),
    ViewState("Finance", cols("name", "revenue", "revenue.Percent", "profit", "profit.Change", "margin", "cash", "debt", "debt.Change"), sort = "revenue"),
    ViewState("Shares", cols("name", "price", "price.Percent", "price.Spark", "cap", "fair", "float", "held"), sort = "cap"),
    ViewState("Exchange", cols("name", "price", "week", "quarter", "price.Spark", "fair", "float", "cap", "held"), sort = "cap"),
    ViewState("Against me", cols("name", "sector", "overlap", "theirlots", "raids", "cap", "profit"), sort = "theirlots", filters = listOf(Filter(FilterOp.Above, "overlap", number = 0.0))),
)

private fun headToHeadColumns(): List<GridColumn<HeadToHeadDto>> = listOf(
    GridColumn("name", "Good", null, numeric = false, text = { it.name }, bold = true),
    GridColumn("yours", "Your lots", 74.dp, text = { Format.count(it.yourLots) }, sort = { it.yourLots }),
    GridColumn("theirs", "Their lots", 74.dp, text = { Format.count(it.theirLots) }, sort = { it.theirLots }),
    GridColumn("yshare", "You", 70.dp, text = { gridPct(it.yourShareBps) }, sort = { it.yourShareBps }, bar = { it.yourShareBps / 10_000f }, tone = { Palette.gold }),
    GridColumn("tshare", "Them", 70.dp, text = { gridPct(it.theirShareBps) }, sort = { it.theirShareBps }, bar = { it.theirShareBps / 10_000f }, tone = { Palette.negative }),
)
