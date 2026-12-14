using Avalonia;
using Avalonia.Controls;
using Avalonia.Platform.Storage;
using S4Bridge.Core;
using S4Bridge.Platform;

namespace S4Bridge.Views;

internal sealed partial class SettingsView
{
    private static readonly FilePickerFileType JsonType = new("JSON") { Patterns = ["*.json"] };
    private static readonly FilePickerFileType MappingType = new("Djay MIDI mapping") { Patterns = ["*.djayMidiMapping"] };
    private Avalonia.Platform.Storage.IStorageProvider Storage =>
        TopLevel.GetTopLevel(this)?.StorageProvider
            ?? throw new IOException("File dialogs require the attached settings window.");
    private async Task ExportMappingAsync(bool install)
    {
        if (!fields.Valid) throw new InvalidDataException(fields.Error);
        if (host.Exporter.IsExporting) throw new InvalidOperationException("Mapping export already in progress.");
        var assignable = host.ExportAssignable;
        var jog = host.Store.Editor.Jog with { };
        var mappings = MappingDirectory();
        using var folder = Directory.Exists(mappings)
            ? await Storage.TryGetFolderFromPathAsync(new Uri(mappings + Path.DirectorySeparatorChar))
            : null;
        var name = DjayMapping.FileName(assignable);
        var suggestion = name;
        for (var i = 2; mappings != null && File.Exists(Path.Combine(mappings, suggestion)); i++)
            suggestion = $"{Path.GetFileNameWithoutExtension(name)} ({i}).djayMidiMapping";
        using var file = await Storage.SaveFilePickerAsync(new()
        {
            Title = install ? "Install Djay mapping" : "Export Djay mapping",
            SuggestedFileName = suggestion,
            SuggestedStartLocation = folder,
            DefaultExtension = "djayMidiMapping",
            FileTypeChoices = [MappingType],
            ShowOverwritePrompt = false
        });
        if (file is null) return;
        if (assignable != host.ExportAssignable)
            throw new InvalidOperationException("The djay profile changed. Export again for the current profile.");
        var destination = file.TryGetLocalPath() ?? throw new IOException("Select a local mapping destination.");
        if (!Path.GetExtension(destination).Equals(".djayMidiMapping", StringComparison.OrdinalIgnoreCase))
            throw new IOException("Save the file with the .djayMidiMapping extension.");
        await host.Exporter.ExportAsync(destination, jog, assignable);
        RefreshMappingStatus(force: true);
        if (!install) return;
        try { await OpenPath(destination); }
        catch (Exception ex) { throw new IOException($"Mapping saved. Open {destination} in djay to import it.", ex); }
    }
    private async Task ImportLedAsync()
    {
        var files = await Storage.OpenFilePickerAsync(new()
        {
            Title = "Import LED preferences",
            AllowMultiple = false,
            FileTypeFilter = [JsonType]
        });
        if (files.Count == 0) return;
        await using var stream = await files[0].OpenReadAsync();
        if (stream.CanSeek && stream.Length > 1024 * 1024) throw new IOException("LED import exceeds 1 MiB.");
        using var reader = new StreamReader(stream);
        host.Store.ImportLed(await reader.ReadToEndAsync());
        host.Edited(); BuildTabs();
    }
    private async Task ExportLedAsync()
    {
        if (!fields.Valid) throw new InvalidDataException(fields.Error);
        var json = host.Store.ExportLed();
        var file = await Storage.SaveFilePickerAsync(new()
        {
            Title = "Export LED and Palette preferences",
            SuggestedFileName = "s4-led-config.json",
            DefaultExtension = "json",
            FileTypeChoices = [JsonType],
            ShowOverwritePrompt = true
        });
        if (file is null) return;
        var path = file.TryGetLocalPath() ?? throw new IOException("Select a local JSON file.");
        PreferenceStore.AtomicWrite(path, json);
    }
}
