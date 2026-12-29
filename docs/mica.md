# The Mica experiment (2026-12-29)

Measured on one PC (Windows 11 build 26300, transparency effects on) with iced 0.14.0 and wgpu 27. Since then Mica is part of
the crate as the module `mica` (only the route without changes to iced, selecting Vulkan).

## What it takes

1. `window::Settings { transparent: true, .. }`
2. A background color of `Color::TRANSPARENT` for the application (`.style(..)`)
3. After opening, `DwmSetWindowAttribute(hwnd, 38 /* DWMWA_SYSTEMBACKDROP_TYPE */, 2 /* Mica; 3 = Acrylic */, 4)`

## Result per graphics API

| Selected (`WGPU_BACKEND`) | without changes to iced |
|---|---|
| none | Mica visible |
| `vulkan` | Mica visible, Acrylic too; `DwmExtendFrameIntoClientArea` is not needed |
| `gl` | Mica visible |
| `dx12` | black background |

## DirectX 12

Works with three changes to two iced packages (as copies via `[patch.crates-io]`) and
`WGPU_DX12_PRESENTATION_SYSTEM=visual`:

* `iced_wgpu` 0.14.0, `src/window/compositor.rs`, `InstanceDescriptor`: `backend_options: wgpu::BackendOptions::from_env_or_default(),`
* same file, choice of alpha mode: `PreMultiplied` instead of `PostMultiplied` (otherwise a crash in `Surface::configure`)
* `iced_winit` 0.14.1, `src/conversion.rs`: `.with_no_redirection_bitmap(settings.transparent)` (otherwise a white background)

## Not tested

Transparency effects switched off, Windows 10, other PCs and graphics cards, resizing and performance. The crate does not check
in advance whether a graphics card really composites through under Vulkan; if it does not, the only remedy is not to prepare
Mica.
