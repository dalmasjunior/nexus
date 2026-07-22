# Reproduce the public-alpha terminal demo (SCENARIO_ALPHA_1).
# Generate with: ./assets/demo/record.sh
#
# Requires: vhs, ffmpeg, expect, google-chrome or chromium,
# and release bins (built by record.sh).

Output assets/demo/nexus-alpha.gif
Output assets/demo/nexus-alpha.mp4

Require expect
Require ffmpeg

Set Shell bash
Set FontSize 14
Set FontFamily "JetBrains Mono, DejaVu Sans Mono, monospace"
Set Width 1200
Set Height 720
Set Theme "Catppuccin Mocha"
Set WindowBar Colorful
Set BorderRadius 8
Set TypingSpeed 35ms
Set PlaybackSpeed 1.15
Set Framerate 24
Set Padding 16

Type "./assets/demo/run-session.sh"
Enter
Sleep 75s
