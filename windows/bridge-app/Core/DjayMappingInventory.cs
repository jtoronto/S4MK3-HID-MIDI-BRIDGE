using System.Globalization;
using System.Xml;
using System.Xml.Linq;

namespace S4Bridge.Core;

public enum MappingStatus { Missing, Incomplete, Compatible, Unverifiable }

public static class DjayMappingInventory
{
    private const long MaxXmlCharacters = 16 * 1024 * 1024;
    private const int MaxCandidates = 4096;

    public static MappingStatus Check(string directory, string reference)
    {
        Mapping baseline;
        try { baseline = Read(reference); }
        catch (Exception ex) when (IsReadError(ex)) { return MappingStatus.Unverifiable; }
        if (baseline.Endpoint != BloopEndpoint.PortName || baseline.Bindings is not { } required ||
            required.Controls.Count == 0 || required.Outputs.Count == 0)
            return MappingStatus.Unverifiable;

        var incomplete = false;
        var unreadable = false;
        var candidates = 0;
        try
        {
            foreach (var path in Directory.EnumerateFiles(directory))
            {
                if (!Path.GetExtension(path).Equals(".djaymidimapping", StringComparison.OrdinalIgnoreCase))
                    continue;
                if (++candidates > MaxCandidates) return MappingStatus.Unverifiable;
                Mapping mapping;
                try { mapping = Read(path); }
                catch (Exception ex) when (IsReadError(ex)) { unreadable = true; continue; }
                if (mapping.Endpoint == BloopEndpoint.PreviousPortName) incomplete = true;
                if (mapping.Endpoint != BloopEndpoint.PortName) continue;
                if (mapping.Bindings is { } found && required.Controls.IsSubsetOf(found.Controls) &&
                    required.Outputs.IsSubsetOf(found.Outputs))
                    return MappingStatus.Compatible;
                incomplete = true;
            }
        }
        catch (DirectoryNotFoundException) { return MappingStatus.Missing; }
        catch (Exception ex) when (IsReadError(ex)) { return MappingStatus.Unverifiable; }
        // djay also stores non-XML mappings for other controllers here. Don't
        // hide a known BLOOP mismatch behind a file we couldn't inspect.
        return incomplete ? MappingStatus.Incomplete :
            unreadable ? MappingStatus.Unverifiable : MappingStatus.Missing;
    }

    private static bool IsReadError(Exception ex) =>
        ex is IOException or UnauthorizedAccessException or XmlException or InvalidDataException
            or ArgumentException or System.Security.SecurityException;

    private sealed record Address(long Channel, long Number, long Type);
    private sealed record Output(Address Address, double Minimum, double Maximum, string? ControlType);
    private sealed record Parameter(string Type, string Value);
    private sealed record Binding(string Key, Address Address, Parameter? Parameter, string? ControlType,
        bool Pickup, Output? Feedback);
    private sealed record PublishedOutput(string Key, Output Output);
    private sealed record BindingSets(HashSet<Binding> Controls, HashSet<PublishedOutput> Outputs);
    private sealed record Mapping(string Endpoint, BindingSets? Bindings);

    private static Dictionary<string, XElement> Dictionary(XElement element)
    {
        if (element.Name != "dict") throw new InvalidDataException("Expected dictionary.");
        var fields = new Dictionary<string, XElement>(StringComparer.Ordinal);
        using var items = element.Elements().GetEnumerator();
        while (items.MoveNext())
        {
            var key = items.Current;
            if (key.Name != "key" || key.HasElements || !items.MoveNext() ||
                !fields.TryAdd(key.Value, items.Current))
                throw new InvalidDataException("Malformed dictionary.");
        }
        return fields;
    }

    private static string? Text(Dictionary<string, XElement> fields, string key, string type) =>
        fields.TryGetValue(key, out var value) && value.Name == type && !value.HasElements
            ? value.Value : null;

    private static long? Integer(Dictionary<string, XElement> fields, string key) =>
        long.TryParse(Text(fields, key, "integer"), NumberStyles.Integer, CultureInfo.InvariantCulture,
            out var value) ? value : null;

    private static double Number(Dictionary<string, XElement> fields, string key, double fallback)
    {
        var text = Text(fields, key, "integer") ?? Text(fields, key, "real");
        return double.TryParse(text, NumberStyles.Float, CultureInfo.InvariantCulture, out var value) &&
            double.IsFinite(value) ? value : fallback;
    }

    private static Address ReadAddress(Dictionary<string, XElement> fields, Address? fallback = null) =>
        new(Integer(fields, "midiChannel") ?? fallback?.Channel ?? throw new InvalidDataException("Missing channel."),
            Integer(fields, "midiData") ?? fallback?.Number ?? throw new InvalidDataException("Missing data."),
            Integer(fields, "midiMessageType") ?? fallback?.Type ?? throw new InvalidDataException("Missing type."));

    private static Output ReadOutput(Dictionary<string, XElement> fields, Address? fallback = null) =>
        new(ReadAddress(fields, fallback), Number(fields, "midiMinValue", 0),
            Number(fields, "midiMaxValue", 127), Text(fields, "controlType", "string"));

    private static Binding ReadBinding(XElement element)
    {
        var fields = Dictionary(element);
        var key = Text(fields, "keyPath", "string") ?? throw new InvalidDataException("Missing key path.");
        var address = ReadAddress(fields);
        var index = Integer(fields, "actionParameter");
        var name = Text(fields, "actionParameter", "string");
        var parameter = index is { } i ? new Parameter("integer", i.ToString(CultureInfo.InvariantCulture)) :
            name is not null ? new Parameter("string", name) : null;
        var pickup = fields.TryGetValue("pickupMode", out var p) && p.Name == "true" && !p.HasElements;
        var feedback = fields.TryGetValue("output", out var output) && output.Name == "dict"
            ? ReadOutput(Dictionary(output), address) : null;
        return new Binding(key, address, parameter, Text(fields, "controlType", "string"), pickup, feedback);
    }

    private static PublishedOutput ReadPublishedOutput(XElement element)
    {
        var fields = Dictionary(element);
        return new PublishedOutput(Text(fields, "keyPath", "string") ??
            throw new InvalidDataException("Missing output key path."), ReadOutput(fields));
    }

    private static Mapping Read(string path)
    {
        var settings = new XmlReaderSettings
        {
            DtdProcessing = DtdProcessing.Ignore,
            XmlResolver = null,
            MaxCharactersInDocument = MaxXmlCharacters
        };
        using var reader = XmlReader.Create(path, settings);
        var document = XDocument.Load(reader);
        var root = document.Root;
        if (root?.Name != "plist" || root.Elements().Count() != 1)
            throw new InvalidDataException("Missing plist root.");
        var fields = Dictionary(root.Elements().Single());
        var endpoint = Text(fields, "endpointName", "string") ??
            throw new InvalidDataException("Missing endpoint.");
        try
        {
            if (!fields.TryGetValue("controls", out var controls) || controls.Name != "array" ||
                !fields.TryGetValue("outputs", out var outputs) || outputs.Name != "array")
                return new Mapping(endpoint, null);
            return new Mapping(endpoint, new BindingSets(
                controls.Elements().Select(ReadBinding).ToHashSet(),
                outputs.Elements().Select(ReadPublishedOutput).ToHashSet()));
        }
        catch (InvalidDataException) { return new Mapping(endpoint, null); }
    }
}
