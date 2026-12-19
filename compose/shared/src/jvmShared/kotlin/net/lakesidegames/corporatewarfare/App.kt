package net.lakesidegames.corporatewarfare

import kotlinx.coroutines.launch
import uniffi.cw_ffi.LetterDto
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.windowInsetsPadding

import kotlin.math.roundToInt
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.clickable
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Badge
import androidx.compose.material3.BadgedBox
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.NavigationBarItemDefaults
import androidx.compose.material3.OutlinedButton
import androidx.compose.foundation.focusable
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import uniffi.cw_ffi.EventDto
import uniffi.cw_ffi.ScenarioDto
import uniffi.cw_ffi.scenarios
import uniffi.cw_ffi.ProductLineDto

private enum class Tab(val title: String, val icon: String) {
    Map("Map", "map"),
    Office("Office", "office"),
    Markets("Markets", "markets"),
    Inbox("Inbox", "inbox"),
    Portfolio("Portfolio", "portfolio"),
}

/** Which phone tab a career opens on: the map, except in render tests that picture each tab. */
internal var PhoneStartTab: Int = 0

/** Settings that live outside a career, for any screen that needs them. */
val LocalAppSettings = androidx.compose.runtime.staticCompositionLocalOf<AppSettings?> { null }

/**
 * The whole app: the main menu until a career is open, then the five tabs. [onQuit] is set on
 * desktop, where the menu offers Quit and the settings page offers the window options.
 */
@Composable
fun CorporateWarfareApp(store: GameStore, settings: AppSettings, updater: Updater? = null, onQuit: (() -> Unit)? = null, saveFolder: String? = null) {
    val density = androidx.compose.ui.platform.LocalDensity.current
    var showSettings by remember { mutableStateOf(false) }
    val phoneNav = remember { PhoneNav() }
    // Set up again, or the wizard a 1.8 player chose from What's new.
    var rerunSetup by remember { mutableStateOf(false) }
    // The desktop game menu (Escape): pauses time while open and resumes it at the same speed after.
    var gameMenu by remember { mutableStateOf(false) }
    // Load from the game menu: the save browser over the career.
    var loadInGame by remember { mutableStateOf(false) }
    var resumeSpeed by remember { mutableStateOf(0) }
    val rootFocus = remember { androidx.compose.ui.focus.FocusRequester() }
    fun openGameMenu() {
        resumeSpeed = if (store.running) store.speed else 0
        if (store.running) store.playAt(0)
        gameMenu = true
    }
    fun closeGameMenu(resume: Boolean) {
        gameMenu = false
        if (resume && resumeSpeed > 0) store.playAt(resumeSpeed)
        resumeSpeed = 0
    }
    val analytics = settings.analytics
    androidx.compose.runtime.SideEffect {
        store.preferredCurrency = settings.reportingCurrency
        store.pauseOnWarnings = settings.pauseOnWarnings
        store.briefCollapsed = settings.briefCollapsed
        store.onBriefCollapsed = { settings.chooseBriefCollapsed(it) }
        store.onCurrencyChosen = { settings.chooseReportingCurrency(it) }
        store.onCareerEnded = { settings.recordCareer(it) }
        val installId = settings.installId
        store.snapshotSink = if (analytics) {
            { json -> Telemetry.post(Telemetry.envelope(installId, BuildInfo.VERSION, BuildInfo.CHANNEL, json)) }
        } else {
            null
        }
        Sound.attach(settings)
    }
    androidx.compose.runtime.LaunchedEffect(updater) {
        Tutorial.load(settings)
        if (updater != null && settings.autoUpdate) updater.check()
    }
    androidx.compose.runtime.LaunchedEffect(store.overview?.tick) {
        store.overview?.tick?.let { Tutorial.week(it) }
    }
    androidx.compose.runtime.CompositionLocalProvider(
        LocalAppSettings provides settings,
        androidx.compose.ui.platform.LocalDensity provides androidx.compose.ui.unit.Density(density.density * settings.uiScale, density.fontScale),
    ) {
        CorporateWarfareTheme {
            androidx.compose.runtime.LaunchedEffect(showSettings, store.ready) { runCatching { rootFocus.requestFocus() } }
            Box(
                Modifier.fillMaxSize().background(Palette.ink)
                    .focusRequester(rootFocus).focusable()
                    // Escape on desktop: close the deepest open screen (settings, an overlay); with nothing open in a
                    // career, open or close the game menu. Runs on the way back up, so a focused field or dialog acts first.
                    .onKeyEvent { event ->
                        if (onQuit == null || event.type != KeyEventType.KeyDown || event.key != Key.Escape) return@onKeyEvent false
                        when {
                            gameMenu -> { closeGameMenu(resume = true); true }
                            showSettings -> { showSettings = false; true }
                            loadInGame -> { loadInGame = false; true }
                            Back.press() -> true
                            store.ready -> { openGameMenu(); true }
                            else -> false
                        }
                    },
            ) {
                when {
                    rerunSetup || settings.setupState == SetupState.Fresh ->
                        SetupWizard(settings, updater, saveFolder, firstRun = settings.setupState == SetupState.Fresh && !rerunSetup, onDone = { rerunSetup = false }, onNewCareer = { if (!store.ready) store.openNewGame = true })
                    settings.setupState == SetupState.Upgrade -> {
                        BackAction { settings.finishSetup() }
                        WhatsNewScreen(onRunSetup = { rerunSetup = true }, onContinue = { settings.finishSetup() })
                    }
                    showSettings -> Box(Modifier.fillMaxSize().windowInsetsPadding(WindowInsets.safeDrawing)) {
                        BackAction { showSettings = false }
                        SettingsScreen(store, settings, desktop = onQuit != null, updater = updater, onSetupAgain = { showSettings = false; rerunSetup = true }) { showSettings = false }
                    }
                    loadInGame && store.ready -> LoadGameScreen(store) { loadInGame = false }
                    store.ready -> androidx.compose.foundation.layout.BoxWithConstraints(Modifier.fillMaxSize()) {
                        if (maxWidth >= DesktopBreakpoint) {
                            // Android tablets: with nothing open, back opens the game menu instead of leaving the game.
                            BackAction(enabled = onQuit == null && !gameMenu) { openGameMenu() }
                            Box(Modifier.fillMaxSize().windowInsetsPadding(WindowInsets.safeDrawing)) {
                                if (NewShell.enabled(settings)) TycoonShell(store, onSettings = { showSettings = true }, onMenu = { openGameMenu() })
                                else DesktopShell(store, onSettings = { showSettings = true }, onMenu = { openGameMenu() })
                                if (settings.showBriefEachWeek) BriefWeeklyHost(store)
                            }
                        }
                        else if (NewShell.enabled(settings)) Box(Modifier.fillMaxSize().windowInsetsPadding(WindowInsets.safeDrawing)) {
                            PhoneShell(store, phoneNav, onSettings = { showSettings = true }, onMenu = { openGameMenu() })
                        }
                        else MainScreen(store, onSettings = { showSettings = true })
                        EndOfCareerHost(store, onNewCareer = { store.openNewGame = true; store.exitToMenu() }, onMainMenu = { store.exitToMenu() })
                    }
                    else -> StartScreen(store, updater, onSettings = { showSettings = true }, onQuit = onQuit)
                }
            if (gameMenu && store.ready) GameMenuDialog(
                store,
                onResume = { closeGameMenu(resume = true) },
                onLoad = { closeGameMenu(resume = false); store.saveNow(); loadInGame = true },
                onSettings = { closeGameMenu(resume = false); showSettings = true },
                onMainMenu = { closeGameMenu(resume = false); store.exitToMenu() },
                onQuit = onQuit?.let { quit -> { closeGameMenu(resume = false); store.saveAndThen(quit) } },
            )
            if (store.ready) ActionToast(store)
            store.error?.let { message ->
                AlertDialog(
                    onDismissRequest = { store.error = null },
                    confirmButton = { TextButton(onClick = { store.error = null }) { Text("OK") } },
                    title = { Text("Not done") },
                    text = { Column(Modifier.dialogScroll()) { Text(message) } },
                    containerColor = Palette.panel,
                )
            }
            }
        }
    }
}

/**
 * What an accepted action or a save said, shown for a moment at the bottom of the screen. Rejections are the "Not done"
 * dialog; this is the other half, so no command ever leaves the player guessing whether it took.
 */
@Composable
internal fun ActionToast(store: GameStore) {
    var shown by remember { mutableStateOf<String?>(null) }
    androidx.compose.runtime.LaunchedEffect(store.statusSerial) {
        if (store.status.isEmpty()) return@LaunchedEffect
        shown = store.status
        kotlinx.coroutines.delay(3_000)
        shown = null
    }
    shown?.let { text ->
        Box(Modifier.fillMaxSize().windowInsetsPadding(WindowInsets.safeDrawing).padding(bottom = 72.dp), contentAlignment = Alignment.BottomCenter) {
            Box(Modifier.clip(Pixel.shape).background(Palette.panelRaised).border(1.dp, Palette.gold, Pixel.shape).padding(horizontal = 14.dp, vertical = 8.dp)) {
                Text(text, color = Palette.primaryText, fontSize = 13.sp)
            }
        }
    }
}

/** The pixel logo, scaled to fit with square pixels. */
@Composable
fun LogoArt(modifier: Modifier) {
    val file = PixelLogo.file ?: return
    androidx.compose.foundation.Canvas(modifier.aspectRatio(file.width.toFloat() / file.height)) {
        val cell = minOf(size.width / file.width, size.height / file.height)
        val art = PixelBitmaps.of(file, file.rows) { character -> file.palette[character.toString()]?.let { SectorIcons.color(it) } }
        drawPixelBitmap(art, width = (file.width * cell).roundToInt(), height = (file.height * cell).roundToInt())
    }
}

@Composable
fun GoldButton(text: String, modifier: Modifier = Modifier, enabled: Boolean = true, onClick: () -> Unit) {
    Button(
        onClick = onClick,
        enabled = enabled,
        modifier = modifier,
        shape = Pixel.small,
        colors = ButtonDefaults.buttonColors(containerColor = Palette.gold, contentColor = Palette.ink),
    ) { Text(text.uppercase(), fontFamily = Pixel.font, fontWeight = FontWeight.Bold, fontSize = 13.sp) }
}

@Composable
private fun MainScreen(store: GameStore, onSettings: () -> Unit) {
    var tab by remember { mutableStateOf(Tab.entries[PhoneStartTab.coerceIn(0, Tab.entries.size - 1)]) }
    var menu by remember { mutableStateOf(false) }
    // Full screens opened over the tabs: actions, research, stats.
    var overlay by remember { mutableStateOf<String?>(null) }
    fun open(page: String) {
        Tutorial.visited(page)
        when (page) {
            "map" -> { overlay = null; tab = Tab.Map }
            "office" -> { overlay = null; tab = Tab.Office }
            "markets", "openings" -> { overlay = null; tab = Tab.Markets }
            "inbox" -> { overlay = null; tab = Tab.Inbox }
            "portfolio", "career" -> { overlay = null; tab = Tab.Portfolio }
            else -> overlay = page
        }
    }
    androidx.compose.runtime.LaunchedEffect(Tutorial.requestedPage) {
        val wanted = Tutorial.requestedPage ?: return@LaunchedEffect
        open(wanted)
        Tutorial.requestedPage = null
    }
    // Back closes an overlay first, then returns to the map from any other tab.
    BackAction(enabled = overlay == null && tab != Tab.Map) { tab = Tab.Map }
    overlay?.let { page ->
        BackAction { overlay = null }
        Column(Modifier.fillMaxSize().background(Palette.ink).windowInsetsPadding(WindowInsets.safeDrawing)) {
            Row(Modifier.fillMaxWidth().background(Palette.panel).padding(horizontal = 8.dp, vertical = 4.dp), verticalAlignment = Alignment.CenterVertically) {
                TextButton(onClick = { overlay = null }) { BackLabel("Back", Palette.gold) }
            }
            if (page != "paper") TickerBar(store) { overlay = "paper" }
            Box(Modifier.weight(1f).fillMaxWidth()) {
                when (page) {
                    "actions" -> CommandCenterScreen(store)
                    "research" -> ResearchScreen(store)
                    "paper" -> PaperScreen(store)
                    "hall" -> HallScreen(store)
                    else -> StatsScreen(store) { overlay = null }
                }
            }
        }
        return
    }
    Scaffold(
        containerColor = Palette.ink,
        bottomBar = {
            NavigationBar(containerColor = Palette.panel) {
                Tab.entries.forEach { item ->
                    NavigationBarItem(
                        selected = tab == item,
                        onClick = { open(item.name.lowercase()) },
                        icon = {
                            val due = store.inboxBadge
                            if (item == Tab.Inbox && due > 0) {
                                BadgedBox(badge = { Badge { Text("$due") } }) { PixelIcon(item.icon, size = 24.dp) }
                            } else {
                                PixelIcon(item.icon, size = 24.dp)
                            }
                        },
                        label = { NavLabel(item.title) },
                        colors = NavigationBarItemDefaults.colors(
                            selectedIconColor = Palette.gold,
                            selectedTextColor = Palette.gold,
                            indicatorColor = Palette.panelRaised,
                            unselectedIconColor = Palette.secondary,
                            unselectedTextColor = Palette.secondary,
                        ),
                    )
                }
                NavigationBarItem(
                    selected = false,
                    onClick = { menu = true },
                    icon = { PixelIcon("menu", size = 24.dp) },
                    label = { NavLabel("Menu") },
                    colors = NavigationBarItemDefaults.colors(unselectedIconColor = Palette.secondary, unselectedTextColor = Palette.secondary),
                )
            }
        },
    ) { padding ->
        // Content stops at the navigation bar: the scaffold's padding keeps it clear.
        Column(Modifier.padding(padding)) {
            PauseBanner(store, Modifier.fillMaxWidth().padding(horizontal = 10.dp, vertical = 6.dp))
            // The map has its own time controls; every other tab gets the strip, so time can be
            // paused or slowed from anywhere.
            if (tab != Tab.Map) TimeStrip(store)
            TickerBar(store) { open("paper") }
            TutorialPanel(compact = true, modifier = Modifier.fillMaxWidth(), researchHint = store.research?.let { r -> store.selectedFirmDto?.let { Tutorial.researchHint(it.cashCents, r) } })
            Box(Modifier.weight(1f)) {
            when (tab) {
                Tab.Map -> MapScreen(store)
                Tab.Office -> OfficeScreen(store, ::open)
                Tab.Markets -> MarketsScreen(store)
                Tab.Inbox -> InboxScreen(store, ::open)
                Tab.Portfolio -> PortfolioScreen(store, onSettings)
            }
            }
        }
    }
    DivisionDetailHost(store)
    if (menu) {
        AlertDialog(
            onDismissRequest = { menu = false },
            containerColor = Palette.panel,
            title = { Text("Menu") },
            text = {
                Column(Modifier.dialogScroll(), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    GoldButton("Resume", Modifier.fillMaxWidth()) { menu = false }
                    OutlinedButton(onClick = { store.saveNow(); menu = false }, modifier = Modifier.fillMaxWidth()) { Text("Save now", color = Palette.primaryText) }
                    OutlinedButton(onClick = { menu = false; onSettings() }, modifier = Modifier.fillMaxWidth()) { Text("Settings", color = Palette.primaryText) }
                    OutlinedButton(onClick = { menu = false; store.exitToMenu() }, modifier = Modifier.fillMaxWidth()) { Text("Save and exit to main menu", color = Palette.primaryText) }
                }
            },
            confirmButton = {},
        )
    }
}

@Composable
internal fun TabList(state: androidx.compose.foundation.lazy.LazyListState = androidx.compose.foundation.lazy.rememberLazyListState(), content: LazyListScope.() -> Unit) {
    LazyColumn(
        Modifier.fillMaxSize(),
        state = state,
        contentPadding = PaddingValues(horizontal = 16.dp, vertical = 12.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
        content = content,
    )
}

// MARK: CEO Office

@Composable
internal fun OfficeScreen(store: GameStore, onOpen: (String) -> Unit = {}) {
    val firm = store.selectedFirmDto
    var editing by remember { mutableStateOf<ProductLineDto?>(null) }
    var stats by remember { mutableStateOf(false) }
    if (stats) {
        StatsScreen(store) { stats = false }
        return
    }
    val listState = androidx.compose.foundation.lazy.rememberLazyListState()
    val scope = androidx.compose.runtime.rememberCoroutineScope()
    // Where each section sits in the list below the room: the header and the room come first.
    val sectionAt = remember { mutableMapOf<OfficeSection, Int>() }
    fun route(r: OfficeRoute) {
        when (r) {
            is OfficeRoute.Screen -> onOpen(r.id)
            is OfficeRoute.Section -> scope.launch { sectionAt[r.section]?.let { listState.animateScrollToItem(it) } }
        }
    }
    TabList(listState) {
        item {
            ScreenHeader("CEO Office", store.overview?.weekLabel) {
                if (firm != null) {
                    Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        // Research, Stats and the Hall are the door, the wall chart and the board table in the room below.
                        GoldButton("Actions") { onOpen("actions") }
                    }
                }
            }
        }
        if (firm == null) {
            item { FoundCompanyPanel(store, scroll = false) }
            return@TabList
        }
        item { OfficeRoomHost(store, ::route) }
        sectionAt[OfficeSection.Brief] = 2
        item { BriefPanel(store, firm.currency) }
        sectionAt[OfficeSection.Goal] = 3
        chapterItems(store)
        val inChapter = if (store.boardOffer != null || store.activeMandate != null || store.chapterResult != null) 1 else 0
        sectionAt[OfficeSection.Executives] = 3 + inChapter
        item { ExecutivesPanel(store, firm.currency) }
        sectionAt[OfficeSection.Figures] = 4 + inChapter
        item {
            Row(verticalAlignment = Alignment.CenterVertically) {
                SectorBadge(firm.industry, 40)
                Spacer(Modifier.width(12.dp))
                Column(Modifier.weight(1f)) {
                    Text(firm.name, color = Palette.primaryText, fontWeight = FontWeight.SemiBold, fontSize = 17.sp, maxLines = 1)
                    Text("${Sectors.name(firm.industry)} · HQ ${firm.region} · Credit ${firm.grade}", color = Palette.secondary, fontSize = 12.sp, maxLines = 1)
                }
                Text("${Format.price(firm.markCents, Format.numeraire)}/share", color = Palette.secondary, fontSize = 12.sp)
            }
        }
        item {
            val overview = store.overview
            val quarter = if (overview?.primaryFirm == firm.handle) overview.quarterNetIncomeCents else null
            val weeks = overview?.quarterWeeks?.toInt() ?: 0
            StatGroup(
                Stat("Company cash", Format.compact(firm.cashCents, firm.currency)),
                listOfNotNull(
                    quarter?.let {
                        Stat(if (weeks >= 13) "Profit, quarter" else "Profit, $weeks wk", Format.compact(it, firm.currency), if (it >= 0) Palette.positive else Palette.negative)
                    },
                    Stat("Equity", Format.compact(firm.equityCents, firm.currency)),
                    Stat("Fair value", Format.compact(firm.fairValueCents, Format.numeraire)),
                    Stat("Plants", "${firm.facilities}"),
                    Stat("Your votes", "%.1f%%".format(firm.investorVotesBps / 100.0)),
                ),
            )
        }
        if (store.cfoAdvice.isNotEmpty()) {
            item { CfoPanel(store, firm.currency) }
        }
        item { RivalsCard(store) }
        store.finance?.takeIf { it.firm == firm.handle && it.recentWeeks.isNotEmpty() }?.let { finance ->
            item { ProfitDrivers(finance.recentWeeks) }
        }
        if (store.productLines.isNotEmpty()) {
            item {
                Panel {
                    Eyebrow("Pricing")
                    store.productLines.forEachIndexed { index, line ->
                        if (index > 0) HorizontalDivider(color = Palette.stroke)
                        PricingRow(line) { editing = line }
                    }
                }
            }
        }
        if (store.facilities.isNotEmpty()) item { ProductionTarget(store) }
        if (store.divisions.isNotEmpty()) item { Panel { CompanyShipping(store) } }
        item { FourWeeklyResults(store) }
        if (store.divisions.isNotEmpty()) {
            item { Eyebrow("Divisions") }
            items(store.divisions.size) { index ->
                val division = store.divisions[index]
                Panel {
                    Row(Modifier.clickable { store.showDivision(division) }, verticalAlignment = Alignment.CenterVertically) {
                        SectorBadge(division.industry, 28)
                        Spacer(Modifier.width(10.dp))
                        Column(Modifier.weight(1f)) {
                            Text("${Sectors.name(division.industry)} · ${division.regionName}", color = Palette.primaryText, fontWeight = FontWeight.SemiBold)
                            Text("${division.strategyName}${if (division.retooling) " (retooling)" else ""} · ${division.blocks} plants", color = Palette.secondary, fontSize = 12.sp)
                        }
                        Text("${division.shareBps / 100}% share", color = Palette.gold, fontSize = 13.sp)
                        Text("Details", color = Palette.secondary, fontSize = 12.sp, modifier = Modifier.padding(start = 8.dp))
                    }
                    DivisionStock(store, division)
                    DivisionShipping(store, division)
                }
            }
        }
    }
    editing?.let { line -> PostureDialog(store, line) { editing = null } }
}

/** How hard every plant runs, 0 to 100 percent of capacity. */
@Composable
internal fun ProductionTarget(store: GameStore) {
    val capacity = store.facilities.sumOf { it.capacityLots }
    var target by remember(store.selectedFirm) { mutableStateOf((store.facilities.firstOrNull()?.targetBps ?: 8_500) / 100.0) }
    Panel {
        Eyebrow("Production target")
        ValueSlider(
            target, { target = it }, 0.0..100.0, 1.0,
            label = { "%.0f%% of capacity".format(it) },
            detail = { "About ${Format.count((capacity * it / 100).toLong())} of ${Format.count(capacity)} lots a week. Lower targets save inputs and wages when stock piles up." },
            onCommit = { store.setTarget((it * 100).toInt()) },
        )
    }
}

/** The CFO: up to three reasons profit is down, each with one button. Shown only when the company is losing money. */
@Composable
internal fun CfoPanel(store: GameStore, currency: String) {
    Panel {
        Row(verticalAlignment = Alignment.CenterVertically) {
            PixelIcon("warning", size = 14.dp, tint = Palette.warning)
            Spacer(Modifier.width(8.dp))
            Eyebrow("Your CFO: why profit is down")
        }
        store.cfoAdvice.forEach { item ->
            Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text(item.headline, color = Palette.primaryText, fontWeight = FontWeight.SemiBold, modifier = Modifier.weight(1f))
                    Explain("What this costs you every week, worked out by your CFO. ${item.detail}") {
                        Text("-${Format.compact(item.weeklyCents, currency)} a week", color = Palette.negative, fontSize = 12.sp)
                    }
                }
                Text(item.detail, color = Palette.secondary, fontSize = 12.sp)
                OutlinedButton(onClick = { store.applyAdvice(item) }) { Text(item.actionLabel, color = Palette.primaryText) }
            }
        }
    }
}

@Composable
internal fun ProfitDrivers(weeks: List<uniffi.cw_ffi.WeekDto>) {
    val revenue = weeks.sumOf { it.revenueCents }
    val net = weeks.sumOf { it.netIncomeCents }
    val costs = listOf(
        "Inputs and goods" to weeks.sumOf { it.costOfGoodsCents },
        "Wages" to weeks.sumOf { it.wagesCents },
        "Overheads" to weeks.sumOf { it.operatingExpenseCents },
        "Depreciation" to weeks.sumOf { it.depreciationCents },
        "Interest" to weeks.sumOf { it.netInterestCents },
        "Tax" to weeks.sumOf { it.taxCents },
    ).filter { it.second != 0L }
    val scale = maxOf(revenue, costs.maxOfOrNull { it.second } ?: 0L, 1L).toDouble()
    Panel {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Eyebrow(if (weeks.size >= 13) "Last quarter" else "Last ${weeks.size} weeks")
            Spacer(Modifier.weight(1f))
            Text(Format.signed(net), color = if (net >= 0) Palette.positive else Palette.negative, fontWeight = FontWeight.SemiBold)
            Text(" profit", color = Palette.secondary, fontSize = 12.sp)
        }
        BarRow("Revenue", revenue, scale, Palette.positive)
        costs.forEach { (name, cents) -> BarRow(name, cents, scale, Palette.negative.copy(alpha = 0.75f)) }
        val biggest = costs.maxByOrNull { it.second }
        val text = when {
            revenue <= 0 -> "No sales closed yet this quarter: every cost is a loss until the first sale settles."
            biggest == null -> "No costs booked."
            net < 0 -> "${biggest.first} alone take ${biggest.second * 100 / revenue}% of revenue. Sell more of what you make, raise prices if stock is selling out, or cut what is idle."
            else -> "${net * 100 / revenue}% net margin. The biggest cost is ${biggest.first.lowercase()} at ${biggest.second * 100 / revenue}% of revenue."
        }
        Text(text, color = Palette.secondary, fontSize = 12.sp)
    }
}

internal fun postureLabel(line: ProductLineDto): String = when (line.mode) {
    "market" -> if (line.postureBps == 0) "At market" else "%+d%% vs market".format(line.postureBps / 100)
    "cost_plus" -> "Cost +${line.postureBps / 100}%"
    "fixed" -> "Fixed price"
    else -> "Auto"
}

@Composable
internal fun PricingRow(line: ProductLineDto, onClick: () -> Unit) {
    val perLot = line.priceCents - line.unitCostCents
    Row(Modifier.fillMaxWidth().clickable(onClick = onClick).padding(vertical = 6.dp), verticalAlignment = Alignment.CenterVertically) {
        Column(Modifier.weight(1f)) {
            Text(line.name, color = Palette.primaryText, fontWeight = FontWeight.Medium, maxLines = 1)
            Text("${Format.money(line.priceCents)} · ${postureLabel(line)}", color = Palette.secondary, fontSize = 12.sp)
        }
        if (line.unitCostCents > 0) {
            Text(Format.signed(perLot), color = if (perLot >= 0) Palette.positive else Palette.negative, fontWeight = FontWeight.SemiBold)
            Spacer(Modifier.width(8.dp))
        }
        if (line.madeLastWeekLots > 0) {
            val sold = (line.soldLastWeekLots * 100 / line.madeLastWeekLots).coerceAtMost(999)
            SignalPill("$sold%", if (sold >= 95) Palette.positive else if (sold >= 70) Palette.gold else Palette.negative)
        }
    }
}

/** Automatic pricing, a step against the market, or a markup over the company's own cost. */
@Composable
internal fun PostureDialog(store: GameStore, line: ProductLineDto, presetBps: Int? = null, onDismiss: () -> Unit) {
    AlertDialog(
        onDismissRequest = onDismiss,
        containerColor = Palette.panel,
        title = { Text(line.name) },
        text = {
            Column(Modifier.dialogScroll(), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Text(
                    "Your price ${Format.money(line.priceCents)} · market ${Format.money(line.marketCents)} · your cost " +
                        (if (line.unitCostCents > 0) Format.money(line.unitCostCents) else "n/a"),
                    color = Palette.secondary,
                    fontSize = 13.sp,
                )
                Text("Buyers take the cheapest offer first. Undercut to sell out; price above the market for margin and risk unsold stock.", color = Palette.secondary, fontSize = 12.sp)
                presetBps?.let { bps ->
                    GoldButton("Apply the suggested price: %+.0f%% against the market".format(bps / 100.0)) {
                        store.setPosture(line.product, 1, bps)
                        onDismiss()
                    }
                }
                OutlinedButton(onClick = { store.setPosture(line.product, 0, 0); onDismiss() }) {
                    Text(if (line.mode == "auto") "Automatic (on)" else "Automatic", color = Palette.primaryText)
                }
                var market by remember { mutableStateOf(if (line.mode == "market") line.postureBps / 100.0 else 0.0) }
                var cost by remember { mutableStateOf(if (line.mode == "cost_plus") line.postureBps / 100.0 else 20.0) }
                fun margin(price: Long) = if (line.unitCostCents > 0) " · ${Format.signed(price - line.unitCostCents)} a lot over cost" else ""
                Eyebrow("Against the market" + if (line.mode == "market") " · active" else "")
                ValueSlider(
                    market, { market = it }, -50.0..50.0, 1.0,
                    label = { if (it == 0.0) "At market" else "%+.0f%%".format(it) },
                    origin = 0.0,
                    detail = { val p = (line.marketCents * (1 + it / 100)).toLong(); "${Format.money(p)} a lot" + margin(p) },
                    tint = if (market <= 0) Palette.positive else Palette.warning,
                    onCommit = { store.setPosture(line.product, 1, (it * 100).toInt()) },
                )
                Eyebrow("Over your cost" + if (line.mode == "cost_plus") " · active" else "")
                if (line.unitCostCents > 0) {
                    ValueSlider(
                        cost, { cost = it }, 0.0..100.0, 1.0,
                        label = { "+%.0f%%".format(it) },
                        detail = { val p = (line.unitCostCents * (1 + it / 100)).toLong(); "${Format.money(p)} a lot · ${Format.money(p - line.unitCostCents)} margin" },
                        onCommit = { store.setPosture(line.product, 2, (it * 100).toInt()) },
                    )
                } else {
                    Text("Available once the good has a production cost.", color = Palette.secondary, fontSize = 12.sp)
                }
            }
        },
        confirmButton = { TextButton(onClick = onDismiss) { Text("Done") } },
    )
}

@Composable
private fun ChipRow(steps: List<Int>, prefix: String = "", onPick: (Int) -> Unit) {
    Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        steps.forEach { bps ->
            val label = when {
                prefix.isNotEmpty() -> "$prefix${bps / 100}%"
                bps == 0 -> "Mkt"
                else -> "%+d".format(bps / 100)
            }
            Text(
                label,
                color = Palette.primaryText,
                fontSize = 12.sp,
                modifier = Modifier.background(Palette.panelRaised).clickable { onPick(bps) }.padding(horizontal = 8.dp, vertical = 6.dp),
            )
        }
    }
}

/**
 * Why the clock is stopped and the one button that resumes it: Answer opens the exact card, and
 * every other pause has Continue. Shown wherever the time controls are, never only in the Inbox.
 */
@Composable
fun PauseBanner(store: GameStore, modifier: Modifier = Modifier, compact: Boolean = false) {
    val info = store.overview?.pauseInfo ?: return
    var card by remember { mutableStateOf<ULong?>(null) }
    val event = info.eventId?.let { id -> store.events.firstOrNull { it.id == id } }
    val answerable = info.action == "answer" && event != null
    val tint = if (info.kind == "decision") Palette.warning else Palette.gold
    Column(
        modifier.clip(Pixel.shape).background(tint.copy(alpha = 0.10f))
            .border(1.dp, tint.copy(alpha = 0.25f), Pixel.shape).padding(horizontal = 12.dp, vertical = 9.dp),
        verticalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            PixelIcon("pause", size = 14.dp, tint = tint)
            Spacer(Modifier.width(8.dp))
            Text(info.title, color = Palette.primaryText, fontWeight = FontWeight.SemiBold, modifier = Modifier.weight(1f))
            if (answerable) {
                GoldButton(info.actionLabel, enabled = !store.busy) { card = event?.id }
            } else {
                OutlinedButton(onClick = { store.dismissPause() }, enabled = !store.busy) { Text("Continue", color = Palette.primaryText) }
            }
        }
        if (!compact) Text(info.detail, color = Palette.secondary, fontSize = 12.sp)
    }
    val open = card?.let { id -> store.events.firstOrNull { it.id == id } }
    if (open != null) {
        AlertDialog(
            onDismissRequest = { card = null },
            containerColor = Palette.panel,
            title = { Text(open.title, color = Palette.primaryText) },
            text = { Column(Modifier.dialogScroll()) { DecisionCard(store, open) } },
            confirmButton = {},
            dismissButton = { TextButton(onClick = { card = null }) { Text("Later") } },
        )
    }
}

// MARK: Inbox

/**
 * The Inbox is correspondence: a stack of letters, decisions pinned on top, one open at a time.
 * Rival moves stay below as a compact feed: most of them (a plant, a wind-down) involve no one
 * writing to you, so a letter for each would be invented.
 */
@Composable
private fun InboxScreen(store: GameStore, onOpen: (String) -> Unit = {}) {
    var openId by remember { mutableStateOf<String?>(null) }
    var picked by remember { mutableStateOf<LetterDto?>(null) }
    // A letter stays open after it leaves the Inbox window (the archive); a answered card is gone.
    val letter = store.letters.firstOrNull { it.id == openId } ?: picked?.takeIf { it.id == openId && it.event == null }
    TabList {
        item {
            ScreenHeader("Inbox", listOfNotNull(store.selectedFirmDto?.name, store.overview?.weekLabel).joinToString(" · ")) {
                OutlinedButton(onClick = { onOpen("paper") }) { Text("The paper", color = Palette.primaryText, fontSize = 12.sp) }
            }
        }
        if (letter != null) {
            item { TextButton(onClick = { openId = null; picked = null }) { Text("Back to letters", color = Palette.gold) } }
            item { LetterPaper(store, store.letters.firstOrNull { it.id == letter.id } ?: letter) }
            return@TabList
        }
        val due = store.events.count { it.mandatory }
        if (due > 0) item { Callout("$due decision${if (due == 1) "" else "s"} needed before time can advance.", Palette.warning) }
        item { LetterStack(store, openId) { openId = it.id; picked = it } }
        if (store.rivalFeed.isNotEmpty()) {
            item {
                Panel {
                    Eyebrow("Rival moves")
                    store.rivalFeed.take(8).forEach { RivalMoveRow(it) }
                }
            }
        }
        item { RivalMovesPanel(store) }
    }
}

@Composable
internal fun DecisionCard(store: GameStore, event: EventDto) {
    Panel {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(event.title, color = Palette.primaryText, fontWeight = FontWeight.SemiBold, modifier = Modifier.weight(1f))
            if (event.mandatory) SignalPill("Due week ${event.deadline}", Palette.warning)
        }
        Text(event.subject, color = Palette.secondary, fontSize = 12.sp)
        event.choices.forEach { choice ->
            OutlinedButton(onClick = { store.respond(event.id, choice.id) }, enabled = !store.busy, modifier = Modifier.fillMaxWidth()) {
                Text(choice.label, color = Palette.primaryText)
            }
        }
    }
}

// MARK: Portfolio

@Composable
private fun PortfolioScreen(store: GameStore, onSettings: () -> Unit) {
    val overview = store.overview ?: return
    TabList {
        item {
            ScreenHeader("Portfolio", overview.weekLabel) {
                TextButton(onClick = onSettings) {
                    PixelIcon("settings", size = 16.dp, tint = Palette.secondary)
                    Spacer(Modifier.width(6.dp))
                    Text("Settings", color = Palette.secondary)
                }
            }
        }
        item {
            val weeks = overview.quarterWeeks.toInt()
            StatGroup(
                Stat("Net worth", Format.compact(overview.investorNetWorthCents), note = "holdings at fair value plus cash"),
                listOf(
                    Stat("Your cash", Format.compact(overview.investorCashCents)),
                    Stat("Company cash", Format.compact(overview.firmCashCents, overview.primaryCurrency)),
                    Stat(
                        if (weeks >= 13) "Profit, quarter" else "Profit, $weeks wk",
                        Format.compact(overview.quarterNetIncomeCents, overview.primaryCurrency),
                        if (overview.quarterNetIncomeCents >= 0) Palette.positive else Palette.negative,
                    ),
                ),
            )
        }
        item {
            val outlook = overview.forecastFourWeekCents - overview.firmCashCents
            Panel {
                Text("Company cash in four weeks: ${Format.compact(overview.forecastFourWeekCents, overview.primaryCurrency)}", color = Palette.primaryText, fontWeight = FontWeight.Medium)
                Text("${Format.signed(outlook)} after payroll and loan principal due", color = if (outlook >= 0) Palette.secondary else Palette.negative, fontSize = 12.sp)
            }
        }
        if (overview.nextActionReason.isNotEmpty()) item { Callout(overview.nextActionReason) }
        overview.alerts.forEach { alert -> item { Callout(alert, Palette.warning) } }
        item { RunControls(store) }
        item {
            Panel {
                Eyebrow("Your companies")
                store.firms.filter { it.controlled }.forEach { firm ->
                    Row(Modifier.fillMaxWidth().clickable { store.selectFirm(firm.handle) }.padding(vertical = 8.dp), verticalAlignment = Alignment.CenterVertically) {
                        Column(Modifier.weight(1f)) {
                            Text(firm.name + if (firm.handle == store.selectedFirm) "  ✓" else "", color = Palette.primaryText, fontWeight = FontWeight.Medium)
                            Text("${Sectors.name(firm.industry)} · ${firm.region}", color = Palette.secondary, fontSize = 12.sp)
                        }
                        Text(Format.compact(firm.cashCents, firm.currency), color = Palette.primaryText)
                    }
                }
            }
        }
        item { ShareholdingsPanel(store) }
    }
}

@Composable
fun RunControls(store: GameStore) {
    Column {
        Row(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.CenterVertically) {
            GoldButton("Next week", Modifier.weight(1f), enabled = !store.busy && !store.running) { store.advance() }
            SpeedControl(store)
        }
        Text("One tick is one week. 1x plays a week a second, 2x two, 4x four; play stops for any decision.", color = Palette.secondary, fontSize = 11.sp)
    }
}

/** The week and the speed buttons along the top of a phone tab. */
@Composable
fun TimeStrip(store: GameStore) {
    Row(
        Modifier.fillMaxWidth().background(Palette.panel).padding(horizontal = 12.dp, vertical = 6.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(store.overview?.weekLabel.orEmpty().uppercase(), color = Palette.secondary, fontSize = 11.sp, fontFamily = Pixel.font, modifier = Modifier.weight(1f))
        SpeedControl(store)
    }
}

/** Pause, 1x, 2x, 4x. */
@Composable
fun SpeedControl(store: GameStore) {
    Row(
        Modifier.clip(Pixel.shape).background(Palette.panelRaised).padding(2.dp),
        horizontalArrangement = Arrangement.spacedBy(2.dp),
    ) {
        listOf(0 to "pause", 1 to "speed1", 2 to "speed2", 4 to "speed3").forEach { (value, label) ->
            val selected = if (value == 0) !store.running else store.running && store.speed == value
            PixelIcon(
                label,
                size = 16.dp,
                tint = if (selected) Palette.ink else Palette.primaryText,
                modifier = Modifier.clip(Pixel.shape)
                    .background(if (selected) Palette.gold else androidx.compose.ui.graphics.Color.Transparent)
                    .clickable { store.playAt(value) }
                    .padding(horizontal = 10.dp, vertical = 7.dp),
            )
        }
    }
}


/**
 * A bottom bar label. Six tabs share the width, so a label that grows with the system font past
 * 115 percent would wrap mid-word ("Portfoli o") at 130. It grows up to that and holds there, on one line.
 */
@Composable
private fun NavLabel(text: String) {
    Text(text, fontSize = chromeSp(11f), maxLines = 1, softWrap = false)
}


/**
 * The game menu Escape opens (2.0): time is paused while it shows. The career's save name, game date and when it
 * was last saved head it; then Resume, Save, Save as, Load, Settings, Main menu and Quit, one under the other.
 */
@Composable
internal fun GameMenuDialog(
    store: GameStore? = null,
    onResume: () -> Unit,
    onLoad: () -> Unit = {},
    onSettings: () -> Unit,
    onMainMenu: () -> Unit,
    onQuit: (() -> Unit)?,
    onSave: () -> Unit = { store?.saveNow() },
) {
    var naming by remember { mutableStateOf<String?>(null) }
    var savedNow by remember { mutableStateOf(false) }
    androidx.compose.ui.window.Dialog(onDismissRequest = onResume) {
        Column(
            Modifier.widthIn(min = 320.dp, max = 420.dp).padding(end = 6.dp, bottom = 6.dp).pixelFrame(Palette.panel, Palette.gold, shadow = 6.dp)
                .padding(20.dp).dialogScroll(),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Text("PAUSED", color = Palette.primaryText, fontSize = 20.sp, fontFamily = Pixel.font, fontWeight = FontWeight.Bold)
            val o = store?.overview
            if (store != null && o != null) {
                Text(store.saveName.ifEmpty { o.primaryName }, color = Palette.gold, fontSize = 14.sp, fontWeight = FontWeight.SemiBold)
                val ago = store.lastSavedAt.takeIf { it > 0 }?.let { savedAgo(System.currentTimeMillis() - it) } ?: "not saved yet this session"
                Text("${o.weekLabel}  |  saved $ago  |  ${Saves.playTime(store.playSeconds)} played", color = Palette.secondary, fontSize = 12.sp)
            }
            Spacer(Modifier.height(4.dp))
            GameMenuButton("Resume", primary = true, detail = "Esc", onClick = onResume)
            GameMenuButton("Save", detail = if (savedNow) "Saved" else null) { onSave(); savedNow = true }
            if (naming == null) GameMenuButton("Save as") { naming = store?.saveName?.ifEmpty { store.overview?.primaryName.orEmpty() }.orEmpty() }
            else Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                androidx.compose.material3.OutlinedTextField(naming.orEmpty(), { naming = it.take(60) }, singleLine = true, label = { Text("Save name") }, modifier = Modifier.weight(1f).textEntry())
                GoldButton("Save") { store?.saveAs(naming.orEmpty()); naming = null; savedNow = true }
            }
            GameMenuButton("Load", detail = "saves first", onClick = onLoad)
            GameMenuButton("Settings", onClick = onSettings)
            GameMenuButton("Main menu", detail = "saves first", onClick = onMainMenu)
            if (onQuit != null) GameMenuButton("Quit to desktop", detail = "saves first", onClick = onQuit)
        }
    }
}

internal fun savedAgo(ms: Long): String = when {
    ms < 60_000 -> "just now"
    ms < 3_600_000 -> "${ms / 60_000} min ago"
    else -> "${ms / 3_600_000} h ago"
}

@Composable
private fun GameMenuButton(title: String, primary: Boolean = false, detail: String? = null, onClick: () -> Unit) {
    Row(
        Modifier.fillMaxWidth().padding(end = 3.dp, bottom = 3.dp)
            .pixelFrame(if (primary) Palette.gold else Palette.panelRaised, if (primary) Color(0xFF8A6420) else Palette.stroke)
            .clip(Pixel.shape).clickable(onClick = onClick).padding(horizontal = 14.dp, vertical = 11.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(title.uppercase(), color = if (primary) Palette.ink else Palette.primaryText, fontSize = 14.sp, fontFamily = Pixel.font, fontWeight = FontWeight.Bold, modifier = Modifier.weight(1f))
        if (detail != null) Text(detail, color = if (primary) Palette.ink else Palette.secondary, fontSize = 12.sp)
    }
}
