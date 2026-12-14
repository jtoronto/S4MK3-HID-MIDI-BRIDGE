using S4Bridge.Core;

namespace S4Bridge.Tests;

internal static class MappingInventoryTests
{
    private const string Address = "<key>midiChannel</key><integer>8</integer>" +
        "<key>midiData</key><integer>64</integer><key>midiMessageType</key><integer>1</integer>";
    private const string Parameter = "<key>actionParameter</key><integer>0</integer>";
    private const string Feedback = "<key>output</key><dict><key>midiMessageType</key><integer>3</integer>" +
        "<key>midiMinValue</key><real>1</real></dict>";
    private const string Pickup = "<key>pickupMode</key><true/>";
    private const string Published = "<dict><key>keyPath</key><string>state</string>" +
        "<key>midiChannel</key><integer>0</integer><key>midiData</key><integer>32</integer>" +
        "<key>midiMessageType</key><integer>3</integer></dict>";

    private static string Mapping(string endpoint, string parameter = Parameter, string feedback = Feedback,
        string pickup = Pickup, string published = Published, string extra = "") =>
        $"<?xml version=\"1.0\"?><!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" " +
        $"\"http://www.apple.com/DTDs/PropertyList-1.0.dtd\"><plist version=\"1.0\"><dict>" +
        $"<key>endpointName</key><string>{endpoint}</string><key>version</key><integer>99</integer>" +
        $"<key>controls</key><array><dict><key>keyPath</key><string>action</string>{Address}" +
        $"{parameter}{feedback}{pickup}</dict>{extra}</array>" +
        $"<key>outputs</key><array>{published}</array></dict></plist>";

    private static string Write(Fixture fixture, string name, string content)
    {
        var path = fixture.PathFor(name);
        File.WriteAllText(path, content);
        return path;
    }

    public static void Register(List<(string, Func<Task>)> tests)
    {
        Check.Add(tests, "old BLOOP mapping needs a fresh import even with matching controls", () =>
        {
            using var f = new Fixture();
            var directory = f.PathFor("mappings");
            Directory.CreateDirectory(directory);
            var reference = Write(f, "reference", Mapping(BloopEndpoint.PortName));
            var previous = Path.Combine(directory, "Custom.djayMidiMapping");
            var original = Mapping("S4 MK3 Bridge BLOOP");
            File.WriteAllText(previous, original);
            Check.Equal(MappingStatus.Incomplete, DjayMappingInventory.Check(directory, reference));
            File.Copy(reference, Path.Combine(directory, "New.djayMidiMapping"));
            Check.Equal(MappingStatus.Compatible, DjayMappingInventory.Check(directory, reference));
            Check.Equal(original, File.ReadAllText(previous));
        });
        Check.Add(tests, "inventory prioritizes compatible bindings and preserves installed files", () =>
        {
            using var f = new Fixture();
            var directory = f.PathFor("mappings");
            var reference = Write(f, "reference", Mapping(BloopEndpoint.PortName));
            Check.Equal(MappingStatus.Missing, DjayMappingInventory.Check(directory, reference));
            Directory.CreateDirectory(directory);
            var other = Path.Combine(directory, "profile.djayMidiMapping");
            File.WriteAllText(other, Mapping("other endpoint"));
            Check.Equal(MappingStatus.Missing, DjayMappingInventory.Check(directory, reference));
            var older = Path.Combine(directory, "older.djayMidiMapping");
            var oldBytes = Mapping(BloopEndpoint.PortName, parameter: "");
            File.WriteAllText(older, oldBytes);
            Check.Equal(MappingStatus.Incomplete, DjayMappingInventory.Check(directory, reference));
            File.WriteAllText(Path.Combine(directory, "damaged.djayMidiMapping"), "not xml");
            Check.Equal(MappingStatus.Incomplete, DjayMappingInventory.Check(directory, reference));
            File.Move(older, f.PathFor("outside.djayMidiMapping"));
            Check.Equal(MappingStatus.Unverifiable, DjayMappingInventory.Check(directory, reference));
            File.Move(f.PathFor("outside.djayMidiMapping"), older);
            var extra = "<dict><key>keyPath</key><string>custom</string>" + Address + "</dict>";
            File.WriteAllText(Path.Combine(directory, "custom.DJAYMIDIMAPPING"),
                Mapping(BloopEndpoint.PortName, extra: extra));
            Check.Equal(MappingStatus.Compatible, DjayMappingInventory.Check(directory, reference));
            Check.Equal(oldBytes, File.ReadAllText(older));
        });

        Check.Add(tests, "inventory compares typed parameters, pickup, and both output forms", () =>
        {
            using var f = new Fixture();
            var directory = f.PathFor("mappings");
            Directory.CreateDirectory(directory);
            var reference = Write(f, "reference", Mapping(BloopEndpoint.PortName));
            var candidate = Path.Combine(directory, "candidate.djayMidiMapping");
            var variations = new[]
            {
                Mapping(BloopEndpoint.PortName, parameter: "<key>actionParameter</key><string>0</string>"),
                Mapping(BloopEndpoint.PortName, pickup: ""),
                Mapping(BloopEndpoint.PortName, feedback: ""),
                Mapping(BloopEndpoint.PortName, feedback: Feedback.Replace("<real>1</real>", "<real>2</real>")),
                Mapping(BloopEndpoint.PortName, published: Published.Replace("<integer>32</integer>", "<integer>33</integer>"))
            };
            foreach (var variation in variations)
            {
                File.WriteAllText(candidate, variation);
                Check.Equal(MappingStatus.Incomplete, DjayMappingInventory.Check(directory, reference));
            }
            File.WriteAllText(candidate, Mapping(BloopEndpoint.PortName,
                feedback: Feedback.Replace("<real>1</real>", "<integer>1</integer>")));
            Check.Equal(MappingStatus.Compatible, DjayMappingInventory.Check(directory, reference));
        });

        Check.Add(tests, "inventory rejects invalid references and malformed or oversized candidates", () =>
        {
            using var f = new Fixture();
            var directory = f.PathFor("mappings");
            Directory.CreateDirectory(directory);
            var reference = Write(f, "reference", Mapping("other endpoint"));
            Check.Equal(MappingStatus.Unverifiable, DjayMappingInventory.Check(directory, reference));
            File.WriteAllText(reference, Mapping(BloopEndpoint.PortName, published: ""));
            Check.Equal(MappingStatus.Unverifiable, DjayMappingInventory.Check(directory, reference));
            File.WriteAllText(reference, Mapping(BloopEndpoint.PortName));
            var candidate = Path.Combine(directory, "candidate.djayMidiMapping");
            File.WriteAllText(candidate, Mapping(BloopEndpoint.PortName).Replace(Address, ""));
            Check.Equal(MappingStatus.Incomplete, DjayMappingInventory.Check(directory, reference));
            File.WriteAllText(candidate, "<plist><dict>" + new string('x', 16 * 1024 * 1024) + "</dict></plist>");
            Check.Equal(MappingStatus.Unverifiable, DjayMappingInventory.Check(directory, reference));
            File.WriteAllText(candidate, "<!DOCTYPE plist [<!ENTITY x SYSTEM \"file:///nonexistent\">]>" +
                "<plist><dict><key>endpointName</key><string>&x;</string></dict></plist>");
            Check.Equal(MappingStatus.Unverifiable, DjayMappingInventory.Check(directory, reference));
        });
    }
}
