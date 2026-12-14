using Avalonia.Controls;
using Avalonia.Media;
using Avalonia.Threading;
using S4Bridge.Core;
using S4Bridge.Models;

namespace S4Bridge.Views;

internal sealed partial class SettingsView
{
    private Control? bloopNotice;
    private TextBlock? bloopState;
    private TextBlock? bloopDetail;
    private Button? bloopCheck;
    private Button? bloopDownload;
    private Button? bloopMore;
    private TextBlock? bloopInstallHint;
    private Control? djayProfile;
    private Control? djayOptions;
    private Control? loopRefresh;
    private TextBlock mappingStatus = null!;
    private bool? checkedProfile;
    private int mappingRequest;

    private static string? MappingDirectory()
    {
        var music = Environment.GetFolderPath(Environment.SpecialFolder.MyMusic);
        return string.IsNullOrWhiteSpace(music) ? null : Path.Combine(music, "djay", "MIDI Mappings");
    }

    internal void RefreshMappingStatus(bool force = false)
    {
        var run = host.Store.Editor.Run;
        bool? profile = host.SelectedMode == BridgeMode.NiBridge || run.Profile == "full"
            ? host.ExportAssignable : null;
        mappingStatus.IsVisible = profile.HasValue;
        if (!force && checkedProfile == profile) return;
        checkedProfile = profile;
        var request = ++mappingRequest;
        if (profile is not bool assignable) return;
        var reference = Path.Combine(Path.GetDirectoryName(host.Executable)!, DjayMapping.FileName(assignable));
        mappingStatus.Text = "Checking installed mappings…";
        mappingStatus.FontWeight = FontWeight.Normal;
        _ = CheckAsync();

        async Task CheckAsync()
        {
            var result = await Task.Run(() => MappingDirectory() is { } directory
                ? DjayMappingInventory.Check(directory, reference) : MappingStatus.Unverifiable)
                .ConfigureAwait(false);
            Dispatcher.UIThread.Post(() =>
            {
                if (request != mappingRequest) return;
                var name = assignable ? "djay 6" : "djay 5";
                mappingStatus.FontWeight = result == MappingStatus.Compatible ? FontWeight.Normal : FontWeight.SemiBold;
                mappingStatus.Text = result switch
                {
                    MappingStatus.Compatible => $"Compatible {name} mapping found. Check that it’s selected in djay.",
                    MappingStatus.Missing => $"No {name} mapping found. Install a new copy before using this profile.",
                    MappingStatus.Incomplete => $"Found an incompatible mapping for {name}. Install a new copy under a different filename.",
                    _ => $"Couldn’t verify the installed {name} mapping. Check it in djay or install a new copy."
                };
            });
        }
    }
    private Control BridgeTab()
    {
        mappingStatus = UiTheme.Text("");
        checkedProfile = null;
        ++mappingRequest;
        var run = host.Store.Editor.Run;
        modeControl = fields.Choice("Bridge mode", ModeName(host.SelectedMode),
            ["Direct HID", "NI Bridge"], ChangeMode);
        var operation = new List<Control>
        {
            modeControl,
            UiTheme.Text("Direct HID: no screens. Does not need NIHardwareService. Platter force and wheel tension are customizable.", true),
            UiTheme.Text("NI Bridge: supports screens and needs NIHardwareService. Adjust jog wheel tension in the Jog tab.", true),
            UiTheme.Text("Stop the bridge before changing mode. Closing Settings leaves the tray app running.", true)
        };
        if (host.SelectedMode == BridgeMode.DirectHid)
        {
            profileControl = fields.Choice("Profile", run.Profile, ["full", "minimal", "probe"], v => run.Profile = v);
            operation.AddRange([
                profileControl,
                UiTheme.Text("Full: all controls and feedback. Minimal: Play, Cue and faders only. Probe: HID diagnostics, no MIDI.", true),
                fields.Toggle("Stop after a fixed duration", run.LimitDuration, v => run.LimitDuration = v),
                fields.Number("Run duration (seconds)", () => run.DurationSeconds,
                    v => run.DurationSeconds = (int)v!, 1, 604800, true)
            ]);
        }
        else
        {
            operation.Add(UiTheme.Text("NI Bridge uses all controls and runs until Stop or Quit.", true));
        }
        var djay6Profile = DjayMapping.Configuration;
        djayProfile = fields.Choice("Djay profile", run.Djay6Assignable ? djay6Profile : DjayMapping.Djay5Profile,
            [DjayMapping.Djay5Profile, djay6Profile], value => run.Djay6Assignable = value == djay6Profile);
        operation.Add(djayProfile);
        operation.Add(UiTheme.Text("For djay 6, choose the versioned Traktor Kontrol S4 MK3 Bridge profile. Stop the bridge before switching profiles.", true));
        loopRefresh = fields.Toggle("Refresh loop lengths at startup (Experimental)", run.OscLoopRefresh,
            v => run.OscLoopRefresh = v);
        djayOptions = UiTheme.SectionView("djay 6",
            UiTheme.Text($"Select {DjayMapping.Configuration} in djay. Ready does not confirm the mapping or FX feedback."),
            UiTheme.Text(host.SelectedMode == BridgeMode.NiBridge
                ? "Use Shift + FX on the S4 to edit assignments. Both modes share saved assignments."
                : "Direct HID uses saved assignments. Switch to NI Bridge to use the on-screen menus.", true),
            fields.Toggle("Apply FX knobs when changing target decks", run.FxTakeover, v => run.FxTakeover = v),
            UiTheme.Text("Off uses pickup. Takeover can change active effects immediately.", true),
            fields.Toggle("Receive inactive loop length via OSC", run.OscEnabled, v => run.OscEnabled = v),
            fields.Number("OSC port on 127.0.0.1", () => run.OscPort, v => run.OscPort = (int)v!, 1, 65535, true),
            UiTheme.Text("In djay → Settings → Advanced → OSC, check “Sending to”. If it shows a different port, click Restart there. Change the loop length once to update the display.", true),
            loopRefresh,
            UiTheme.Text("Quickly increases and restores loop size once on startup to get refresh from DJay over OSC. Refresh can change the loop length if feedback is interrupted. Check before playing.", true));
        bloopState = UiTheme.Text("");
        bloopDetail = UiTheme.Text("", true);
        bloopCheck = Action("Check again", host.RefreshBloopAsync);
        bloopDownload = Action("Download from Microsoft", () => OpenPath(BloopEndpoint.Preview14InstallerUrl));
        bloopMore = Action("Release information", () => OpenPath(BloopEndpoint.Preview14ReleaseUrl));
        bloopInstallHint = UiTheme.Text("Download opens Microsoft's installer link; it does not install anything. Run the installer yourself, then check again. Probe diagnostics do not need Basic Loopback.", true);
        bloopNotice = UiTheme.SectionView("MIDI connection",
            bloopState, bloopDetail,
            UiTheme.Actions(bloopDownload, bloopMore, bloopCheck),
            bloopInstallHint);
        return UiTheme.BodyView(
            bloopNotice,
            UiTheme.SectionView("Bridge operation", [.. operation]),
            djayOptions,
            UiTheme.SectionView("Djay mapping",
                mappingStatus,
                UiTheme.Text($"With the bridge running, select the Windows mapping for {BloopEndpoint.PortName} in djay. Existing mappings are never replaced."),
                UiTheme.Actions(Action("Install Djay mapping...", () => ExportMappingAsync(true)),
                    Action("Export mapping...", () => ExportMappingAsync(false)),
                    Action("Check controller", () => { host.Check(); return Task.CompletedTask; })),
                UiTheme.Text("Mapping export includes your unsaved Jog mapping settings. Import and select the new mapping in Djay to apply them."
                    + (host.SelectedMode == BridgeMode.DirectHid ? " The full mapping does not work with the Minimal profile." : ""), true)),
            UiTheme.SectionView("Files and applied values",
                UiTheme.Selectable(host.Store.Root),
                Action("Show preferences", RevealPreferences),
                UiTheme.Text("Save applies your settings and restarts a running bridge. Mapping changes also need a new mapping import in Djay.", true),
                Action("Show saved / launched values", ShowValuesAsync),
                UiTheme.Text("Windows MIDI Services with Basic Loopback is required. Start connects MIDI; Stop and Quit disconnect it. Audio stays routed directly through the S4.", true)));
    }
    private static string ModeName(BridgeMode mode) => mode == BridgeMode.NiBridge ? "NI Bridge" : "Direct HID";
    private void ChangeMode(string value)
    {
        var mode = value == "NI Bridge" ? BridgeMode.NiBridge : BridgeMode.DirectHid;
        if (mode == host.SelectedMode) return;
        // Rebuilding discards numeric drafts, so only a valid editor may change mode.
        if (!fields.Valid || !host.FieldsValid || !host.CanChangeMode) return;
        host.SelectMode(mode);
        BuildTabs();
    }
    private void UpdateBloop()
    {
        if (bloopNotice is null || bloopState is null || bloopDetail is null || bloopCheck is null) return;
        var unavailable = host.BloopStatus is { Status: not BloopDependencyStatus.Available };
        bloopState.Text = host.CheckingBloop ? "Checking Basic Loopback..." :
            host.BloopStatus is null ? "Basic Loopback has not been checked." :
            unavailable ? "Basic Loopback unavailable" : "Basic Loopback ready";
        bloopDetail.Text = host.BloopStatus?.Status switch
        {
            BloopDependencyStatus.ServiceUnavailable =>
                "Windows MIDI Services is unavailable. Basic Loopback is needed to connect the bridge to Djay.",
            BloopDependencyStatus.TransportUnavailable =>
                "Windows MIDI Services is available, but Basic Loopback is unavailable. Install Microsoft's transport package to connect the bridge to Djay.",
            BloopDependencyStatus.CheckFailed =>
                "The Basic Loopback check could not finish. Check again or open Diagnostics for more information.",
            _ => ""
        };
        bloopDetail.IsVisible = !host.CheckingBloop && !string.IsNullOrEmpty(bloopDetail.Text);
        if (bloopDownload is not null) bloopDownload.IsVisible = unavailable;
        if (bloopMore is not null) bloopMore.IsVisible = unavailable;
        if (bloopInstallHint is not null) bloopInstallHint.IsVisible = unavailable;
        bloopCheck.Content = host.CheckingBloop ? "Checking..." : "Check again";
        bloopCheck.IsEnabled = !host.CheckingBloop;
    }
    private async Task ShowValuesAsync()
    {
        var saved = host.Store.Saved;
        var launched = host.LaunchedPreferences;
        static string Values(Preferences preferences) =>
            $"{ModeName(preferences.Run.Mode)}, profile: {(preferences.Run.Mode == BridgeMode.NiBridge ? "full" : preferences.Run.Profile)}, djay mapping: {(preferences.Run.Djay6Assignable ? "6" : "5")}, log: {preferences.Run.LogLevel}" +
            (preferences.Run.Mode == BridgeMode.DirectHid
                ? $", wheel tension: {preferences.Tension.Tension}, target RPM: {preferences.Jog.PlatterTargetRpm}"
                : ", platters managed by NI");
        var text = $"Saved: {Values(saved)}\n" +
            (launched is null ? "The bridge has not been started." : $"Last launched: {Values(launched)}") +
            "\n\nThese are settings, not measurements of platter force. See Diagnostics for runtime status.";
        await NoticeAsync("Saved and launched values", text);
    }
}
