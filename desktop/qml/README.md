# VEYARA Desktop Qt/QML Components (Phase 2)

Native Qt 6 / QML building blocks consuming the shared VEYARA design system (`desktop/themes/design-tokens.json`) and live data from `veyara-store-api` (`http://127.0.0.1:7790`).

## Components

- `Theme.qml` — singleton color, typography, spacing, radius, and motion tokens (Dark + Light).
- `VeyaraLauncher.qml` — searchable multi-ecosystem launcher wired to `GET /api/v1/apps`.
- `VeyaraDock.qml` — floating dock with restrained active indicator and smooth color animation.
- `VeyaraControlCenter.qml` — compact system control panel wired to `GET /api/v1/health` with Dark/Light switching.

## Running on Linux / Fedora (with Qt 6 installed)

```bash
sudo dnf install -y qt6-qtdeclarative qt6-qtbase-devel
cargo run -p veyara-store-api &
qml6 desktop/qml/VeyaraLauncher.qml
```

Note: These QML modules are standalone Phase 2 components; full Plasma Shell plasmoid packaging and `qmllint6` CI checks will be wired once Qt 6 tooling is added to the Linux CI job.
