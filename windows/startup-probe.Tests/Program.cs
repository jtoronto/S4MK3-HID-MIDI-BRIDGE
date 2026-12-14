using System.Diagnostics;
using System.Text.Json;
using S4Bridge.Core;
using StartupProbe;

if (args.Length > 0)
{
    if (args is not ["--mode", var mode, "--seconds", "2", "--delay-ms", "750"]) return 9;
    if (mode != "current") Console.WriteLine("PREPARED");
    Console.WriteLine("ATTACHED {}");
    Console.WriteLine("""RESULT {"playing":[true,false,null,null]}""");
    return 0;
}

var path = Environment.ProcessPath ?? throw new IOException("Missing test executable.");
foreach (var mode in Enum.GetValues<Mode>())
{
    var trial = new Trial(mode, 2, 750);
    using var log = new StringWriter();
    var lease = new Endpoint();
    var measurement = new Measurement(log, id => new { input = true, output = false });
    var result = await measurement.Run(lease, trial.Receiver(path), trial);
    var events = log.ToString().Split('\n', StringSplitOptions.RemoveEmptyEntries)
        .Select(line => JsonSerializer.Deserialize<JsonElement>(line).GetProperty("kind").GetString())
        .Where(kind => kind != "session");
    string[] expected = mode == Mode.Current
        ? ["trial", "create-request", "created", "launch-request", "attached", "result", "removed"]
        : ["trial", "launch-request", "prepared", "create-request", "created", "attached", "result", "removed"];
    if (!events.SequenceEqual(expected) || !lease.Removed || !lease.Recorded ||
        result.GetProperty("playing")[1].ValueKind != JsonValueKind.False)
        throw new InvalidDataException(log.ToString());
    Console.WriteLine($"PASS {mode} startup and cleanup");
}

foreach (var mode in new[] { Mode.Current, Mode.Prepared })
{
    var trial = new Trial(mode, 2, 750);
    var lease = new Endpoint();
    var start = trial.Receiver(path);
    start.ArgumentList.Add("unexpected");
    try
    {
        await new Measurement(TextWriter.Null, _ => new { }).Run(lease, start, trial);
        throw new InvalidOperationException("Accepted failed receiver");
    }
    catch (IOException) when (lease.Removed && lease.Created == (mode == Mode.Current)) { }
    Console.WriteLine($"PASS failed {mode} receiver releases lease");
}
return 0;

sealed class Endpoint : IBloopEndpointOwner, IBloopEndpointLease
{
    public bool Removed { get; private set; }
    public bool Recorded { get; private set; }
    public bool Created => EndpointDeviceId != null;
    public Guid AssociationId { get; } = Guid.NewGuid();
    public string? EndpointDeviceId { get; private set; }
    public Task<IBloopEndpointLease> PrepareAsync() => Task.FromResult<IBloopEndpointLease>(this);
    public Task CreateAsync()
    {
        EndpointDeviceId = "fixture";
        return Task.CompletedTask;
    }
    public void RecordWorker(int pid, DateTime utc)
    {
        if (!Created || pid <= 0 || utc.Kind != DateTimeKind.Utc) throw new InvalidOperationException();
        Recorded = true;
    }
    public ValueTask DisposeAsync()
    {
        if (Removed) throw new InvalidOperationException("Duplicate removal");
        Removed = true;
        return ValueTask.CompletedTask;
    }
}
