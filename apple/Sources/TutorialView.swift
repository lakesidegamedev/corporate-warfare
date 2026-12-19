import Observation
import SwiftUI

/// Every screen the app can open, shared by the phone tabs, the desktop sidebar and the tutorial's
/// Show me button.
enum GamePage: String, CaseIterable, Identifiable {
    case map, office, research, stats, markets, actions, inbox, portfolio, paper, career, raids, openings

    var id: String { rawValue }

    var title: String {
        switch self {
        case .map: return "Map"
        case .office: return "CEO Office"
        case .research: return "Research"
        case .stats: return "Stats"
        case .markets: return "Markets"
        case .actions: return "Actions"
        case .inbox: return "Inbox"
        case .portfolio: return "Portfolio"
        case .paper: return "Paper"
        case .career: return "Career"
        case .raids: return "Raids"
        case .openings: return "Openings"
        }
    }

    var icon: String {
        switch self {
        case .map: return "map"
        case .office: return "office"
        case .research: return "research"
        case .stats: return "stats"
        case .markets: return "markets"
        case .actions: return "command"
        case .inbox: return "inbox"
        case .portfolio: return "portfolio"
        case .paper: return "doc"
        case .career: return "star"
        case .raids: return "target"
        case .openings: return "markets"
        }
    }

    var group: String {
        switch self {
        case .map: return "Play"
        case .office, .research, .stats, .openings: return "Company"
        case .markets, .actions, .inbox, .paper, .raids: return "World"
        case .portfolio, .career: return "You"
        }
    }
}

/// One tutorial step: what to do, why it matters, where it happens and how it is recognised.
struct TutorialStep: Identifiable {
    let id: String
    let title: String
    let what: String
    let why: String
    /// The screen Show me opens.
    let page: GamePage
    /// Done when the player opens this page, sends one of these commands, or plays a week.
    var visit: GamePage?
    var commands: Set<String> = []
    var playWeek = false
}

/// The guided tutorial: eight steps that tick off when the player actually does them. Screens
/// report visits, the store reports every accepted command and every settled week.
@MainActor
@Observable
final class TutorialModel {
    static let steps: [TutorialStep] = [
        TutorialStep(
            id: "company", title: "Read your company",
            what: "Read the CEO Office: your cash, your weekly profit and your #1 bottleneck.",
            why: "Cash is what you have in the bank; profit is what the week earned. The next-move guidance names your #1 bottleneck and what to do about it.",
            page: .office, visit: .office
        ),
        TutorialStep(
            id: "week", title: "Run your first weeks",
            what: "Press Next week and watch cash change with profit.",
            why: "Everything happens a week at a time: plants produce, buyers buy, wages and loans get paid. If cash and profit move differently, that is stock, plants or bills tying money up.",
            page: .office, playWeek: true
        ),
        TutorialStep(
            id: "margin", title: "Fix one margin lever",
            what: "Open a product and change its price, or pause a losing expense.",
            why: "A small price or expense change is the quickest way to steady a company. The preview shows the before and after before you confirm.",
            page: .office, commands: ["SetPricePosture", "SetPrice", "SetResearchBudget", "SetMarketingBudget", "SetTrainingBudget", "SetAutoProduction"]
        ),
        TutorialStep(
            id: "goal", title: "Pick your goal",
            what: "Open Career to see your ambition and your first medal target.",
            why: "Your ambition sets what you are playing for and the medal you need to reach. A game started without one is a sandbox with no ending.",
            page: .career, visit: .career
        ),
        TutorialStep(
            id: "expand", title: "Expand into demand",
            what: "Open Openings, pick the build that pays back soonest and review its quote.",
            why: "Openings lists where demand outruns what is built, with the weeks a plant there would take to pay back. Rivals read the same list, so the best ones go fast. A new plant takes a few weeks to open and its price is fixed when you order it.",
            page: .openings, commands: ["BuildFacility", "ExpandFacility"]
        ),
        TutorialStep(
            id: "rival", title: "Spot a rival and defend",
            what: "Open Raids to inspect a warning and see how defence works.",
            why: "A raid is decided four weeks after it is announced, against the marketing you have on that day. Raising your weekly marketing in the meantime cuts the raider's chance; the alert says what it costs and what it buys.",
            page: .raids, visit: .raids
        ),
    ]

    private enum Keys {
        static let done = "cw.tutorial.done"
        static let hidden = "cw.tutorial.hidden"
    }

    private(set) var done: Set<String>
    var hidden: Bool
    /// Set by Show me; the shell opens the page and clears it.
    var requestedPage: GamePage?
    private var startTick: UInt32?

    init() {
        let defaults = UserDefaults.standard
        let saved = Set(defaults.stringArray(forKey: Keys.done) ?? [])
        var migrated = saved.filter { id in Self.steps.contains { $0.id == id } }
        let oldIds: [String: [String]] = [
            "company": ["office", "actions", "stats"],
            "week": ["week", "economy"],
            "margin": ["price", "research"],
            "goal": ["goal"],
            "expand": ["build"],
            "rival": ["raids"],
        ]
        for (id, olds) in oldIds where !migrated.contains(id) && olds.contains(where: { saved.contains($0) }) {
            migrated.insert(id)
        }
        done = migrated
        hidden = defaults.bool(forKey: Keys.hidden)
    }

    var current: TutorialStep? { Self.steps.first { !done.contains($0.id) } }
    var finished: Bool { current == nil }

    private func persist() {
        let defaults = UserDefaults.standard
        defaults.set(Array(done), forKey: Keys.done)
        defaults.set(hidden, forKey: Keys.hidden)
    }

    private func complete(_ step: TutorialStep) {
        guard !done.contains(step.id) else { return }
        done.insert(step.id)
        persist()
    }

    func visited(_ page: GamePage) {
        for step in Self.steps where step.visit == page { complete(step) }
    }

    func sent(_ command: String) {
        for step in Self.steps where step.commands.contains(command) { complete(step) }
    }

    func week(_ tick: UInt32) {
        guard let start = startTick else {
            startTick = tick
            return
        }
        if tick > start {
            for step in Self.steps where step.playWeek { complete(step) }
        }
    }

    /// A new career counts its weeks from its own first tick.
    func beginCareer() {
        startTick = nil
    }

    func setHidden(_ value: Bool) {
        hidden = value
        persist()
    }

    func hide() {
        hidden = true
        persist()
    }

    func restart() {
        done = []
        hidden = false
        startTick = nil
        persist()
    }
}

/// The current step: docked in a corner on iPad and Mac, a slim bar on iPhone.
struct TutorialPanel: View {
    @Environment(AppStore.self) private var store
    var compact: Bool

    /// A weekly research budget sized to the company: about 1 in 2,000 of its cash, in steps of
    /// 500, never under 500. Shown with its cost, the weeks to the next level and what that buys.
    private var researchHint: String? {
        guard let research = store.research, let firm = store.selectedFirmDto else { return nil }
        if research.level >= research.maxLevel { return "Your company is at the top technology level." }
        let budget = max(50_000, (firm.cashCents / 2_000 + 25_000) / 50_000 * 50_000)
        let remaining = max(research.nextThresholdCents - research.progressCents, 0)
        let weeks = (remaining + budget - 1) / budget
        return "Try \(Format.money(budget)) a week (about \(weeks) weeks to level \(research.level + 1)). "
            + "That level takes inputs and labour per unit from \(research.intensityBps / 100)% to \(research.nextIntensityBps / 100)% of baseline "
            + "and quality from \(research.qualityBps / 100) to \(research.nextQualityBps / 100)."
    }

    var body: some View {
        let tutorial = store.tutorial
        if let step = tutorial.current, !tutorial.hidden {
            let number = (TutorialModel.steps.firstIndex { $0.id == step.id } ?? 0) + 1
            VStack(alignment: .leading, spacing: 6) {
                HStack(spacing: 8) {
                    Text("\(number)")
                        .font(.caption.weight(.bold))
                        .foregroundStyle(Theme.ink)
                        .frame(width: 22, height: 22)
                        .background(Theme.gold, in: Pixel.small)
                    Text(step.title)
                        .font(.subheadline.weight(.bold))
                        .foregroundStyle(Theme.primaryText)
                    Spacer(minLength: 4)
                    Text("\(number) of \(TutorialModel.steps.count)")
                        .font(.caption2)
                        .foregroundStyle(Theme.secondary)
                }
                Text(step.what)
                    .font(.footnote)
                    .foregroundStyle(Theme.primaryText)
                    .fixedSize(horizontal: false, vertical: true)
                if !compact {
                    Text(step.why)
                        .font(.caption)
                        .foregroundStyle(Theme.secondary)
                        .fixedSize(horizontal: false, vertical: true)
                    if step.id == "margin", let hint = researchHint {
                        Text(hint)
                            .font(.caption)
                            .foregroundStyle(Theme.gold)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                }
                HStack(spacing: 6) {
                    ForEach(TutorialModel.steps) { item in
                        Pixel.small
                            .fill(tutorial.done.contains(item.id) ? Theme.positive : (item.id == step.id ? Theme.gold : Theme.stroke))
                            .frame(width: 7, height: 7)
                    }
                    Spacer()
                    Button("HIDE") { tutorial.hide() }
                        .font(Pixel.font(11))
                        .foregroundStyle(Theme.secondary)
                        .buttonStyle(.plain)
                    Button {
                        tutorial.requestedPage = step.page
                    } label: {
                        Text("SHOW ME")
                            .font(Pixel.font(12, bold: true))
                            .foregroundStyle(Theme.ink)
                            .padding(.horizontal, 12)
                            .padding(.vertical, 6)
                            .background(Theme.gold, in: Pixel.shape)
                    }
                    .buttonStyle(.plain)
                }
            }
            .padding(.horizontal, 14)
            .padding(.vertical, compact ? 8 : 12)
            .background(Theme.panelRaised, in: PixelShape(cut: compact ? 0 : Pixel.cut))
            .overlay(
                PixelShape(cut: compact ? 0 : Pixel.cut)
                    .stroke(Theme.gold.opacity(0.6), lineWidth: 1)
            )
            .accessibilityElement(children: .contain)
            .accessibilityLabel("Tutorial step \(number): \(step.title)")
        }
    }
}
