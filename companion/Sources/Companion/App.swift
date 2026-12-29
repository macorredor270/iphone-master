import SwiftUI

@main
struct CompanionApp: App {
    @State private var server = Server()
    @Environment(\.scenePhase) private var phase

    var body: some Scene {
        WindowGroup {
            VStack(spacing: 12) {
                Image(systemName: "sparkles").font(.largeTitle)
                Text("iPhone Master").font(.title2.bold())
                Text(server.status).foregroundStyle(.secondary)
                Text("Deja esta app abierta mientras hablas con el modelo desde el ordenador.")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            }
            .multilineTextAlignment(.center)
            .padding(32)
        }
        .onChange(of: phase, initial: true) { _, phase in
            // iOS closes the port of an app in the background.
            if phase == .active { server.start() } else if phase == .background { server.stop() }
            UIApplication.shared.isIdleTimerDisabled = phase == .active
        }
    }
}
