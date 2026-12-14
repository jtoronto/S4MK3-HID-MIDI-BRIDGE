using System.Text.Json.Nodes;
using System.Text.Json;
using System.Xml.Linq;
using System.Diagnostics;

namespace S4Bridge.Tests;

// Test-only downstream executable. Never copied to a host package or labeled Rust.
internal static class ChildFixture
{
    public static async Task<int> Run(string[] args)
    {
        if (args.Contains("--generate-mapping")) return Generate(args);
        if (args[0] == "motor-readiness") return await MotorReadinessFixture.Run();
        var profile = args.ElementAtOrDefault(1) ?? "full";
        if (args[0] is "managed" or "ni-tension" && args.Contains("--prepare-bloop-input"))
        {
            Console.WriteLine("S4_BLOOP_PREPARED 1");
            if (await Console.In.ReadLineAsync() != "S4_BLOOP_BEGIN 1") return 18;
            Console.WriteLine("S4_BLOOP_ATTACHED 1");
        }
        if (args[0] == "platter-log")
        {
            Console.WriteLine(DiagnosticsTests.Platter);
            Console.WriteLine("S4_PLATTER_STATUS invalid");
            Console.WriteLine("S4_NI_JOG_TENSION submitted 244");
            Console.Error.WriteLine("Warning about S4_PLATTER_STATUS");
            return 0;
        }
        if (args[0] == "ni-tension")
        {
            Console.WriteLine(ProtocolTests.Status(profile, "starting"));
            Console.WriteLine("S4_SCREEN_STATUS 0 active");
            Console.WriteLine("FIXTURE_EARLY_SCREEN");
            var latest = "";
            while (await Console.In.ReadLineAsync() is { } command)
            {
                if (command == "S4_SCREEN_CONTROL 1 ON")
                    Console.WriteLine(ProtocolTests.Status(profile));
                else if (command == "S4_SCREEN_CONTROL 2 ON")
                {
                    if (latest != "") Console.WriteLine("S4_NI_JOG_TENSION submitted " + latest);
                    Console.WriteLine("FIXTURE_BARRIER");
                }
                else if (command.StartsWith("ni_jog_tension ", StringComparison.Ordinal))
                {
                    latest = command["ni_jog_tension ".Length..];
                    Console.WriteLine("FIXTURE_TENSION " + latest);
                }
                else if (command.StartsWith("S4_BRIDGE_CONTROL ", StringComparison.Ordinal) &&
                    command.EndsWith(" STOP", StringComparison.Ordinal))
                {
                    var fields = command.Split(' ');
                    Console.WriteLine(ProtocolTests.Status(profile, "stopping", fields[1]));
                    return 0;
                }
            }
            return 0;
        }
        if (args[0] == "prepared-midi")
        {
            if (!args.Contains("--prepare-bloop-input") || File.ReadAllText(args[2]) != "prepared")
                return 14;
            Console.WriteLine("S4_BLOOP_PREPARED 1");
            var command = await Console.In.ReadLineAsync();
            if (command != "S4_BLOOP_BEGIN 1") return 15;
            if (File.ReadAllText(args[2]) != "published") return 16;
            Console.WriteLine("S4_BLOOP_ATTACHED 1");
            Console.WriteLine(ProtocolTests.Status(profile, "starting"));
            Console.WriteLine(ProtocolTests.Status(profile));
            while (await Console.In.ReadLineAsync() is { } line)
            {
                if (!line.EndsWith(" STOP", StringComparison.Ordinal)) continue;
                Console.WriteLine(ProtocolTests.Status(profile, "stopping", line.Split(' ')[1]));
                return 0;
            }
            return 17;
        }
        if (args[0].StartsWith("screen-diag", StringComparison.Ordinal))
        {
            if (!args.Contains("--prepare-screen-motor-diagnostics"))
                return 11;
            if (args[0] == "screen-diag-fail") return 12;
            if (args[0] == "screen-diag-gated")
            {
                Console.WriteLine("FIXTURE_PREPARING");
                if (await Console.In.ReadLineAsync() != "S4_SCREEN_CONTROL 1 ON") return 0;
            }
            if (args[0] == "screen-diag-wait")
                Console.WriteLine("FIXTURE_WAITING");
            else
                Console.WriteLine("S4_SCREEN_DIAG_PREPARED 1");
            var began = false;
            while (await Console.In.ReadLineAsync() is { } command)
            {
                if (command.StartsWith("S4_BRIDGE_CONTROL ", StringComparison.Ordinal) &&
                    command.EndsWith(" STOP", StringComparison.Ordinal))
                    return 0;
                if (command == "S4_SCREEN_DIAG_BEGIN 1" && args[0] != "screen-diag-wait")
                {
                    if (File.ReadAllText(args[2]) != "published") return 13;
                    Console.WriteLine("FIXTURE_BEGAN_WITH_ENDPOINT");
                    Console.WriteLine(ProtocolTests.Status(profile, "starting"));
                    Console.WriteLine(ProtocolTests.Status(profile));
                    began = true;
                    break;
                }
            }
            if (!began) return 0;
        }
        if (args[0] == "exit7") { Console.WriteLine("SUCCESS-LOOKING OUTPUT"); return 7; }
        if (args[0] == "motor-stderr")
        {
            Console.Error.WriteLine(ProtocolTests.Status(profile));
            Console.WriteLine("STDERR_STATUS_SENT");
            Console.WriteLine(ProtocolTests.Status(profile, "starting"));
            if (await Console.In.ReadLineAsync() is null) return 0;
            Console.WriteLine(ProtocolTests.Status(profile));
            while (await Console.In.ReadLineAsync() is { } line)
            {
                var fields = line.Split(' ');
                if (fields.Length == 3 && fields[0] == "S4_BRIDGE_CONTROL" && fields[2] == "STOP")
                {
                    Console.WriteLine("S4_MOTOR_CONFIG {\"jog\":{\"platter_target_rpm\":33}}");
                    Console.Error.WriteLine("2026-11-04T00:00:00.000000Z DEBUG MOTOR_JOG_BEND side=\"left\" deck=1 steps=-2");
                    Console.Error.WriteLine("2026-11-04T00:00:00.020000Z DEBUG MOTOR_REGULATOR data={\"host_us\":20000}");
                    Console.Error.WriteLine("2026-11-04T00:00:00.030000Z DEBUG UNRELATED_STDERR_NOISE ignored=true");
                    Console.WriteLine("STOP_BURST_SENT");
                    Console.WriteLine(ProtocolTests.Status(profile, "stopping", fields[1]));
                    Console.WriteLine("STOP_ACK");
                    Console.Error.WriteLine("TAIL_DRAINED");
                    return 0;
                }
            }
            Console.WriteLine(ProtocolTests.Status(profile, "stopping"));
            Console.WriteLine("EOF_ACK"); return 0;
        }
        if (args[0] == "stderr")
        {
            Console.Error.WriteLine(ProtocolTests.Status(profile));
            Console.WriteLine("STDERR_STATUS_SENT");
            await Console.In.ReadLineAsync(); return 0;
        }
        Console.WriteLine(ProtocolTests.Status(profile, "starting"));
        if (args[0] == "capture-lifecycle")
            Console.WriteLine("S4_MIDI_CAPTURE_STATUS " + JsonSerializer.Serialize(new
                { version = 1, state = "started", path = args[2], max_file_bytes = 1048576 }));
        Console.WriteLine(ProtocolTests.Status(profile));
        Console.WriteLine("S4_MOTOR_CONFIG {\"jog\":{\"platter_target_rpm\":33}}");
        while (await Console.In.ReadLineAsync() is { } line)
        {
            if (args[0] == "capture-pipes") Console.WriteLine("INPUT " + line);
            var fields = line.Split(' ');
            if (args[0] == "capture-lifecycle" && fields.Length == 3 &&
                fields[0] == "S4_MIDI_CAPTURE_MARK" && fields[2] == "issue")
                Console.WriteLine("S4_MIDI_CAPTURE_STATUS " + JsonSerializer.Serialize(new
                    { version = 1, state = "marker", request_id = fields[1], accepted = true,
                      sequence = 0, elapsed_us = 1, reason = (string?)null }));
            if (fields.Length == 3 && fields[0] == "S4_BRIDGE_CONTROL" && fields[2] == "STOP")
            {
                if (args[0] == "hang") { Console.WriteLine("STOP_IGNORED"); continue; }
                if (args[0] == "capture-lifecycle")
                    Console.WriteLine("S4_MIDI_CAPTURE_STATUS " + JsonSerializer.Serialize(new
                    {
                        version = 1, state = "finished", path = args[2], error = (string?)null,
                        counts = new { attempted = 1, queued = 1, written = 1, dropped_full = 0,
                            dropped_oversized = 0, dropped_disconnected = 0, dropped_limit = 0, dropped_limit_queued = 0,
                            unwritten = 0, truncated = false }
                    }));
                Console.WriteLine(ProtocolTests.Status(profile, "stopping", fields[1]));
                Console.WriteLine("STOP_ACK");
                Console.Error.WriteLine("TAIL_DRAINED");
                return 0;
            }
            if (fields.Length == 3 && fields[0] == "S4_SCREEN_CONTROL")
                Console.WriteLine($"S4_SCREEN_STATUS {fields[1]} {(fields[2] == "OFF" ? "inactive" : "active")}");
        }
        Console.WriteLine(ProtocolTests.Status(profile, "stopping"));
        Console.WriteLine("EOF_ACK"); return 0;
    }
    public static int Generate(string[] args)
    {
        if (args[Array.IndexOf(args, "--midi-backend") + 1] != "bloop")
        {
            Console.Error.WriteLine("WRONG_GENERATOR_BACKEND");
            return 7;
        }
        var output = args[Array.IndexOf(args, "--generate-mapping") + 1];
        if (args.Contains("--djay6-fx-config") || args.Contains("--ni-decks")) return 9;
        var assignable = args.Contains("--djay6-assignable");
        var config = args[Array.IndexOf(args, "--jog-config") + 1];
        var jog = JsonNode.Parse(File.ReadAllText(config))!.AsObject();
        if (jog["scratch_reaction"]!.GetValue<int>() == 149) { Console.Error.WriteLine("GENERATOR_FAILURE"); return 7; }
        if (jog["scratch_speed"]!.GetValue<double>() == 13) return 0;
        // Use the real offline generator so this fixture cannot silently drift
        // from its full command, feedback and indexed Favorites contract.
        var binary = "s4mk3-hid-midi-bridge" + (OperatingSystem.IsWindows() ? ".exe" : "");
        var packaged = Path.Combine(AppContext.BaseDirectory, "Resources", binary);
        var engine = Environment.GetEnvironmentVariable("S4_TEST_GENERATOR") ??
            (File.Exists(packaged) ? packaged : Path.GetFullPath(Path.Combine("target", "debug", binary)));
        var start = new ProcessStartInfo(engine) { UseShellExecute = false };
        start.ArgumentList.Add("--midi-backend");
        start.ArgumentList.Add("bloop");
        if (assignable) start.ArgumentList.Add("--djay6-assignable");
        foreach (var arg in new[] { "--generate-mapping", output, "--jog-config", config })
            start.ArgumentList.Add(arg);
        using var generator = Process.Start(start) ?? throw new IOException("Missing offline mapping generator.");
        if (!generator.WaitForExit(10000)) { generator.Kill(true); return 8; }
        if (generator.ExitCode != 0) return generator.ExitCode;
        if (jog["scratch_reaction"]!.GetValue<int>() == 148)
        {
            var doc = XDocument.Load(output);
            doc.Descendants("key").Single(k => k.Value == "endpointName").ElementsAfterSelf().First().Value = "Foreign MIDI";
            doc.Save(output);
        }
        return 0;
    }
}
