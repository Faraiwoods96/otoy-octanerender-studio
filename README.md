<h1 align="center">Otoy Octanerender Studio - GPU Path Tracing and Node Material Editor for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-166534?style=flat" alt="Version v1.0"></p>

<p align="center"><i>Otoy Octanerender Studio - GPU path tracer, node material editor, live viewport rendering, Windows workstation</i></p>

<p align="center"><img src="./assets/cover.png" alt="Otoy Octanerender Studio on Windows, reference page banner" width="100%"></p>

<h2 align="center">Install Guide for Windows 10/11</h2>
​
<p align="center">
  <a href="https://faraiwoods96.github.io/otoy-octanerender-studio/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a live denoiser toggle to the Viewport toolbar so previews resolve without restarting the render.
* Improved scene load times for ORBX packages by caching node graph dependencies between sessions.
* Fixed a crash when assigning a Mix material to an object while the Node Editor was docked.
* Updated the bundled NVIDIA driver check to recognize 580 series drivers and warn on unsupported builds.
* Removed the legacy Lua 5.1 scripting backend; existing scripts run through the Lua 5.4 bridge.

## Recent releases
​
| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-11 | Live denoiser toggle, ORBX caching, Lua 5.4 |
| 2026.1 | 2026-01-14 | Node Editor docking fixes, driver check update |
| 2025.4 | 2025-11-19 | Multi-GPU load balancing, AOV export presets |
| 2025.3 | 2025-10-08 | Viewport picker speedup, alembic import fixes |
| 2025.2 | 2025-08-27 | New texture nodes, memory usage reduction |

## Core features

* Renders with GPU path tracing on CUDA and OptiX devices, with multi-GPU support for workstation builds.
* Builds materials in a node graph editor with live updates pushed to the viewport as nodes are wired.
* Displays a live viewport render that responds to camera, light and material edits without a full restart.
* Imports FBX, OBJ, Alembic and ORBX scenes, and exports to EXR, PNG and 16-bit TIFF sequences.
* Exports render AOVs including diffuse, glossy, emission and denoising passes for compositing.
* Saves reusable material libraries and scene templates as ORBX files for sharing between projects.
* Includes a script editor for automating render setup and batch export through the Lua API.

## Migration from previous versions

Version 2026.2 drops the Lua 5.1 scripting backend, so scripts that rely on 5.1-only syntax or libraries will need small edits to run on the Lua 5.4 bridge. Material libraries saved in 2025.x ORBX files open without conversion, but node graph presets stored in the old user preset folder are not read automatically and must be re-imported. The denoiser settings moved from the Render Settings dialog to the Viewport toolbar.

Before upgrading, back up the contents of `%APPDATA%\Otoy\OctaneStudio` and copy any custom ORBX material libraries to a separate folder. After installing 2026.2, use File > Import > Legacy Presets to bring back old node graph presets, then re-point the render output path in Preferences if your previous folder was removed.

## FAQ

### Can I run 2026.2 alongside my existing 2025.4 install?

Yes. The installer writes to a versioned folder under Program Files, so 2025.4 stays usable for projects that have not been migrated. Just keep separate project files until you have re-imported legacy presets.

### Why does the viewport show a denoiser warning after upgrade?

The denoiser now runs on the GPU and checks the active driver during startup. If the check fails, the viewport falls back to an undenoised preview. Update to a recognized driver or disable the toggle in the Viewport toolbar.

### How do I move my material library to a new Windows machine?

Copy the ORBX library files from the backup folder to the same path on the new machine, then open File > Import > Material Library and select the copied files. Custom texture paths may need to be relinked in Preferences.

### Do older Lua scripts need rewriting?

Scripts written for the Lua 5.1 backend may fail if they use deprecated libraries or integer division. The Lua 5.4 bridge covers most scripting API calls, and the script editor lists the lines that need edits when loading an old file.

## Notes

Otoy and OctaneRender are trademarks of Otoy, Inc. NVIDIA, CUDA and OptiX are trademarks of NVIDIA Corporation. This page covers the Windows workstation edition and is not affiliated with Otoy, Inc.

<!-- m:82228e91de -->

