using System.Globalization;
using System.Security.Cryptography;
using System.Text.Json;
using System.Xml.Linq;
using S4Bridge.Core;

namespace S4Bridge.Tests;

internal static class RealGeneratorTest
{
    public static async Task<int> Run(string[] args)
    {
        var resources = Path.Combine(AppContext.BaseDirectory, "Resources");
        var (engine, upstream, root) = args.Length switch
        {
            1 => (Path.Combine(resources, "s4mk3-hid-midi-bridge.exe"),
                  Path.Combine(resources, "S4 MK3 Bridge Windows.djayMidiMapping"),
                  Path.GetFullPath(args[0])),
            3 => (Path.GetFullPath(args[0]), Path.GetFullPath(args[1]), Path.GetFullPath(args[2])),
            _ => throw new ArgumentException("Expected <fresh-evidence-dir> or <engine> <upstream-mapping> <fresh-evidence-dir>.")
        };
        if (Directory.Exists(root)) throw new IOException("Evidence directory already exists.");
        Directory.CreateDirectory(root);
        var store = new PreferenceStore(resources, Path.Combine(root, "preferences"));
        store.Save();
        var exporter = new MappingExporter(engine, Path.Combine(root, "Temp"));
        var output = new List<string>();
        exporter.Output += line => { lock (output) output.Add(line); };
        var baseline = Path.Combine(root, "baseline.djayMidiMapping");
        await exporter.ExportAsync(baseline, store.Editor.Jog);
        Check.Equal(Hash(upstream), Hash(baseline));
        var upstream6 = Path.Combine(Path.GetDirectoryName(upstream)!, DjayMapping.FileName(true));
        var baseline6 = Path.Combine(root, "baseline6.djayMidiMapping");
        await exporter.ExportAsync(baseline6, store.Editor.Jog, true);
        Check.Equal(Hash(upstream6), Hash(baseline6));
        Check.Reject(() => DjayMapping.Validate(baseline6, false));
        Check.Reject(() => DjayMapping.Validate(baseline, true));
        store.Editor.Jog.ScratchSpeed = 4.1;
        store.Editor.Jog.PitchBendReaction = 42;
        var custom = Path.Combine(root, "unsaved-jog.djayMidiMapping");
        await exporter.ExportAsync(custom, store.Editor.Jog);
        var custom6 = Path.Combine(root, "unsaved-jog6.djayMidiMapping");
        store.Editor.Jog.ScratchDirection = "reversed";
        await exporter.ExportAsync(custom6, store.Editor.Jog, true);
        Check.True(Hash(custom6) != Hash(baseline6));
        var installed = Path.Combine(root, "installed");
        Directory.CreateDirectory(installed);
        File.Copy(custom, Path.Combine(installed, "My custom mapping.djayMidiMapping"));
        Check.Equal(MappingStatus.Compatible, DjayMappingInventory.Check(installed, upstream));
        Check.Equal(MappingStatus.Incomplete, DjayMappingInventory.Check(installed, upstream6));
        File.Copy(custom6, Path.Combine(installed, "Another name.djayMidiMapping"));
        Check.Equal(MappingStatus.Compatible, DjayMappingInventory.Check(installed, upstream6));
        var doc = XDocument.Load(custom);
        foreach (var deck in Enumerable.Range(1, 4))
        {
            var scratch = doc.Descendants("dict").Single(node =>
                Value(node, "keyPath") == $"turntable{deck}.scratchingMove" && Value(node, "midiData") == "5");
            var bend = doc.Descendants("dict").Single(node =>
                Value(node, "keyPath") == $"turntable{deck}.pitchBendMove");
            Check.Equal(4.1, double.Parse(Value(scratch, "rotarySensitivity")!, CultureInfo.InvariantCulture));
            Check.Equal("42", Value(bend, "rotaryAcceleration"));
        }
        Check.Equal(2.7, store.Saved.Jog.ScratchSpeed);
        Check.Equal(17, store.Saved.Jog.PitchBendReaction);
        await Check.RejectAsync(() => exporter.ExportAsync(upstream, store.Editor.Jog));
        await Check.RejectAsync(() => exporter.ExportAsync(upstream6, store.Editor.Jog, true));
        var receipt = new
        {
            utc = DateTimeOffset.UtcNow,
            executable = engine,
            executable_sha256 = Hash(engine),
            upstream_mapping_sha256 = Hash(upstream),
            baseline_sha256 = Hash(baseline),
            custom_sha256 = Hash(custom),
            baseline6_sha256 = Hash(baseline6),
            upstream6_mapping_sha256 = Hash(upstream6),
            custom6_sha256 = Hash(custom6),
            actual_generator_runs = 4,
            scratch_speed_all_four_decks = 4.1,
            bend_reaction_all_four_decks = 42,
            unsaved_editor_proven = true,
            existing_destination_preserved = true,
            native_windows_execution = OperatingSystem.IsWindows(),
            hardware_opened = false
        };
        File.WriteAllText(Path.Combine(root, "generator-proof.json"),
            JsonSerializer.Serialize(receipt, new JsonSerializerOptions { WriteIndented = true }));
        lock (output) File.WriteAllLines(Path.Combine(root, "generator-output.log"), output);
        Console.WriteLine("PASS actual Rust offline generator: both BLOOP baselines and unsaved Jog exports; no hardware/MIDI access.");
        return 0;
    }
    private static string? Value(XElement node, string key) =>
        node.Elements("key").SingleOrDefault(e => e.Value == key)?.ElementsAfterSelf().First().Value;
    private static string Hash(string path)
    {
        using var stream = File.OpenRead(path);
        return Convert.ToHexStringLower(SHA256.HashData(stream));
    }
}
