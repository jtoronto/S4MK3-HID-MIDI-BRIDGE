using System.Diagnostics;
using System.Text.Json;
using S4Bridge.Core;
using S4Bridge.Platform;

namespace StartupProbe;

internal static class Program
{
    private const string Usage =
        "StartupProbe.exe --run [all|current|prepared|delayed] [rounds 1-20] [seconds 1-30] [delay-ms 1-5000]";

    private static int Number(string[] args, int index, int fallback, int max) =>
        index >= args.Length ? fallback :
        int.TryParse(args[index], out int n) && n >= 1 && n <= max ? n :
        throw new ArgumentException(Usage);

    public static async Task<int> Main(string[] args)
    {
        if (args.Length == 0 || args is ["--help"])
        {
            Console.WriteLine(Usage);
            return 0;
        }
        try
        {
            if (args[0] != "--run" || args.Length > 5) throw new ArgumentException(Usage);
            Mode[] modes = (args.ElementAtOrDefault(1) ?? "all") switch
            {
                "all" => [Mode.Current, Mode.Prepared, Mode.Delayed],
                "current" => [Mode.Current],
                "prepared" => [Mode.Prepared],
                "delayed" => [Mode.Delayed],
                _ => throw new ArgumentException(Usage)
            };
            int rounds = Number(args, 2, 1, 20);
            int seconds = Number(args, 3, 5, 30);
            int delay = Number(args, 4, 500, 5000);
            var worker = Path.Combine(AppContext.BaseDirectory, "StartupReceiver.exe");
            if (!File.Exists(worker)) throw new FileNotFoundException("Extract the full ZIP first.", worker);
            var root = PreferenceStore.LocalRoot();
            Directory.CreateDirectory(root);
            using var guard = new FileStream(Path.Combine(root, ".instance.lock"),
                FileMode.OpenOrCreate, FileAccess.ReadWrite, FileShare.None);
            if (File.Exists(Path.Combine(root, "bloop-owner.json")))
                throw new IOException("Existing bridge ownership receipt. Resolve it with the bridge first.");
            var directory = Path.Combine(Path.GetDirectoryName(root)!, "S4BridgeDiagnostics", "Startup");
            var owner = new BloopEndpointOwner(directory);
            var folder = Directory.CreateDirectory(Path.Combine(directory,
                $"{DateTime.UtcNow:yyyyMMdd-HHmmss}-{Guid.NewGuid():N}")).FullName;
            Console.WriteLine($"Reports: {folder}");
            using var djay = FindDjay();
            using var stop = new CancellationTokenSource();
            Console.CancelKeyPress += (_, e) => { e.Cancel = true; stop.Cancel(); };
            using var summary = new StreamWriter(Path.Combine(folder, "summary.csv")) { AutoFlush = true };
            summary.WriteLine("round,mode,feedback_count,playback_us,assignable_fx_us,A_playing,B_playing,AB_expected_plus_fx");
            for (int i = 0; i < rounds * modes.Length; i++)
            {
                if (stop.IsCancellationRequested) return 130;
                if (djay.HasExited) throw new IOException("djay exited. Stopping the comparison.");
                int round = i / modes.Length;
                var mode = modes[(i + round) % modes.Length];
                var trial = new Trial(mode, seconds, delay);
                Console.WriteLine($"Round {round + 1}: {mode}");
                using var log = new StreamWriter(Path.Combine(folder, $"{i + 1:D2}-{mode}.jsonl"));
                var measurement = new Measurement(log, id => DjaySessions.Sample(id, djay.Id));
                measurement.Event("start", new { djayPid = djay.Id, mode = mode.ToString(), BloopEndpoint.PortName });
                try
                {
                    var result = await measurement.Run(owner, trial.Receiver(worker), trial);
                    if (djay.HasExited) throw new IOException("djay exited during measurement.");
                    var feedback = result.GetProperty("feedback");
                    var playing = result.GetProperty("playing");
                    var fx = feedback.GetProperty("first_assignable_fx_us");
                    var expected = Expected(result) && fx.ValueKind == JsonValueKind.Number;
                    var row = $"{round + 1},{mode},{feedback.GetProperty("accepted")}," +
                        $"{feedback.GetProperty("first_playback_us")},{fx},{playing[0]},{playing[1]},{expected}";
                    summary.WriteLine(row);
                    Console.WriteLine($"  A/B expected + FX: {expected}; received {feedback.GetProperty("accepted")}");
                }
                catch (Exception e)
                {
                    measurement.Event("failure", e.Message);
                    throw;
                }
                if (i + 1 < rounds * modes.Length && !stop.IsCancellationRequested)
                    await Task.Delay(TimeSpan.FromSeconds(2));
            }
            return 0;
        }
        catch (Exception e)
        {
            Console.Error.WriteLine($"Startup probe: {e.Message}");
            return 1;
        }
    }

    private static bool Expected(JsonElement result)
    {
        bool Is(string name, int deck, bool value) =>
            result.GetProperty(name)[deck].ValueKind == (value ? JsonValueKind.True : JsonValueKind.False);
        return Is("playing", 0, true) && Is("playing", 1, false) &&
            Is("loaded", 0, true) && Is("loaded", 1, true) &&
            Is("internal", 0, true) && Is("internal", 1, true) &&
            Is("thru", 0, false) && Is("thru", 1, false);
    }

    private static Process FindDjay()
    {
        var processes = Process.GetProcessesByName("djayApp")
            .Concat(Process.GetProcessesByName("djay")).ToArray();
        if (processes.Length == 1) return processes[0];
        foreach (var process in processes) process.Dispose();
        throw new IOException("Start exactly one copy of djay before running this probe.");
    }
}
