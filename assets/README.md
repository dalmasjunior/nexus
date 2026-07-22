# Demo assets

Terminal recordings for the public alpha.

| File | Purpose |
|------|---------|
| `demo/nexus-alpha.gif` | README / launch GIF (~45–90s target) |
| `demo/nexus-alpha.mp4` | Optional higher-quality capture |
| `demo/demo.tape` | [VHS](https://github.com/charmbracelet/vhs) script |
| `demo/run-session.sh` | Expect-driven host + Client journey |
| `demo/record.sh` | Build bins, smoke-test, regenerate media |

Requires on `PATH`: `ffmpeg`, `expect`, `ttyd`, and `vhs` (`go install github.com/charmbracelet/vhs@latest`). Chrome/Chromium is used by VHS.

## Regenerate

```bash
# deps: ffmpeg, expect, ttyd, vhs, Chrome/Chromium
./assets/demo/record.sh
```

Do not commit resume tokens or `.nexus/credentials.json`. The session script uses an ephemeral `HOME`.

## License

Demo media is part of this repository and follows the dual MIT / Apache-2.0 project license.
