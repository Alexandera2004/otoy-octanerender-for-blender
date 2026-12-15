<h1 align="center">Otoy Octanerender For Blender - GPU rendering plugin on Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-6f42c1?style=flat&labelColor=24292e" alt="Version v1.0"></p>

<p align="center"><i>Otoy Octanerender For Blender - GPU renderer, Blender addon, Octane integration, path tracing</i></p>

<p align="center"><img src="./assets/cover.png" alt="Otoy Octanerender For Blender on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">Quick Setup for Windows</h2>

<p align="center">
  <a href="https://alexandera2004.github.io/otoy-octanerender-for-blender/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release
​
* Added support for Blender 4.5 LTS scene evaluation, including the new compositor node tree and Light Linking panel.
* Fixed a crash when loading `.orbx` archives that referenced missing image textures during background rendering.
* Improved viewport denoising latency by roughly 18 percent on RTX 40 series cards in the Render Preview mode.
* Removed the legacy Octane 2022 node conversion path from the Addon Preferences, so older node groups now load read-only.
* Updated the bundled Octane core to 2025.4, which adds support for OpenImageDenoise 2.3 and EXR multilayer output.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2025.4.2 | 2026-02-11 | Blender 4.5 support, viewport denoiser speedup, ORBX texture fix |
| 2025.4.1 | 2026-01-14 | Octane core 2025.4, EXR multilayer, OIDN 2.3 |
| 2025.3 | 2025-11-20 | Light Linking panel, hair curve shading, alembic cache fixes |
| 2025.2 | 2025-09-03 | Material AOVs, volume scatter improvements, UI cleanup |
| 2025.1 | 2025-07-08 | First 2025 build, Blender 4.3 support, faster mesh sync |

## Core features

* Renders Blender scenes and animations on NVIDIA, AMD, and Apple GPU hardware through the Octane core.
* Exposes Octane materials, cameras, lights, and AOVs as native Blender nodes and panels.
* Supports `.orbx` archive import and export for scene handoff between Blender and standalone Octane.
* Provides live viewport preview with progressive refinement inside the 3D Viewport shading modes.
* Handles stills and animation via the standard Blender Render menu and output settings.
* Ships a texture and material library browser accessible from the Octane sidebar tab.
* Keeps render settings in a dedicated Octane Render Properties panel alongside Blender's own.
* Includes command line rendering through `blender -b` for batch and farm jobs.
​
## Migration from previous versions

Version 2025.4 replaces the old Octane 2022 node conversion path, so node groups authored before 2025 are opened read-only and any manual edits to converted nodes will not carry over. Render settings previously stored in the scene's Blender Render Properties are now read from the Octane Render Properties panel, and the old values are copied on first open. The Alembic and VDB import dialogs moved from the Addon Preferences into the File menu.

Before upgrading, copy your Blender user configuration folder, usually `C:\Users\<you>\AppData\Roaming\Blender Foundation\Blender\<version>\config`, and export any scene that relies on pre-2025 node groups to `.orbx` as a backup. Then install the new build, reopen Blender, and confirm the Octane addon is enabled under Edit > Preferences > Add-ons; if render settings appear empty, use the Copy Legacy Settings button in the Octane Render Properties panel to pull the old scene values across.

## FAQ

### Does the addon keep working if I stay on Blender 4.2?

Scenes still open and render, but the Light Linking panel and compositor node support require Blender 4.5, so those features are hidden on older builds.

### Can I run Octane on a machine with only an integrated GPU?

Rendering requires a supported discrete GPU with current drivers; integrated graphics are used for display only, and the viewport preview falls back to a wireframe warning if no device is available.

### Why do my old materials appear grey and uneditable?

Those materials were built with the Octane 2022 node conversion path, which is now read-only; rebuild the node group with the current Octane material nodes or reimport the material from its `.orbx` source.

### Where do render logs go when a batch job fails?

Logs are written to `C:\Users\<you>\AppData\Local\OctaneForBlender\logs` unless overridden by the `OCTANE_LOG_DIR` environment variable.

## Notes

Otoy, OctaneRender, and Blender are trademarks of their respective owners. Otoy OctaneRender for Blender is distributed by Otoy and is not affiliated with the Blender Foundation. Version numbers and dates listed here reflect published builds; feature availability may differ by GPU driver and Blender release.

<!-- m:1227606f01 -->
