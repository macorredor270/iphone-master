import Foundation
import FoundationModels
import Network
import Observation

/// Receives `{"prompt": …}`, `{"reset": true}` and `{"cancel": true}`, one JSON object per line, and
/// answers with `{"status"}`, `{"text"}` (the whole answer so far), `{"done"}` and `{"error"}`.
@MainActor @Observable
final class Server {
    private(set) var status = "Esperando al ordenador"

    private var listener: NWListener?
    private var client: NWConnection?
    private var received = Data()
    private var session = LanguageModelSession()
    private var answer: Task<Void, Never>?

    private static let port: NWEndpoint.Port = 47113
    private static let longestLine = 1 << 20

    func start() {
        guard listener == nil else { return }
        // Loopback only: the USB cable reaches it, the Wi-Fi network does not.
        let parameters = NWParameters.tcp
        parameters.requiredLocalEndpoint = .hostPort(host: "127.0.0.1", port: Self.port)
        parameters.allowLocalEndpointReuse = true
        do {
            let listener = try NWListener(using: parameters)
            listener.newConnectionHandler = { [weak self] connection in
                Task { @MainActor in self?.accept(connection) }
            }
            listener.start(queue: .main)
            self.listener = listener
        } catch {
            status = error.localizedDescription
        }
    }

    func stop() {
        answer?.cancel()
        client?.cancel()
        listener?.cancel()
        (client, listener) = (nil, nil)
        status = "Esperando al ordenador"
    }

    private func accept(_ connection: NWConnection) {
        client?.cancel()
        client = connection
        received.removeAll()
        connection.start(queue: .main)
        status = "Conectado al ordenador"
        send(["status": availability])
        read(connection)
    }

    private var availability: String {
        switch SystemLanguageModel.default.availability {
        case .available: "available"
        case .unavailable(.appleIntelligenceNotEnabled): "Activa Apple Intelligence en Ajustes"
        case .unavailable(.deviceNotEligible): "Este iPhone no es compatible con Apple Intelligence"
        case .unavailable(.modelNotReady): "El modelo todavía se está descargando"
        case .unavailable: "El modelo no está disponible"
        }
    }

    private func read(_ connection: NWConnection) {
        connection.receive(minimumIncompleteLength: 1, maximumLength: 65536) { [weak self] data, _, ended, error in
            Task { @MainActor in
                guard let self, self.client === connection else { return }
                self.received.append(data ?? Data())
                while let end = self.received.firstIndex(of: 10) {
                    self.handle(Data(self.received[..<end]))
                    self.received = Data(self.received[(end + 1)...])
                }
                if ended || error != nil || self.received.count > Self.longestLine {
                    self.answer?.cancel()
                    connection.cancel()
                    self.client = nil
                    self.status = "Esperando al ordenador"
                } else {
                    self.read(connection)
                }
            }
        }
    }

    private func handle(_ line: Data) {
        guard let order = try? JSONSerialization.jsonObject(with: line) as? [String: Any] else { return }
        if order["reset"] != nil {
            answer?.cancel()
            session = LanguageModelSession()
        } else if order["cancel"] != nil {
            answer?.cancel()
        } else if let prompt = order["prompt"] as? String {
            let previous = answer
            answer = Task {
                await previous?.value
                await reply(to: prompt)
            }
        }
    }

    private func reply(to prompt: String) async {
        do {
            for try await partial in session.streamResponse(to: prompt) {
                send(["text": partial.content])
            }
            send(["done": true])
        } catch is CancellationError {
            send(["done": true])
        } catch {
            send(["error": error.localizedDescription])
        }
    }

    private func send(_ message: [String: Any]) {
        guard var data = try? JSONSerialization.data(withJSONObject: message) else { return }
        data.append(10)
        client?.send(content: data, completion: .idempotent)
    }
}
