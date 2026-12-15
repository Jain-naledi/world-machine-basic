<h1 align="center">World Machine Basic - Procedural Terrain Generator on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-1f6feb?style=flat&labelColor=24292e" alt="Version v1.0"></p>

<p align="center"><i>World Machine Basic - procedural terrain, heightmap export, node-based erosion, fractal noise</i></p>

<p align="center"><img src="./assets/cover.png" alt="World Machine Basic on Windows, reference page banner" width="100%"></p>

<h2 align="center">Open the Setup Guide</h2>

<p align="center">
  <a href="https://jain-naledi.github.io/world-machine-basic/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a Multi-Pass Erosion device option that lets you stack thermal and hydraulic passes inside a single node instead of chaining three separate devices.
* Fixed an Export Heightmap crash when writing 16-bit PNG output from a terrain larger than 8192 x 8192 pixels.
* Improved build time on complex graphs by caching fractal noise output per seed, which cuts regeneration time on layered Perlin stacks.
* Renamed the Layout menu entry "Device Properties" to "Node Settings" and moved seed controls to the top of the panel.
* Updated the bundled TIFF writer and switched the file dialog to the current Windows common item dialog.
​
## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-11 | Multi-Pass Erosion device, PNG export crash fix, noise caching |
| 2026.1 | 2026-01-14 | Node Settings panel rework, 16-bit RAW export, TIFF writer update |
| 2025.4 | 2025-11-19 | Hydraulic erosion speedup, graph undo history, DPI scaling fixes |
| 2025.3 | 2025-09-30 | Fractal noise seed locking, macro device grouping, splash screen change |
| 2025.2 | 2025-08-05 | Import Terrain fixes, tile export naming, RGBA preview color correction |

## Core features

* Build terrains with a node graph that chains noise, erosion, terracing, and blending devices in any order.
* Generate base shapes from layered fractal noise with per-octave gain, lacunarity, and seed controls.
* Run hydraulic and thermal erosion passes with adjustable rainfall, sediment capacity, and deposition settings.
* Preview the terrain in a 3D viewport with configurable lighting, sky color, and water level before export.
* Export heightmaps as 8-bit or 16-bit PNG, TIFF, RAW, and PSD with selectable bit depth and endianness.
* Split large terrains into tiles on export, with naming patterns for row and column indexing.
* Save and reopen project graphs as .tmd files, including device parameters and preview state.
​
## Migration from previous versions

The 2026 line changes how node parameters are stored in .tmd files. Projects saved with 2025.4 or earlier still open, but the erosion devices are converted to the new single-node form on first load, and the conversion is saved when you write the file back. The old "Device Properties" shortcut and the 32-bit RGB PNG export mode are gone. Terrain preview settings now live in the project file rather than in the per-user settings store, so texture and lighting preferences travel with each graph.

Before upgrading, copy your existing project folder and the `%APPDATA%\World Machine` settings directory to a backup location. Install 2026.2 over the old version, then open each important .tmd file and confirm the erosion devices converted as expected. To carry over lighting and background colors, reopen one old project, note the values from the preview panel, and set them again under Preferences in the new build. Custom macro libraries from 2025.x are not imported automatically and need to be added to the device library path once.

## FAQ

### Do tiled exports keep the same naming scheme as before?

Tiled output uses the row and column pattern defined in the Export Heightmap dialog. The 2026.2 defaults match the 2025.4 pattern, so existing batch scripts that reference `tile_row_col` filenames continue to work without edits.

### Why does my 32-bit RGB PNG export no longer appear in the list?

That format was removed in 2026.1. Use 16-bit grayscale PNG for heightmaps or TIFF for higher precision, since 32-bit RGB was not a useful heightmap container for most game engines.

### Can I run thermal and hydraulic erosion in one device now?

Yes. The Multi-Pass Erosion device added in 2026.2 accepts a pass list, so you can put thermal and hydraulic stages in a single node and reorder them from the pass table instead of rewiring the graph.
​
### Where did the old Device Properties shortcut go?
​
It was renamed to Node Settings and moved to the top of the Layout menu. The default keyboard shortcut is unchanged, and the panel now opens docked on the right side of the graph editor.

## Notes

World Machine is a trademark of its respective developer, QuadSpinner. This page describes the Basic edition of the Windows desktop application and is maintained independently of the vendor.

<!-- m:3ed1b71317 -->

