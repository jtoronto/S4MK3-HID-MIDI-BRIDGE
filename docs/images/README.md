# Documentation images

Put screenshots intended for the public README here. Use descriptive names,
such as `djay-crossfader-thru-warning.png`, rather than capture timestamps.
PNG is suitable for app windows and text.

Before adding screenshots, crop out unrelated windows, personal file paths,
account details, and private library content. Keep the relevant message and
enough surrounding UI to explain it.

Link from the root README with:

```markdown
![Djay's expected crossfader assignment warning for THRU](docs/images/djay-crossfader-thru-warning.png)
```

Current images:

- `djay-crossfader-thru-indicator.png`: Djay's expected warning triangle.
- `djay-crossfader-thru-warning.png`: the assignment-change dialog; choose
  Keep to retain the hardware switch assignments.
- `bridge-settings.png`: cropped from local native QA evidence to show bridge
  controls and mapping installation without the private preferences path.
- `jog-settings.png`: refreshed October 20, 2026 from the production native
  settings view, showing Hardware > Jog Wheel Tension at Neutral (0) and
  calibrated scratch/pitch-bend defaults. Captured with an isolated controller,
  without starting the hardware bridge or changing saved user preferences.

Keep original QA captures only while needed for the investigation. Retain
selected, reader-facing images here if a document depends on them.

## 0.6.0-beta.1

The `s4-djay6-*.png` examples are lossless conversions of the normal Mac
release engine’s `--djay6-assignable --generate-screen-previews` output.
They illustrate the actual layout with sample values, not live deck state.
`windows-mapping-save.png` and `djay-windows-osc-{before,after}.png` are
Windows UI captures from the [December shakedown](../windows/validation/djay6-shakedown-2026-12-13.md).
