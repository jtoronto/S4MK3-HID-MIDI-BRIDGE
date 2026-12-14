using System.Reflection;
using System.Security.Cryptography;
using System.Text;
using System.Xml.Linq;

namespace S4Bridge.Core;

public static class DjayMapping
{
    private static readonly string Release = typeof(DjayMapping).Assembly
        .GetCustomAttribute<AssemblyInformationalVersionAttribute>()!.InformationalVersion.Split('+', 2)[0];
    public static string Configuration => $"Traktor Kontrol S4 MK3 Bridge {Release}";
    public const string Djay5Profile = "Djay 5 — Full controller + LED feedback";
    public static string FileName(bool assignable) => assignable
        ? "S4 MK3 Bridge Windows djay 6.djayMidiMapping" : "S4 MK3 Bridge Windows.djayMidiMapping";

    private static XElement? Field(XElement dict, string key) => dict.Elements("key")
        .SingleOrDefault(k => k.Value == key)?.ElementsAfterSelf().FirstOrDefault();

    private static int Integer(XElement row, string field)
    {
        if (Field(row, field) is not { Name.LocalName: "integer" } value || value.Elements().Any() ||
            !value.Value.All(char.IsAsciiDigit) || !int.TryParse(value.Value, out var number))
            throw new InvalidDataException($"Missing or malformed {field}.");
        return number;
    }

    private static string ReadAddress(XElement row)
    {
        if (row.Name != "dict") throw new InvalidDataException("Expected a MIDI dictionary.");
        var channel = Integer(row, "midiChannel");
        var type = Integer(row, "midiMessageType");
        var data = Integer(row, "midiData");
        if (channel > 15 || type is not (1 or 3) || data > 127)
            throw new InvalidDataException($"Invalid MIDI address: {channel}:{type}:{data}.");
        return $"{channel}:{type}:{data}";
    }

    private static string Token(XElement value)
    {
        if (value.Elements().Any() || string.IsNullOrWhiteSpace(value.Value) ||
            value.Value.Any(c => c is '|' or '\n' or '\r'))
            throw new InvalidDataException("Malformed MIDI route field.");
        return value.Value;
    }

    // Pin the ordered Rust BLOOP wire contract, not user files or adjustable jog
    // values. Refresh only after reviewing both real --generate-mapping exports.
    // Each UTF-8 line covers direction, key, address, typed action parameter
    // (including explicit Favorite 0) and the associated embedded reply.
    public static void Validate(string path, bool assignable)
    {
        var root = XDocument.Load(path).Element("plist")?.Elements("dict").SingleOrDefault()
            ?? throw new InvalidDataException("Missing mapping dictionary.");
        if (Field(root, "endpointName") is not { Name.LocalName: "string", Value: BloopEndpoint.PortName })
            throw new InvalidDataException("Mapping lacks the Windows BLOOP endpoint identity.");
        var name = Field(root, "name");
        if (assignable ? name?.Name != "string" || name.Value != Configuration : name is not null)
            throw new InvalidDataException("Unexpected djay mapping profile or release.");
        if (Field(root, "controls") is not { Name.LocalName: "array" } controls || !controls.Elements("dict").Any()
            || Field(root, "outputs") is not { Name.LocalName: "array" } outputs)
            throw new InvalidDataException("Missing mapping controls or outputs.");
        var contract = new StringBuilder();
        var addresses = new HashSet<string>();
        foreach (var (direction, rows) in new[] { ("controls", controls), ("outputs", outputs) })
        foreach (var row in rows.Elements())
        {
            if (Field(row, "keyPath") is not { Name.LocalName: "string" } key)
                throw new InvalidDataException("Missing MIDI key path.");
            var address = ReadAddress(row);
            var reply = Field(row, "output") is { } output ? ReadAddress(output) : "";
            if (!addresses.Add(address) || (reply.Length != 0 && !addresses.Add(reply)))
                throw new InvalidDataException($"Duplicate or overlapping BLOOP address for {key.Value}.");
            var parameter = Field(row, "actionParameter") is { } p ? $"{p.Name}:{Token(p)}" : "";
            contract.Append($"{direction}|{Token(key)}|{address}|{parameter}|{reply}\n");
        }
        var digest = Convert.ToHexStringLower(SHA256.HashData(Encoding.UTF8.GetBytes(contract.ToString())));
        var expected = assignable
            ? "e975b51147b575c2573d1a2785c0ea17a463b71548091aed68cfc439ea3f3f0a"
            : "c49be57ab8aa427268b1e9388e6245d43b79f8389202cf7f0d82adf6d2f8e711";
        if (digest != expected)
            throw new InvalidDataException($"Unexpected BLOOP mapping contract for {FileName(assignable)}: {digest}.");
    }
}
