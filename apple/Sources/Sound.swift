import AVFoundation
import SwiftUI
import UIKit

/// The procedural sound and haptic cues on iPhone, iPad and Mac: preloaded AVAudioPCMBuffers
/// played through one AVAudioEngine, with a very quiet looping ambient bed and system haptics.
/// Every call is safe when audio is unavailable or muted.
@MainActor
final class SoundCenter {
    static let shared = SoundCenter()

    private let engine = AVAudioEngine()
    private var clips: [String: AVAudioPCMBuffer] = [:]
    private var players: [String: AVAudioPlayerNode] = [:]
    private var ambience: AVAudioPlayerNode?
    private var ambienceOn = false
    private var backgrounded = false
    private var prepared = false

    private func flag(_ key: String, _ fallback: Bool) -> Bool {
        UserDefaults.standard.object(forKey: key) as? Bool ?? fallback
    }

    private var master: Bool { flag("soundMaster", true) }
    private var effects: Bool { flag("soundEffects", true) }
    private var ambienceEnabled: Bool { flag("soundAmbience", false) }
    private var muteOnBackground: Bool { flag("muteOnBackground", true) }
    private var effectsOn: Bool { master && effects && !(backgrounded && muteOnBackground) }
    private var ambientWanted: Bool { master && ambienceEnabled && !(backgrounded && muteOnBackground) }

    private func prepare() {
        guard !prepared else { return }
        engine.mainMixerNode.outputVolume = 0.8
        engine.prepare()
        do {
            try engine.start()
            prepared = true
        } catch {
            prepared = false
        }
    }

    private func buffer(_ name: String) -> AVAudioPCMBuffer? {
        if let existing = clips[name] { return existing }
        let url = Bundle.main.url(forResource: name, withExtension: "wav", subdirectory: "sounds")
            ?? Bundle.main.url(forResource: name, withExtension: "wav")
        guard let url, let file = try? AVAudioFile(forReading: url) else { return nil }
        guard let data = AVAudioPCMBuffer(pcmFormat: file.processingFormat, frameCapacity: AVAudioFrameCount(file.length)) else {
            return nil
        }
        do {
            try file.read(into: data)
            clips[name] = data
            return data
        } catch {
            return nil
        }
    }

    func play(_ name: String) {
        guard effectsOn else { return }
        prepare()
        guard prepared, let data = buffer(name) else { return }
        let player: AVAudioPlayerNode
        if let existing = players[name] {
            player = existing
        } else {
            let fresh = AVAudioPlayerNode()
            engine.attach(fresh)
            engine.connect(fresh, to: engine.mainMixerNode, format: data.format)
            players[name] = fresh
            player = fresh
        }
        player.stop()
        player.volume = name == "week_tick" ? 0.35 : 0.6
        player.scheduleBuffer(data)
        player.play()
    }

    func haptic(_ kind: String) {
        guard effectsOn else { return }
        switch kind {
        case "heavy":
            UIImpactFeedbackGenerator(style: .heavy).impactOccurred()
        case "medium":
            UIImpactFeedbackGenerator(style: .medium).impactOccurred()
        default:
            UIImpactFeedbackGenerator(style: .light).impactOccurred()
        }
    }

    func command(_ json: String) {
        let name = CommandJSON.name(of: json)
        let cue: String?
        switch name {
        case "BuildFacility", "ExpandFacility", "RetoolFacility", "ReopenFacility":
            cue = "build"
        case "PlaceShareOrder", "IssueShares", "RepurchaseShares", "PayDividend", "RequestLoan",
             "IssueBond", "StartDiligence", "AcceptPlantBid", "BidForPlant", "ListPlant",
             "BuyToStore", "SellFromStore", "RecoverCompany":
            cue = "cash"
        default:
            cue = nil
        }
        guard let cue else { return }
        play(cue)
        haptic(cue == "build" ? "medium" : "light")
    }

    func refreshAmbience() {
        guard ambientWanted != ambienceOn else { return }
        guard ambientWanted else {
            ambienceOn = false
            ambience?.stop()
            return
        }
        prepare()
        guard prepared, let data = buffer("ambient") else { return }
        let player: AVAudioPlayerNode
        if let existing = ambience {
            player = existing
        } else {
            let fresh = AVAudioPlayerNode()
            engine.attach(fresh)
            engine.connect(fresh, to: engine.mainMixerNode, format: data.format)
            fresh.volume = 0.15
            ambience = fresh
            player = fresh
        }
        player.stop()
        player.scheduleBuffer(data, at: nil, options: [.loops])
        player.play()
        ambienceOn = true
    }

    func setBackgrounded(_ value: Bool) {
        backgrounded = value
        if value && muteOnBackground {
            ambienceOn = false
            ambience?.stop()
        }
        refreshAmbience()
    }
}

/// Settings: the four sound switches, kept in the same defaults keys as the other platforms' settings.
struct SoundSettingsPanel: View {
    @AppStorage("soundMaster") private var master = true
    @AppStorage("soundEffects") private var effects = true
    @AppStorage("soundAmbience") private var ambience = false
    @AppStorage("muteOnBackground") private var mute = true

    var body: some View {
        Panel(padding: 12) {
            VStack(alignment: .leading, spacing: 8) {
                Eyebrow(text: "Sound")
                Toggle("Sound", isOn: $master)
                Text("All sound and haptics. Turn it off to play in silence.")
                    .font(.caption2).foregroundStyle(Theme.secondary)
                Toggle("UI and effects", isOn: $effects)
                Toggle("Ambience", isOn: $ambience)
                Toggle("Mute in the background", isOn: $mute)
                Text("Sounds are synthesized procedurally in the game; no recordings are used.")
                    .font(.caption2).foregroundStyle(Theme.secondary)
            }
        }
        .onChange(of: master) { _, _ in SoundCenter.shared.refreshAmbience() }
        .onChange(of: effects) { _, _ in }
        .onChange(of: ambience) { _, _ in SoundCenter.shared.refreshAmbience() }
        .onChange(of: mute) { _, _ in SoundCenter.shared.refreshAmbience() }
    }
}
