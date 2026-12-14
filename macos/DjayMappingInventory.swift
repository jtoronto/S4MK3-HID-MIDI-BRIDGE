import Foundation

enum DjayMappingStatus: Equatable {
    case notApplicable, checking, missing, incomplete, compatible, unverifiable

    var message: String? {
        switch self {
        case .notApplicable: return nil
        case .checking: return "Checking for a compatible Djay mapping…"
        case .missing: return "No mapping found for this profile. Install a new copy before using it in Djay."
        case .incomplete: return "The mapping found for this profile is older or incomplete. Install a new copy under a different filename."
        case .compatible: return "Compatible mapping found. Confirm that it’s selected in Djay."
        case .unverifiable: return "Could not verify the installed mappings. Check the mapping in Djay or install a new copy."
        }
    }

    var warns: Bool {
        self == .missing || self == .incomplete || self == .unverifiable
    }
}

enum DjayMappingInventory {
    static func check(directory: URL, reference: URL, endpoint: String) -> DjayMappingStatus {
        guard let baseline = try? read(reference), baseline.endpoint == endpoint,
              let required = baseline.bindings, !required.controls.isEmpty, !required.outputs.isEmpty
        else { return .unverifiable }

        let files: [URL]
        do {
            files = try FileManager.default.contentsOfDirectory(at: directory, includingPropertiesForKeys: nil)
        } catch {
            let error = error as NSError
            return error.domain == NSCocoaErrorDomain
                && [NSFileReadNoSuchFileError, NSFileNoSuchFileError].contains(error.code)
                ? .missing : .unverifiable
        }

        var incomplete = false
        var unreadable = false
        for file in files where file.pathExtension.lowercased() == "djaymidimapping" {
            guard let mapping = try? read(file) else {
                unreadable = true
                continue
            }
            guard mapping.endpoint == endpoint else { continue }
            if let bindings = mapping.bindings,
               required.controls.isSubset(of: bindings.controls),
               required.outputs.isSubset(of: bindings.outputs) { return .compatible }
            incomplete = true
        }
        if unreadable { return .unverifiable }
        return incomplete ? .incomplete : .missing
    }

    private struct Address: Hashable {
        let channel: Int
        let number: Int
        let type: Int

        init(_ fields: [String: Any], fallback: Address? = nil) throws {
            guard let channel = fields["midiChannel"] as? Int ?? fallback?.channel,
                  let number = fields["midiData"] as? Int ?? fallback?.number,
                  let type = fields["midiMessageType"] as? Int ?? fallback?.type
            else { throw CocoaError(.propertyListReadCorrupt) }
            self.channel = channel
            self.number = number
            self.type = type
        }
    }

    private struct Output: Hashable {
        let address: Address
        let minimum: Double
        let maximum: Double
        let controlType: String?

        init(_ fields: [String: Any], fallback: Address? = nil) throws {
            address = try Address(fields, fallback: fallback)
            minimum = fields["midiMinValue"] as? Double ?? 0
            maximum = fields["midiMaxValue"] as? Double ?? 127
            controlType = fields["controlType"] as? String
        }
    }

    private enum Parameter: Hashable {
        case index(Int), name(String)
    }

    private struct Binding: Hashable {
        let key: String
        let address: Address
        let parameter: Parameter?
        let controlType: String?
        let pickup: Bool
        let feedback: Output?

        init(_ fields: [String: Any]) throws {
            guard let key = fields["keyPath"] as? String else { throw CocoaError(.propertyListReadCorrupt) }
            self.key = key
            let address = try Address(fields)
            self.address = address
            if let index = fields["actionParameter"] as? Int {
                parameter = .index(index)
            } else {
                parameter = (fields["actionParameter"] as? String).map(Parameter.name)
            }
            controlType = fields["controlType"] as? String
            pickup = fields["pickupMode"] as? Bool ?? false
            feedback = try (fields["output"] as? [String: Any]).map { try Output($0, fallback: address) }
        }
    }

    private struct Mapping {
        let endpoint: String
        let bindings: (controls: Set<Binding>, outputs: Set<PublishedOutput>)?
    }

    private struct PublishedOutput: Hashable {
        let key: String
        let output: Output

        init(_ fields: [String: Any]) throws {
            guard let key = fields["keyPath"] as? String else { throw CocoaError(.propertyListReadCorrupt) }
            self.key = key
            output = try Output(fields)
        }
    }

    private static func read(_ url: URL) throws -> Mapping {
        let data = try Data(contentsOf: url)
        guard let root = try PropertyListSerialization.propertyList(from: data, format: nil) as? [String: Any],
              let endpoint = root["endpointName"] as? String
        else { throw CocoaError(.propertyListReadCorrupt) }
        guard let controls = root["controls"] as? [[String: Any]],
              let outputs = root["outputs"] as? [[String: Any]],
              let parsedControls = try? controls.map(Binding.init),
              let parsedOutputs = try? outputs.map(PublishedOutput.init)
        else { return Mapping(endpoint: endpoint, bindings: nil) }
        return Mapping(endpoint: endpoint, bindings: (Set(parsedControls), Set(parsedOutputs)))
    }
}
