using System.Diagnostics;
using System.Text.Json;
using S4Bridge.Core;

namespace StartupProbe;

internal enum Mode { Current, Prepared, Delayed }

internal sealed record Trial(Mode Mode, int Seconds, int DelayMs)
{
    public ProcessStartInfo Receiver(string path) => new(path)
    {
        UseShellExecute = false,
        RedirectStandardOutput = true,
        RedirectStandardError = true,
        ArgumentList =
        {
            "--mode", Mode.ToString().ToLowerInvariant(),
            "--seconds", Seconds.ToString(), "--delay-ms", DelayMs.ToString()
        }
    };
}

internal sealed class Measurement(TextWriter log, Func<string, object> sample)
{
    private readonly Stopwatch clock = Stopwatch.StartNew();
    private readonly object gate = new();

    internal void Event(string kind, object? data = null)
    {
        lock (gate)
        {
            log.WriteLine(JsonSerializer.Serialize(new
            {
                kind, utc = DateTimeOffset.UtcNow, elapsedUs = clock.Elapsed.Ticks / 10, data
            }));
            log.Flush();
        }
    }

    private async Task Observe(string endpoint, CancellationToken stop)
    {
        using var timer = new PeriodicTimer(TimeSpan.FromMilliseconds(100));
        try
        {
            do
            {
                var fromUs = clock.Elapsed.Ticks / 10;
                object result;
                try { result = sample(endpoint); }
                catch (Exception e)
                {
                    Event("session-unavailable", new { fromUs, e.Message });
                    return;
                }
                Event("session", new { fromUs, result });
            } while (await timer.WaitForNextTickAsync(stop));
        }
        catch (OperationCanceledException) when (stop.IsCancellationRequested) { }
    }

    internal async Task<JsonElement> Run(IBloopEndpointOwner owner, ProcessStartInfo start, Trial trial)
    {
        Event("trial", new { mode = trial.Mode.ToString(), trial.Seconds, trial.DelayMs });
        using var process = new Process { StartInfo = start };
        using var observing = new CancellationTokenSource();
        Task observer = Task.CompletedTask;
        Task<string>? errors = null;
        var lease = await owner.PrepareAsync();
        try
        {
            void Launch()
            {
                Event("launch-request");
                if (!process.Start()) throw new IOException("Receiver did not start.");
                errors = process.StandardError.ReadToEndAsync();
            }

            async Task<string> Line(int seconds)
            {
                using var timeout = new CancellationTokenSource(TimeSpan.FromSeconds(seconds));
                return await process.StandardOutput.ReadLineAsync(timeout.Token)
                    ?? throw new IOException("Receiver closed its output prematurely.");
            }

            var early = trial.Mode != Mode.Current;
            if (early)
            {
                Launch();
                if (await Line(10) != "PREPARED")
                    throw new InvalidDataException("Expected PREPARED before creating the endpoint.");
                Event("prepared");
            }
            Event("create-request", lease.AssociationId);
            await lease.CreateAsync();
            var id = lease.EndpointDeviceId ?? throw new IOException("Missing endpoint identity.");
            Event("created", id);
            if (!early) Launch();
            lease.RecordWorker(process.Id, process.StartTime.ToUniversalTime());
            observer = Task.Run(() => Observe(id, observing.Token));
            var attached = Parse(await Line(18), "ATTACHED ");
            Event("attached", attached);
            var result = Parse(await Line(trial.Seconds + 5), "RESULT ");
            await process.WaitForExitAsync().WaitAsync(TimeSpan.FromSeconds(5));
            if (process.ExitCode != 0) throw new IOException($"Receiver exit {process.ExitCode}.");
            Event("result", result);
            return result;
        }
        finally
        {
            observing.Cancel();
            try
            {
                if (errors != null)
                {
                    if (!process.HasExited)
                    {
                        try { process.Kill(); }
                        catch (InvalidOperationException) when (process.HasExited) { }
                    }
                    await process.WaitForExitAsync().WaitAsync(TimeSpan.FromSeconds(5));
                    var diagnostic = await errors;
                    if (diagnostic.Length != 0) Event("receiver-stderr", diagnostic);
                }
            }
            finally
            {
                try { await observer; }
                finally
                {
                    await lease.DisposeAsync();
                    Event("removed", lease.AssociationId);
                }
            }
        }
    }

    private static JsonElement Parse(string line, string prefix)
    {
        if (!line.StartsWith(prefix, StringComparison.Ordinal))
            throw new InvalidDataException($"Expected {prefix}from receiver.");
        return JsonSerializer.Deserialize<JsonElement>(line.AsSpan(prefix.Length));
    }
}
