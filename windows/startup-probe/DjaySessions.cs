using System;
using System.Linq;
using Windows.Devices.Midi2.Enumeration;
using Windows.Devices.Midi2.Enumeration.Legacy;
using Windows.Devices.Midi2.Reporting;

namespace StartupProbe;

internal static class DjaySessions
{
    internal static object Sample(string endpointId, int djayPid)
    {
        var ports = MidiLegacyPortDeviceInformation.FindAllForAssociatedEndpoint(endpointId)
            .ToArray();
        var reported = MidiReporting.FindAllSessionsWithMatchingOpenUmpEndpoint(endpointId, true)
            .Where(session => session.ProcessId == (ulong)djayPid)
            .SelectMany(session => session.Connections)
            .ToArray();
        var connections = reported
            .Where(connection =>
                string.Equals(connection.EndpointOrPortDeviceId, endpointId,
                    StringComparison.OrdinalIgnoreCase) ||
                ports.Any(port => string.Equals(port.PortDeviceId, connection.EndpointOrPortDeviceId,
                    StringComparison.OrdinalIgnoreCase)))
            .Select(connection => new
            {
                connection.EndpointOrPortDeviceId,
                connection.InstanceCount
            })
            .ToArray();

        bool HasFlow(Midi1PortFlow flow) => connections.Any(connection =>
            ports.Any(port => port.Flow == flow &&
                string.Equals(port.PortDeviceId, connection.EndpointOrPortDeviceId,
                    StringComparison.OrdinalIgnoreCase)));

        var ambiguous = ports.Length == 0 || connections.Any(connection =>
            !ports.Any(port =>
                (port.Flow == Midi1PortFlow.MidiMessageSource ||
                 port.Flow == Midi1PortFlow.MidiMessageDestination) &&
                string.Equals(port.PortDeviceId, connection.EndpointOrPortDeviceId,
                    StringComparison.OrdinalIgnoreCase)));
        bool? input = HasFlow(Midi1PortFlow.MidiMessageSource) ? true : ambiguous ? null : false;
        bool? output = HasFlow(Midi1PortFlow.MidiMessageDestination) ? true : ambiguous ? null : false;

        return new
        {
            connections,
            input,
            output,
            unavailableReason = input is null || output is null
                ? "Directional legacy port information is incomplete."
                : null
        };
    }
}
