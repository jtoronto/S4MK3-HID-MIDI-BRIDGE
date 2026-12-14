using System.Text.Json.Nodes;
using S4Bridge.Core;
using S4Bridge.Models;

namespace S4Bridge.Tests;

internal static class ProtocolTests
{
    public static string Status(string profile = "full", string state = "ready", string? id = null,
        string backend = "bloop") =>
        "S4_BRIDGE_STATUS " + new JsonObject
        {
            ["version"] = 1,
            ["state"] = state,
            ["profile"] = profile,
            ["backend"] = backend,
            ["request_id"] = id,
            ["readiness"] = new JsonObject
            {
                ["hid"] = true,
                ["controller_initialized"] = true,
                ["midi_input"] = profile == "full" ? (JsonNode?)JsonValue.Create(true) : null,
                ["midi_output"] = profile != "probe" ? (JsonNode?)JsonValue.Create(true) : null,
                ["feedback"] = profile == "full" ? "unknown" : "not_applicable"
            },
            ["error"] = state == "failed" ? new JsonObject { ["stage"] = "cleanup", ["message"] = "fixture failure" } : null
        }.ToJsonString(new() { WriteIndented = false });
    public static void Register(List<(string, Func<Task>)> tests)
    {
        Check.Add(tests, "early, late and missing playback reports stay distinct from worker readiness", () =>
        {
            var waiting = ManagedStatus.Parse(Status());
            var received = ManagedStatus.Parse(Status().Replace("\"unknown\"", "\"received\""));
            foreach (var early in new[] { true, false })
            {
                var launch = new LaunchState(Guid.NewGuid(), 42, "full");
                Check.True(launch.Accept(early ? received : waiting));
                Check.True(launch.IsReady);
                if (!early)
                {
                    Check.True(launch.PlaybackStatus.Contains("Waiting"));
                    Check.True(launch.Accept(received));
                }
                Check.True(launch.PlaybackStatus.Contains("received"));
                launch.RequestStop(1);
                Check.Equal("", launch.PlaybackStatus);
            }
        });
        Check.Add(tests, "full djay profile survives backend switches without leaking live options", () =>
        {
            using var f = new Fixture();
            var store = new PreferenceStore(f.Resources, f.Root);
            var fx = f.PathFor("djay6-fx-config.json");
            File.WriteAllText(fx, "worker-owned");
            store.Editor.Run.Djay6Assignable = true;
            store.Editor.Run.RawReports = true;
            store.Save();
            var initial = LaunchSpec.Runtime("engine", store, false, null, null);
            Check.True(initial.Arguments.Contains(fx) && !initial.Arguments.Contains("--raw"));
            Check.True(!initial.Arguments.Contains("--djay6-fx-retarget") && !initial.Arguments.Contains("--djay6-osc-port"));
            store.Editor.Run.OscEnabled = true;
            store.Editor.Run.OscPort = 19101;
            store.Editor.Run.FxTakeover = true;
            Check.True(!LaunchSpec.EditorPreview("engine", store, null).Arguments.Contains("--djay6-osc-loop-refresh"));
            store.Editor.Run.OscLoopRefresh = true;
            foreach (var mode in new[] { BridgeMode.NiBridge, BridgeMode.DirectHid })
            {
                store.Editor.Run.Mode = mode;
                store.Save();
                store = new PreferenceStore(f.Resources, f.Root);
                var spec = LaunchSpec.Runtime("engine", store, false, null, null);
                Check.Equal(spec.Preview, LaunchSpec.EditorPreview("engine", store, null).Preview);
                Check.Equal(mode == BridgeMode.NiBridge, spec.StartsScreens);
                Check.Equal(mode == BridgeMode.NiBridge, spec.Arguments.Contains("--ni-decks"));
                Check.Equal(mode == BridgeMode.DirectHid, spec.Arguments.Contains("--tension-config"));
                Check.True(!spec.HasScreenControls && !spec.Arguments.Contains("--screens"));
                Check.True(spec.Arguments.Contains("--djay6-assignable") && spec.Arguments.Contains("--djay6-osc-loop-refresh"));
                foreach (var (option, value) in new[] { ("--midi", "full"), ("--midi-backend", "bloop"),
                    ("--djay6-fx-config", fx), ("--djay6-osc-port", "19101"), ("--djay6-fx-retarget", "takeover") })
                    Check.Equal(value, spec.Arguments[Array.IndexOf(spec.Arguments, option) + 1]);
                store.Editor.Run.Djay6Assignable = false;
                var legacy = LaunchSpec.EditorPreview("engine", store, null);
                Check.True(!legacy.Arguments.Any(a => a.StartsWith("--djay6")) && legacy.Arguments.Contains("--raw"));
                store.Editor.Run.Djay6Assignable = true;
            }
            store.Editor.Run.OscEnabled = false;
            Check.True(!LaunchSpec.EditorPreview("engine", store, null).Arguments.Any(a => a.StartsWith("--djay6-osc")));
            foreach (var profile in new[] { "minimal", "probe" })
            {
                store.Editor.Run.Profile = profile;
                Check.True(!LaunchSpec.EditorPreview("engine", store, null).Arguments.Any(a => a.StartsWith("--djay6")));
            }
            Check.Equal("worker-owned", File.ReadAllText(fx));
        });
        foreach (var profile in new[] { "full", "minimal", "probe" })
            Check.Add(tests, "aggregate validates readiness for " + profile, () =>
            {
                var status = ManagedStatus.Parse(Status(profile));
                Check.Equal(profile, status.Profile); Check.Equal("ready", status.State);
            });
        foreach (var mutation in new[] { "version", "hid", "profile", "request", "feedback", "missing", "error" })
            Check.Add(tests, "aggregate rejects invalid " + mutation, () =>
            {
                var obj = JsonNode.Parse(Status()[ManagedStatus.Prefix.Length..])!.AsObject();
                switch (mutation)
                {
                    case "version": obj["version"] = 2; break;
                    case "hid": obj["readiness"]!["hid"] = false; break;
                    case "profile": obj["profile"] = "probe"; break;
                    case "request": obj["request_id"] = "1"; break;
                    case "feedback": obj["readiness"]!["feedback"] = "fake"; break;
                    case "missing": obj.Remove("error"); break;
                    case "error": obj["error"] = new JsonObject(); break;
                }
                Check.Reject(() => ManagedStatus.Parse(ManagedStatus.Prefix + obj.ToJsonString()));
            });
        Check.Add(tests, "request IDs reject signs Unicode and overflow while preserving u64 max", () =>
        {
            foreach (var id in new[] { "", "-1", "+1", " 1", "1 ", "１２", "18446744073709551616" })
                Check.Reject(() => ManagedStatus.ParseId(id));
            Check.Equal(ulong.MaxValue, ManagedStatus.ParseId("18446744073709551615"));
        });
        Check.Add(tests, "stop revokes readiness and rejects wrong request and later ready", () =>
        {
            var launch = new LaunchState(Guid.NewGuid(), 42, "full");
            Check.True(launch.Accept(ManagedStatus.Parse(Status())));
            launch.RequestStop(7);
            Check.True(!launch.IsReady);
            Check.True(!launch.Accept(ManagedStatus.Parse(Status(state: "stopping", id: "8"))));
            Check.True(!launch.Accept(ManagedStatus.Parse(Status())));
            Check.True(launch.Accept(ManagedStatus.Parse(Status(state: "stopping", id: "7"))));
        });
        Check.Add(tests, "failed or unconfirmed launch cannot regain readiness", () =>
        {
            var failed = new LaunchState(Guid.NewGuid(), 42, "full");
            Check.True(failed.Accept(ManagedStatus.Parse(Status(state: "failed"))));
            Check.True(!failed.Accept(ManagedStatus.Parse(Status())));
            var timedOut = new LaunchState(Guid.NewGuid(), 43, "full"); timedOut.Unconfirmed();
            Check.True(!timedOut.Accept(ManagedStatus.Parse(Status())));
            Check.True(!timedOut.IsReady);
        });
        Check.Add(tests, "profile and backend mismatch never authorize launch", () =>
        {
            foreach (var backend in new[] { "bloop", "loopbe" })
            {
                var launch = new LaunchState(Guid.NewGuid(), 42, "probe", backend);
                Check.True(!launch.Accept(ManagedStatus.Parse(Status())));
                var native = ManagedStatus.Parse(Status("probe")) with { Backend = "core-midi" };
                Check.True(!launch.Accept(native)); Check.True(!launch.IsReady);
                var other = backend == "bloop" ? "loopbe" : "bloop";
                Check.True(!launch.Accept(ManagedStatus.Parse(Status("probe", backend: other))));
                Check.True(launch.Accept(ManagedStatus.Parse(Status("probe", backend: backend))));
            }
        });
        Check.Add(tests, "launch profiles exclude full settings in minimal and probe", () =>
        {
            using var f = new Fixture(); var store = new PreferenceStore(f.Resources, f.Root);
            foreach (var profile in new[] { "full", "minimal", "probe" })
            {
                store.Editor.Run.Profile = profile; store.Save();
                var spec = LaunchSpec.Runtime("engine.exe", store, false);
                Check.True(spec.Arguments.Contains("--managed-stdin"));
                Check.True(!spec.Arguments.Contains("--screens"));
                Check.True(!spec.Arguments.Contains("--screen-control-stdin"));
                Check.Equal(profile == "full", spec.Arguments.Contains("--tension-config"));
                Check.Equal(profile == "full", spec.Arguments.Contains("--prepare-bloop-input"));
                Check.Equal(profile != "probe", spec.Arguments.Contains("--midi"));
            }
            store.Editor.Run.Profile = "full"; store.Save();
            var diagnostic = LaunchSpec.Runtime("engine.exe", store, true, null, null);
            Check.True(diagnostic.Arguments.Contains("--screens"));
            Check.True(diagnostic.Arguments.Contains("--screen-control-stdin"));
        });
    }
}
